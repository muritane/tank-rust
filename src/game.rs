use crate::ai::{self, Knowledge};
use crate::map::{self, Cell, Map, Pos, Tile, CELL, H, HULL, UNIT, W};
use crate::tank::TankKind;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

pub const STEP: f32 = 1.0 / 120.0;
const MAX_ACTIVE: usize = 4;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}
impl Dir {
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];
    pub fn delta(self) -> (i32, i32) {
        match self {
            Self::Up => (0, -1),
            Self::Right => (1, 0),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
        }
    }
    pub fn vec(self) -> Vec2 {
        let (x, y) = self.delta();
        vec2(x as f32, y as f32)
    }
    pub fn next(self, c: Cell) -> Option<Cell> {
        let (x, y) = self.delta();
        map::offset(c, x, y)
    }
    fn from_delta(d: (i32, i32)) -> Self {
        Self::ALL
            .into_iter()
            .find(|k| k.delta() == d)
            .expect("cardinal direction")
    }
}
pub fn cell_at(p: Vec2) -> Option<Cell> {
    if p.x >= 0. && p.y >= 0. && p.x < W as f32 * CELL && p.y < H as f32 * CELL {
        Some(((p.x / CELL) as usize, (p.y / CELL) as usize))
    } else {
        None
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tank {
    #[serde(default)] pub id:u32,
    pub pos: Pos,
    pub dir: Dir,
    pub kind: TankKind,
    pub hp: u8,
    pub shield: u32,
    #[serde(default)] pub tread_distance: u32,
    #[serde(default)] pub muzzle_flash: u32,
    cooldown: u32,
    carry: u32,
    pub target: Option<Cell>,
    #[serde(default)]
    origin: Option<Cell>,
    #[serde(default)]
    stalled: u32,
    #[serde(default)] pub route:Vec<Cell>,
    #[serde(default)] pub intent:ai::Intent,
    #[serde(default)] next_plan:u64,
    #[serde(default)] avoid:Option<(Cell,u64)>,
}
impl Tank {
    fn new(c: Cell, dir: Dir, kind: TankKind) -> Self {
        Self {
            id:0,
            pos: map::anchor(c),
            dir,
            kind,
            hp: kind.specs().hp,
            shield: 0,
            tread_distance: 0,
            muzzle_flash: 0,
            cooldown: 0,
            carry: 0,
            target: None,
            origin: None,
            stalled: 0,
            route:Vec::new(),intent:ai::Intent::Explore,next_plan:0,avoid:None,
        }
    }
    pub fn center(&self) -> Vec2 {
        vec2(
            (self.pos.0 + HULL / 2) as f32,
            (self.pos.1 + HULL / 2) as f32,
        )
    }
    fn transform(&mut self,kind:TankKind){
        self.kind=kind;
        self.hp=kind.specs().hp;
        self.cooldown=self.cooldown.max(kind.specs().reload);
        self.carry=0;
        self.route.clear();self.next_plan=0;
    }
    fn timers(&mut self) {
        self.cooldown = self.cooldown.saturating_sub(1);
        self.shield = self.shield.saturating_sub(1);
        self.muzzle_flash=self.muzzle_flash.saturating_sub(1);
    }
    pub fn reload_fraction(&self)->f32{
        1.-(self.cooldown as f32/self.kind.specs().reload as f32).clamp(0.,1.)
    }
    fn budget(&mut self, enemy: bool) -> i32 {
        let speed = self.kind.specs().speed;
        self.carry += if enemy { speed * 2 / 3 } else { speed };
        let pixels = self.carry / 120;
        self.carry %= 120;
        pixels as i32
    }
    fn step(&mut self, map: &Map, others: &[Pos], pixels: i32) {
        let (dx, dy) = self.dir.delta();
        for _ in 0..pixels {
            let p = (self.pos.0 + dx, self.pos.1 + dy);
            if !map.fits(p, false) || others.iter().any(|&o| map::overlaps(p, o)) {
                break;
            }
            self.pos = p;
            self.tread_distance=self.tread_distance.wrapping_add(1);
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Bullet {
    #[serde(with = "vec2_serde")]
    pub pos: Vec2,
    pub dir: Dir,
    pub friendly: bool,
    pub damage: u8,
    pub siege: bool,
    #[serde(default)] pub protect_hq:bool,
    pub speed: u32,
}
mod vec2_serde {
    use macroquad::prelude::*;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(v: &Vec2, s: S) -> Result<S::Ok, S::Error> {
        (v.x, v.y).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec2, D::Error> {
        let (x, y) = <(f32, f32)>::deserialize(d)?;
        Ok(vec2(x, y))
    }
}
mod map_serde {
    use crate::map::Map;
    use serde::{de::Error, Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(m: &Map, s: S) -> Result<S::Ok, S::Error> {
        m.encode().serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Map, D::Error> {
        Map::parse(&String::deserialize(d)?).map_err(D::Error::custom)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Ai {
    Assault,
    Sweep,
    Hunt,
}
impl Ai {
    pub const ALL: [Self; 3] = [Self::Assault, Self::Sweep, Self::Hunt];
    pub fn name(self) -> &'static str {
        match self {
            Self::Assault => "HQ assault",
            Self::Sweep => "Explore / sweep",
            Self::Hunt => "Hunt player",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Status {
    Playing,
    Won,
    Lost,
}
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub dir: Option<Dir>,
    pub fire: bool,
}
/// A mystery vehicle crate; the result is rolled at spawn and saved.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pickup {
    pub cell: Cell,
    pub kind: TankKind,
}
// Ephemeral rendering events: never influence gameplay or the pickup RNG.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FxKind { Spark, Blast, Spawn, Transform }
#[derive(Clone,Copy,Debug)]
pub struct Fx { pub pos:Vec2, pub kind:FxKind, pub born:u64 }
impl Fx {
    pub fn duration(self)->u64{match self.kind{FxKind::Spark=>18,FxKind::Blast=>84,FxKind::Spawn=>48,FxKind::Transform=>48}}
    pub fn progress(self,tick:u64)->f32{(tick.saturating_sub(self.born) as f32/self.duration() as f32).clamp(0.,1.)}
}
#[derive(Serialize, Deserialize)]
pub struct Game {
    #[serde(with = "map_serde")]
    pub map: Map,
    pub player: Option<Tank>,
    pub enemies: Vec<Tank>,
    pub bullets: Vec<Bullet>,
    #[serde(skip)] pub effects:Vec<Fx>,
    pub pickups: Vec<Pickup>,
    pub last_player_change: Option<(TankKind,u64)>,
    rng_state: u64,
    pub lives: u32,
    pub kills: usize,
    pub status: Status,
    pub base_alive: bool,
    #[serde(default = "default_pickup_knowledge")] pub has_hq:bool,
    pub earned: u32,
    pub total_enemies: usize,
    pub kind: TankKind,
    pub credits: u32,
    pub ai: Ai,
    #[serde(default)]
    pub enemy_knowledge: Knowledge,
    #[serde(default)]
    pub allied_knowledge: Knowledge,
    #[serde(default)]
    pub allies: Vec<Tank>,
    #[serde(default)]
    pub ally_count: u8,
    #[serde(default)]
    pub friendly_fire: bool,
    #[serde(default = "default_pickup_knowledge")] pub pickups_known:bool,
    spawned: usize,
    spawn_timer: u32,
    respawn: u32,
    player_spawn: Cell,
    enemy_spawns: Vec<Cell>,
    tick: u64,
}
fn default_pickup_knowledge()->bool{true}
/// Immutable inputs shared by one team's AI update.
struct TeamContext<'a> {
    map: &'a Map,
    hostiles: &'a [Tank],
    player: Option<Pos>,
    pickups: &'a [Pickup],
    pickups_known:bool,
    hq:Option<Cell>,
    has_hq:bool,
    mode: Ai,
    friendly: bool,
    tick: u64,
}
impl Game {
    pub fn new(map: Map, kind: TankKind) -> Result<Self, String> {
        map.validate()?;
        let player_spawn = map.find(Tile::Player)[0];
        let enemy_spawns = map.find(Tile::Enemy);
        let total_enemies = map.roster.len();
        let has_hq=!map.find(Tile::Base).is_empty();
        let mut p = Tank::new(player_spawn, Dir::Up, kind);
        p.id=1;
        p.shield = 180;
        Ok(Self {
            map,
            player: Some(p),
            enemies: vec![],
            bullets: vec![],
            effects:vec![],
            pickups: vec![],
            last_player_change: None,
            rng_state: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos() as u64,
            lives: 3,
            kills: 0,
            status: Status::Playing,
            base_alive: has_hq,
            has_hq,
            earned: 0,
            total_enemies,
            kind,
            credits: 0,
            ai: Ai::Sweep,
            enemy_knowledge: Knowledge::default(),
            allied_knowledge: Knowledge::default(),
            allies: vec![],
            ally_count: 0,
            friendly_fire: false,
            pickups_known:true,
            spawned: 0,
            spawn_timer: 0,
            respawn: 0,
            player_spawn,
            enemy_spawns,
            tick: 0,
        })
    }
    // SplitMix64. State is part of the save, so restoring a battle does not reroll crates.
    fn random_index(&mut self, n:usize)->usize{
        let n=n as u64;
        let ceiling=u64::MAX-u64::MAX%n;
        loop {
            self.rng_state=self.rng_state.wrapping_add(0x9E3779B97F4A7C15);
            let mut z=self.rng_state;
            z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB);
            z^=z>>31;
            if z<ceiling{return (z%n) as usize;}
        }
    }
    fn drop_pickup(&mut self) {
        let candidates:Vec<_>=(0..=H-map::FOOTPRINT).flat_map(|y|(0..=W-map::FOOTPRINT).map(move|x|(x,y)))
            .filter(|&c|self.clear(map::anchor(c)) && !self.pickups.iter().any(|p|map::overlaps(map::anchor(p.cell),map::anchor(c))))
            .collect();
        if candidates.is_empty(){return;}
        let cell=candidates[self.random_index(candidates.len())];
        let kind=TankKind::ALL[self.random_index(TankKind::ALL.len())];
        self.pickups.push(Pickup{cell,kind});
    }
    fn collect_pickups(&mut self){
        for pickup in std::mem::take(&mut self.pickups){
            let pos=map::anchor(pickup.cell);
            let within=|t:&Tank|{let p=t.center();p.x>=pos.0 as f32&&p.x<(pos.0+HULL) as f32&&p.y>=pos.1 as f32&&p.y<(pos.1+HULL) as f32};
            if let Some(t)=self.player.as_mut().filter(|t|within(t)){
                t.transform(pickup.kind);self.kind=pickup.kind;self.last_player_change=Some((pickup.kind,self.tick));
                self.effects.push(Fx{pos:t.center(),kind:FxKind::Transform,born:self.tick});
            }else if let Some(t)=self.allies.iter_mut().find(|t|within(t)&&(!self.pickups_known||ai::pickup_gain(t,pickup.kind,true)>0)){
                t.transform(pickup.kind);
                self.effects.push(Fx{pos:t.center(),kind:FxKind::Transform,born:self.tick});
            }else if let Some(t)=self.enemies.iter_mut().find(|t|within(t)&&(!self.pickups_known||ai::pickup_gain(t,pickup.kind,false)>0)){
                t.transform(pickup.kind);
                self.effects.push(Fx{pos:t.center(),kind:FxKind::Transform,born:self.tick});
            }else{self.pickups.push(pickup);}
        }
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    /// Presentation only. The selected team's tanks always remain visible;
    /// opposing tanks need a current visual detection in restricted fog mode.
    pub fn tank_visible(
        &self,
        tank: &Tank,
        friendly: bool,
        allied_view: bool,
        show_all: bool,
    ) -> bool {
        if show_all || friendly == allied_view {
            return true;
        }
        if allied_view {
            self.player
                .iter()
                .chain(self.allies.iter())
                .any(|observer| ai::detects(&self.map, observer, tank))
        } else {
            self.enemies
                .iter()
                .any(|observer| ai::detects(&self.map, observer, tank))
        }
    }
    pub fn can_buy(&self) -> bool {
        self.status == Status::Won
            || (self.status == Status::Playing
                && (self.tick == 0 || (self.player.is_none() && self.lives > 0)))
    }
    pub fn set_allies(&mut self, count: u8) {
        if self.tick != 0 {
            return;
        }
        let count = count.min(2);
        if count == self.ally_count && self.allies.len() == count as usize {
            return;
        }
        self.ally_count = count;
        self.allies.clear();
        let mut candidates: Vec<_> = (0..=H - map::FOOTPRINT)
            .flat_map(|y| (0..=W - map::FOOTPRINT).map(move |x| (x, y)))
            .collect();
        candidates.sort_by_key(|&(x, y)| {
            x.abs_diff(self.player_spawn.0) + y.abs_diff(self.player_spawn.1)
        });
        for c in candidates {
            if self.allies.len() >= count as usize {
                break;
            }
            if self.clear(map::anchor(c))
                && !self
                    .enemy_spawns
                    .iter()
                    .any(|&s| map::overlaps(map::anchor(s), map::anchor(c)))
            {
                let mut t = Tank::new(c, Dir::Up, TankKind::Standard);
                t.id=10+self.allies.len() as u32;
                t.shield = 180;
                self.allies.push(t);
            }
        }
    }
    pub fn buy(&mut self, kind: TankKind) -> Result<(), String> {
        if !self.can_buy() {
            return Err("Buy only before battle, after death, or between missions".into());
        }
        if kind == self.kind {
            return Ok(());
        }
        let price = kind.specs().price;
        if price > self.credits {
            return Err("Not enough credits".into());
        }
        self.credits -= price;
        self.kind = kind;
        if let Some(t) = self.player.as_mut() {
            t.kind = kind;
            t.hp = kind.specs().hp;
            t.cooldown = t.cooldown.max(kind.specs().reload);
            t.carry = 0;
        }
        Ok(())
    }
    pub fn restore(&mut self) -> Result<(), String> {
        let in_bounds = |(x, y): Cell| x < W && y < H;
        if !self.enemy_knowledge.valid()
            || !self.allied_knowledge.valid()
            || self.ally_count > 2
            || self.allies.len() > self.ally_count as usize
            || self.total_enemies != self.map.roster.len()
            || self.spawned > self.total_enemies
            || self.kills > self.spawned
            || self.enemies.len() != self.spawned - self.kills
            || self.enemies.len() > MAX_ACTIVE
            || self.lives > 3
            || !in_bounds(self.player_spawn)
            || self.enemy_spawns.is_empty()
            || !self.enemy_spawns.iter().copied().all(in_bounds)
        {
            return Err("Invalid save counters or spawn coordinates".into());
        }
        if self.status == Status::Playing
            && (self.lives == 0 || (self.has_hq && (!self.base_alive || self.map.find(Tile::Base).len()!=1)) || (!self.has_hq && (self.base_alive||!self.map.find(Tile::Base).is_empty())))
        {
            return Err("Invalid active mission".into());
        }
        for t in self
            .player
            .iter()
            .chain(self.enemies.iter())
            .chain(self.allies.iter())
        {
            if t.pos.0 < 0
                || t.pos.1 < 0
                || t.pos.0 > W as i32 * UNIT - HULL
                || t.pos.1 > H as i32 * UNIT - HULL
                || !self.map.fits(t.pos, false)
                || t.hp == 0
                || t.hp > t.kind.specs().hp
                || t.carry >= 120
                || t.target.is_some_and(|c| !in_bounds(c))
                || t.origin.is_some_and(|c| !in_bounds(c))
                || t.route.len()>W*H||t.route.iter().any(|&(x,y)|x>W-map::FOOTPRINT||y>H-map::FOOTPRINT)
                || t.route.windows(2).any(|p|p[0].0.abs_diff(p[1].0)+p[0].1.abs_diff(p[1].1)!=1)
                || t.avoid.is_some_and(|(c,_)|!in_bounds(c))
            {
                return Err("Invalid saved tank".into());
            }
        }
        // Older saves lack tracking IDs. Assign stable IDs without touching the map or RNG.
        if let Some(p)=self.player.as_mut(){if p.id==0{p.id=4-self.lives;}}
        for(i,t)in self.allies.iter_mut().enumerate(){if t.id==0{t.id=10+i as u32;}}
        for(i,t)in self.enemies.iter_mut().enumerate(){if t.id==0{t.id=101+self.spawned as u32*8+i as u32;}}
        if self.player.as_ref().is_some_and(|t| t.kind != self.kind) {
            return Err("Active tank mismatch".into());
        }
        if self.pickups.len()>100 || self.pickups.iter().any(|p|p.cell.0>W-map::FOOTPRINT||p.cell.1>H-map::FOOTPRINT||!self.map.fits(map::anchor(p.cell),false)){
            return Err("Invalid saved transformation crate".into());
        }
        if self.pickups.iter().enumerate().any(|(i,p)|self.pickups[i+1..].iter().any(|q|map::overlaps(map::anchor(p.cell),map::anchor(q.cell)))){
            return Err("Overlapping saved transformation crates".into());
        }
        if self.bullets.len() > 10000
            || self.bullets.iter().any(|b| {
                cell_at(b.pos).is_none()
                    || b.speed == 0
                    || b.speed > 1200
                    || b.damage == 0
                    || b.damage > 2
            })
        {
            return Err("Invalid saved projectile".into());
        }
        Ok(())
    }
    fn clear(&self, p: Pos) -> bool {
        self.map.fits(p, false)
            && !self
                .player
                .as_ref()
                .is_some_and(|t| map::overlaps(t.pos, p))
            && !self
                .enemies
                .iter()
                .chain(self.allies.iter())
                .any(|t| map::overlaps(t.pos, p))
    }
    fn shoot(bullets: &mut Vec<Bullet>, t: &mut Tank, friendly: bool,protect_hq:bool) {
        if t.cooldown == 0 {
            // Start at the muzzle; pixel substeps detect a wall immediately outside the hull.
            bullets.push(Bullet {
                pos: t.center() + t.dir.vec() * (HULL as f32 / 2.),
                dir: t.dir,
                friendly,
                damage: t.kind.specs().damage,
                siege: t.kind.specs().siege,
                protect_hq,
                speed: t.kind.specs().projectile_speed,
            });
            let reload = t.kind.specs().reload;
            t.cooldown = if friendly { reload } else { reload * 2 };
            t.muzzle_flash=7;
        }
    }
    fn drive_team(team:&mut [Tank],knowledge:&mut Knowledge,bullets:&mut Vec<Bullet>,context:TeamContext<'_>){
        let TeamContext{map,hostiles,player,pickups,pickups_known,hq,has_hq,mode,friendly,tick}=context;
        let len=team.len();
        // Alternate priority so the first tank does not always win a reservation.
        for order in 0..len{
            let i=(order+(tick/120) as usize%len)%len;
            let friends:Vec<_>=team.iter().enumerate().filter(|(j,_)|*j!=i).map(|(_,t)|t.pos).chain(player).collect();
            let reserved:Vec<_>=friends.iter().copied().chain(team.iter().enumerate().filter(|(j,_)|*j!=i).filter_map(|(_,t)|t.target.or_else(||t.route.first().copied()).map(map::anchor))).collect();
            let others:Vec<_>=friends.iter().copied().chain(hostiles.iter().map(|t|t.pos)).collect();
            let t=&mut team[i];
            t.timers();
            let mut budget=t.budget(!friendly);
            // Plan at anchors, but carry the pixel budget across consecutive waypoints.
            // A firing decision can briefly interrupt movement; reloading cannot.
            for _ in 0..4{
                if t.target.is_none(){
                    let aligned=t.pos.0%UNIT==0&&t.pos.1%UNIT==0;
                    let c=((t.pos.0/UNIT)as usize,(t.pos.1/UNIT)as usize);
                    if !aligned{
                        // Recover an aligned anchor from old snapshots or a yielding move.
                        let (dx,dy)=t.dir.delta();
                        let x=if dx<0{(t.pos.0+UNIT-1)/UNIT}else{t.pos.0/UNIT};
                        let y=if dy<0{(t.pos.1+UNIT-1)/UNIT}else{t.pos.1/UNIT};
                        t.target=Some((x as usize,y as usize));
                        t.route.clear();
                    }else{
                        if t.cooldown==0{
                            let target=ai::firing_direction(map,t,hostiles,&friends,friendly,hq)
                                .or_else(||if friendly||!has_hq{None}else{
                                    ai::hq_fire(knowledge,map,t,&friends)
                                        .or_else(||if t.intent==ai::Intent::Investigate{ai::investigate_fire(knowledge,map,t,&friends)}else{None})
                                });
                            if let Some(dir)=target{
                                t.dir=dir;
                                Self::shoot(bullets,t,friendly,friendly);
                                t.route.clear();t.next_plan=tick;
                                break;
                            }
                        }
                        if tick>=t.next_plan||t.route.is_empty(){
                            if tick<t.next_plan&&t.route.is_empty(){break;}
                            let avoid=t.avoid.filter(|&(_,until)|tick<until).map(|(c,_)|c);
                            let pickup=pickups.iter().filter_map(|p|{
                                let a=map::anchor(p.cell);let center=vec2((a.0+HULL/2)as f32,(a.1+HULL/2)as f32);
                                if !ai::in_cone(t,center)||!ai::visible(map,t.center(),center,false){return None;}
                                let gain=if pickups_known{ai::pickup_gain(t,p.kind,friendly)}else{ai::expected_pickup_gain(t,friendly)};
                                (gain>0).then_some((p.cell,gain))
                            }).max_by_key(|&(p,gain)|gain*2-(p.0.abs_diff(c.0)+p.1.abs_diff(c.1))as i32*4);
                            let local_contact=hostiles.iter().filter(|e|ai::detects(map,t,e))
                                .min_by(|a,b|t.center().distance_squared(a.center()).total_cmp(&t.center().distance_squared(b.center())))
                                .and_then(|e|knowledge.tracks.iter().find(|track|track.id==e.id).and_then(|track|knowledge.prediction(track,tick)).map(|(c,_)|c).or_else(||cell_at(e.center())));
                            let policy=ai::PlanPolicy{mode,friendly,siege:t.kind.specs().siege,hq,pickup,heading:t.dir,avoid,local_contact,kind:t.kind,has_hq};
                            if let Some(plan)=knowledge.plan(c,policy,&reserved,tick,i+(tick/120)as usize){
                                t.route=plan.route;t.intent=plan.intent;t.next_plan=tick.saturating_add(72);
                            }else{
                                t.route.clear();t.intent=ai::Intent::Yield;t.next_plan=tick.saturating_add(12+i as u64);
                                t.dir=Dir::ALL[(t.dir as usize+1)%4];
                                break;
                            }
                        }
                        if t.route.is_empty(){break;}
                        let n=t.route.remove(0);
                        // A cached route is not permission to move into a newly occupied cell.
                        if c.0.abs_diff(n.0)+c.1.abs_diff(n.1)!=1||reserved.iter().any(|&p|map::overlaps(map::anchor(n),p)){
                            t.route.clear();t.avoid=Some((n,tick.saturating_add(180)));t.next_plan=tick;
                            break;
                        }
                        t.origin=Some(c);t.target=Some(n);t.stalled=0;
                    }
                }
                let Some(target)=t.target else{break;};
                let p=map::anchor(target);
                let delta=((p.0-t.pos.0).signum(),(p.1-t.pos.1).signum());
                if delta==(0,0){t.target=None;t.origin=None;t.stalled=0;if t.route.is_empty(){t.next_plan=tick;}continue;}
                if delta.0!=0&&delta.1!=0{t.target=None;t.route.clear();t.next_plan=tick;break;}
                t.dir=Dir::from_delta(delta);
                // Shoot while traversing a straight firing lane, without turning
                // away from an unfinished cardinal movement segment.
                if t.cooldown==0&&ai::firing_direction(map,t,hostiles,&friends,friendly,hq)==Some(t.dir){
                    Self::shoot(bullets,t,friendly,friendly);
                }
                if budget==0{break;}
                let remaining=(p.0-t.pos.0).abs()+(p.1-t.pos.1).abs();
                let before=t.pos;
                t.step(map,&others,budget.min(remaining));
                let moved=(t.pos.0-before.0).abs()+(t.pos.1-before.1).abs();
                budget-=moved;
                if t.pos==p{
                    knowledge.visit(target);t.target=None;t.origin=None;t.stalled=0;
                    if t.route.is_empty(){t.next_plan=tick;}
                    if budget==0{break;}
                    continue;
                }
                if moved>0{t.stalled=0;break;}
                t.stalled=t.stalled.saturating_add(1);
                let(dx,dy)=t.dir.delta();let next=(t.pos.0+dx,t.pos.1+dy);
                let mut breakable=false;let mut solid=false;
                if next.0>=0&&next.1>=0&&next.0+HULL<=W as i32*UNIT&&next.1+HULL<=H as i32*UNIT{
                    for y in next.1/UNIT..=(next.1+HULL-1)/UNIT{for x in next.0/UNIT..=(next.0+HULL-1)/UNIT{
                        let c=(x as usize,y as usize);let tile=map.get(c);
                        if tile.blocks_tank(){
                            knowledge.learn(c,tile,tick);
                            let can_break=tile.can_demolish(t.kind.specs().siege)&&(!friendly||!ai::protected_wall(map,c,hq));
                            breakable|=can_break;solid|=!can_break;
                        }
                    }}
                }else{solid=true;}
                let can_shoot=breakable&&!solid&&ai::breach_safe(map,t,t.dir,&friends,friendly,hq);
                if can_shoot{Self::shoot(bullets,t,friendly,friendly);}
                // A destructible wall may take several reload cycles, but if no
                // damage is possible, retreat promptly rather than firing forever.
                let timeout=if can_shoot{t.kind.specs().reload*8}else{24};
                if solid||t.stalled>=timeout{
                    t.route.clear();t.intent=ai::Intent::Yield;
                    t.avoid=Some((target,tick.saturating_add(240)));t.next_plan=tick;
                    if let Some(origin)=t.origin.take(){
                        t.target=(map::anchor(origin)!=t.pos).then_some(origin);
                    }else if t.pos.0%UNIT==0&&t.pos.1%UNIT==0{t.target=None;}
                    else{
                        let (dx,dy)=t.dir.delta();
                        let x=if dx<0{(t.pos.0+UNIT-1)/UNIT}else{t.pos.0/UNIT};
                        let y=if dy<0{(t.pos.1+UNIT-1)/UNIT}else{t.pos.1/UNIT};
                        t.target=Some((x as usize,y as usize));
                    }
                    t.stalled=0;
                }
                break;
            }
        }
    }
    pub fn update(&mut self, input: Input, _dt: f32) {
        if self.status != Status::Playing {
            return;
        }
        self.tick = self.tick.wrapping_add(1);
        self.effects.retain(|fx|self.tick.saturating_sub(fx.born)<fx.duration());
        self.spawn_timer = self.spawn_timer.saturating_sub(1);
        self.respawn = self.respawn.saturating_sub(1);
        if self.player.is_none()
            && self.lives > 0
            && self.respawn == 0
            && self.clear(map::anchor(self.player_spawn))
        {
            let mut p = Tank::new(self.player_spawn, Dir::Up, self.kind);
            p.id=4-self.lives;
            p.shield = 240;
            self.effects.push(Fx{pos:p.center(),kind:FxKind::Spawn,born:self.tick});
            self.player = Some(p);
        }
        if self.spawned < self.total_enemies
            && self.enemies.len() < (if self.ally_count > 0 { 3 } else { MAX_ACTIVE })
            && self.spawn_timer == 0
        {
            let n = self.enemy_spawns.len();
            if let Some(c) = (0..n)
                .map(|i| self.enemy_spawns[(i + self.spawned) % n])
                .find(|&c| self.clear(map::anchor(c)))
            {
                let mut t=Tank::new(c,Dir::Down,self.map.roster[self.spawned]);
                t.id=100+self.spawned as u32*8;
                self.effects.push(Fx{pos:t.center(),kind:FxKind::Spawn,born:self.tick});
                self.enemies.push(t);
                self.spawned += 1;
                self.spawn_timer = 144;
            }
        }
        let enemy_positions: Vec<_> = self
            .enemies
            .iter()
            .chain(self.allies.iter())
            .map(|t| t.pos)
            .collect();
        if let Some(p) = self.player.as_mut() {
            p.timers();
            if let Some(d) = input.dir {
                p.dir = d;
                let pixels = p.budget(false);
                p.step(&self.map, &enemy_positions, pixels);
            } else {
                p.carry = 0;
            }
            if input.fire {
                Self::shoot(&mut self.bullets, p, true,false);
            }
        }
        // Sensors run at 10 Hz. Both sides share observations, not hidden map data.
        if self.tick == 1 || self.tick.is_multiple_of(12) {
            let friendly: Vec<_> = self
                .player
                .iter()
                .chain(self.allies.iter())
                .cloned()
                .collect();
            for e in &self.enemies {
                ai::observe(
                    &mut self.enemy_knowledge,
                    &self.map,
                    e,
                    &friendly,
                    self.tick,
                );
            }
            for a in &friendly {
                ai::observe(
                    &mut self.allied_knowledge,
                    &self.map,
                    a,
                    &self.enemies,
                    self.tick,
                );
            }
            self.enemy_knowledge.refresh_hq_estimates(self.has_hq);
        }
        let friendly: Vec<_> = self
            .player
            .iter()
            .chain(self.allies.iter())
            .cloned()
            .collect();
        let player_pos = self.player.as_ref().map(|t| t.pos);
        let own_hq=self.map.find(Tile::Base).first().copied();
        Self::drive_team(
            &mut self.enemies,
            &mut self.enemy_knowledge,
            &mut self.bullets,
            TeamContext {
                map: &self.map,
                hostiles: &friendly,
                player: None,
                pickups: &self.pickups,
                pickups_known:self.pickups_known,hq:None,has_hq:self.has_hq,
                mode: self.ai,
                friendly: false,
                tick: self.tick,
            },
        );
        let hostiles = self.enemies.clone();
        Self::drive_team(
            &mut self.allies,
            &mut self.allied_knowledge,
            &mut self.bullets,
            TeamContext {
                map: &self.map,
                hostiles: &hostiles,
                player: player_pos,
                pickups: &self.pickups,
                pickups_known:self.pickups_known,hq:own_hq,has_hq:self.has_hq,
                mode: self.ai,
                friendly: true,
                tick: self.tick,
            },
        );
        self.collect_pickups();
        let mut drops=0usize;
        let mut survivors = Vec::with_capacity(self.bullets.len());
        for mut b in std::mem::take(&mut self.bullets) {
            let mut travel = b.speed as f32 / 120.;
            let mut stopped = false;
            while travel > 0. {
                let step = travel.min(1.);
                travel -= step;
                b.pos += b.dir.vec() * step;
                if cell_at(b.pos).is_none() {
                    stopped = true;
                    break;
                }
                let d = b.dir.vec();
                let side = vec2(-d.y, d.x) * 3.;
                let mut cells = [b.pos, b.pos + side, b.pos - side]
                    .into_iter()
                    .filter_map(cell_at)
                    .collect::<Vec<_>>();
                // A shell may sample the same cell several times, but damages it only once.
                cells.sort_unstable();
                cells.dedup();
                let memory = if b.friendly {
                    &mut self.allied_knowledge
                } else {
                    &mut self.enemy_knowledge
                };
                if cells.iter().any(|&c| self.map.get(c) == Tile::Base) {
                    for &c in &cells {
                        memory.learn(c, self.map.get(c), self.tick);
                    }
                    if (!b.friendly || self.friendly_fire)&&!b.protect_hq {
                        self.base_alive = false;
                        self.status = Status::Lost;
                        if let Some(c)=self.map.find(Tile::Base).first(){let(x,y)=map::anchor(*c);self.effects.push(Fx{pos:vec2((x+HULL/2)as f32,(y+HULL/2)as f32),kind:FxKind::Blast,born:self.tick});}
                        for c in self.map.find(Tile::Base) {
                            self.map.set(c, Tile::Floor);
                        }
                    }
                    stopped = true;
                    break;
                }
                // Multiple ray samples may touch the same wall unit. Damage it once.
                let mut walls:Vec<_>=cells.into_iter().filter(|&c|self.map.get(c).is_wall())
                    .map(|c|self.map.segment_at(c).map_or(c,|s|s.origin)).collect();
                walls.sort_unstable();walls.dedup();
                let blocked=!walls.is_empty();
                for c in walls{
                    if b.protect_hq&&ai::protected_wall(&self.map,c,own_hq){continue;}
                    for (n,next) in self.map.hit_wall(c,b.siege){memory.learn(n,next,self.tick);}
                }
                if blocked {
                    stopped = true;
                    break;
                }
                // All tanks physically intercept shells, even with friendly damage disabled.
                if let Some(i) = self.enemies.iter().position(|t| hit(t, b.pos)) {
                    if b.friendly || self.friendly_fire {
                        let e = &mut self.enemies[i];
                        e.hp = e.hp.saturating_sub(b.damage);
                        if e.hp == 0 {
                            let e = self.enemies.remove(i);
                            self.effects.push(Fx{pos:e.center(),kind:FxKind::Blast,born:self.tick});
                            self.kills += 1;
                            if b.friendly {
                                drops+=1;
                                self.earned += e.kind.specs().bounty;
                                self.credits = self.credits.saturating_add(e.kind.specs().bounty);
                            }
                        }
                    }
                    if b.friendly {
                        if let Some(c) = cell_at(b.pos) {
                            memory.contact = Some((c, self.tick));
                        }
                    }
                    stopped = true;
                    break;
                }
                if let Some(i) = self.allies.iter().position(|t| hit(t, b.pos)) {
                    if !b.friendly || self.friendly_fire {
                        let a = &mut self.allies[i];
                        if a.shield == 0 {
                            a.hp = a.hp.saturating_sub(b.damage);
                        }
                        if a.hp == 0 {
                            let a=self.allies.remove(i);
                            self.effects.push(Fx{pos:a.center(),kind:FxKind::Blast,born:self.tick});
                        }
                    }
                    if !b.friendly {
                        if let Some(c) = cell_at(b.pos) {
                            memory.contact = Some((c, self.tick));
                        }
                    }
                    stopped = true;
                    break;
                }
                if self.player.as_ref().is_some_and(|t| hit(t, b.pos)) {
                    if !b.friendly || self.friendly_fire {
                        if let Some(p) = self.player.as_mut() {
                            if p.shield == 0 {
                                p.hp = p.hp.saturating_sub(b.damage);
                            }
                        }
                        if self.player.as_ref().is_some_and(|p| p.hp == 0) {
                            if let Some(p)=self.player.take(){self.effects.push(Fx{pos:p.center(),kind:FxKind::Blast,born:self.tick});}
                            self.kind = TankKind::Standard;
                            self.lives -= 1;
                            self.respawn = 120;
                            if self.lives == 0 {
                                self.status = Status::Lost;
                            }
                        }
                    }
                    if !b.friendly {
                        if let Some(c) = cell_at(b.pos) {
                            memory.contact = Some((c, self.tick));
                        }
                    }
                    stopped = true;
                    break;
                }
            }
            if !stopped {
                survivors.push(b);
            }else if cell_at(b.pos).is_some(){
                self.effects.push(Fx{pos:b.pos,kind:FxKind::Spark,born:self.tick});
            }
        }
        self.bullets = survivors;
        for _ in 0..drops { self.drop_pickup(); }
        let mut dead = vec![false; self.bullets.len()];
        for i in 0..self.bullets.len() {
            if dead[i] {
                continue;
            }
            for j in i + 1..self.bullets.len() {
                if !dead[j]
                    && self.bullets[i].friendly != self.bullets[j].friendly
                    && self.bullets[i].pos.distance(self.bullets[j].pos) < 6.
                {
                    dead[i] = true;
                    dead[j] = true;
                    self.effects.push(Fx{pos:(self.bullets[i].pos+self.bullets[j].pos)*0.5,kind:FxKind::Spark,born:self.tick});
                    break;
                }
            }
        }
        let mut i = 0;
        self.bullets.retain(|_| {
            let keep = !dead[i];
            i += 1;
            keep
        });
        if self.status == Status::Playing && self.kills == self.total_enemies {
            self.status = Status::Won;
            self.earned += self.map.victory_bonus;
            self.credits = self.credits.saturating_add(self.map.victory_bonus);
        }
    }
}
fn hit(t: &Tank, p: Vec2) -> bool {
    p.x >= t.pos.0 as f32
        && p.x < (t.pos.0 + HULL) as f32
        && p.y >= t.pos.1 as f32
        && p.y < (t.pos.1 + HULL) as f32
}
#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> Game {
        Game::new(Map::default_map(), TankKind::Standard).unwrap()
    }
    #[test]
    fn immediate_stop_and_turn() {
        let mut g = game();
        let p = g.player.as_ref().unwrap().pos;
        for _ in 0..3 {
            g.update(
                Input {
                    dir: Some(Dir::Right),
                    fire: false,
                },
                STEP,
            );
        }
        let q = g.player.as_ref().unwrap().pos;
        assert!(q.0 > p.0 && q.0 - p.0 < UNIT);
        g.update(Input::default(), STEP);
        assert_eq!(g.player.as_ref().unwrap().pos, q);
        g.update(
            Input {
                dir: Some(Dir::Up),
                fire: false,
            },
            STEP,
        );
        assert!(g.player.as_ref().unwrap().pos.1 < q.1);
    }
    #[test]
    fn brick_degrades_on_each_shot() {
        let mut g = game();
        let c = (4, 4);
        g.map.paint(c, Tile::Brick, map::Shape::Horizontal);
        let p = map::anchor(c);
        for expected in [Tile::BrickDamaged,Tile::BrickCritical,Tile::Floor]{
            g.bullets.push(Bullet {
                pos: vec2(p.0 as f32 + 8., p.1 as f32 + 8.),
                dir: Dir::Right, friendly:true, damage:1,siege:false,protect_hq:false,speed:360,
            });
            g.update(Input::default(), STEP);
            assert_eq!(g.map.get(c), expected);
        }
    }
    #[test]
    fn base_loss() {
        let mut g = game();
        let p = map::anchor(g.map.find(Tile::Base)[0]);
        g.bullets.push(Bullet {
            pos: vec2(p.0 as f32 + 8., p.1 as f32 + 8.),
            dir: Dir::Up,
            friendly: false,
            damage: 1,
            siege:false,protect_hq:false,speed: 360,
        });
        g.update(Input::default(), STEP);
        assert_eq!(g.status, Status::Lost);
    }
    #[test]
    fn replacement_costs_credits() {
        let mut g = game();
        assert!(g.buy(TankKind::Scout).is_err());
        g.credits = 500;
        g.buy(TankKind::Scout).unwrap();
        assert_eq!(g.credits, 350);
        assert_eq!(g.player.as_ref().unwrap().kind, TankKind::Scout);
        g.buy(TankKind::Heavy).unwrap();
        assert_eq!(g.credits, 0);
        assert_eq!(g.player.as_ref().unwrap().hp, 4);
        g.update(Input::default(), STEP);
        assert!(g.buy(TankKind::Standard).is_err());
    }
    #[test]
    fn save_roundtrip() {
        let mut g = game();
        g.update(
            Input {
                dir: Some(Dir::Right),
                fire: true,
            },
            STEP,
        );
        let before = serde_json::to_string(&g).unwrap();
        let mut loaded: Game = serde_json::from_str(&before).unwrap();
        loaded.restore().unwrap();
        assert_eq!(before, serde_json::to_string(&loaded).unwrap());
        g.update(Input::default(), STEP);
        loaded.update(Input::default(), STEP);
        assert_eq!(
            serde_json::to_string(&g).unwrap(),
            serde_json::to_string(&loaded).unwrap()
        );
    }
    #[test]
    fn roster_drives_spawn() {
        let mut g = game();
        g.map.roster[0] = TankKind::Heavy;
        g.update(Input::default(), STEP);
        assert_eq!(g.enemies[0].kind, TankKind::Heavy);
        assert_eq!(g.enemies[0].hp, 4);
    }
}

#[cfg(test)]
#[test]
fn destroyed_upgrade_falls_back_to_standard() {
    let mut g = Game::new(Map::default_map(), TankKind::Scout).unwrap();
    let p = g.player.as_mut().unwrap();
    p.shield = 0;
    let pos = p.center();
    g.bullets.push(Bullet {
        pos,
        dir: Dir::Right,
        friendly: false,
        damage: 2,
            siege:false,protect_hq:false,speed: 360,
    });
    g.update(Input::default(), STEP);
    assert!(g.player.is_none());
    assert_eq!(g.kind, TankKind::Standard);
    assert_eq!(g.lives, 2);
    for _ in 0..121 {
        g.update(Input::default(), STEP);
    }
    assert_eq!(g.player.as_ref().unwrap().kind, TankKind::Standard);
}
#[cfg(test)]
#[test]
fn projectile_speeds_differ() {
    let mut g = Game::new(Map::default_map(), TankKind::Standard).unwrap();
    g.bullets.push(Bullet {
        pos: vec2(200., 45.),
        dir: Dir::Right,
        friendly: true,
        damage: 1,
            siege:false,protect_hq:false,speed: 360,
    });
    g.bullets.push(Bullet {
        pos: vec2(200., 65.),
        dir: Dir::Right,
        friendly: true,
        damage: 1,
            siege:false,protect_hq:false,speed: 480,
    });
    g.update(Input::default(), STEP);
    assert_eq!(g.bullets[0].pos.x, 203.);
    assert_eq!(g.bullets[1].pos.x, 204.);
}

#[cfg(test)]
#[test]
fn friendly_fire_option() {
    let mut g = Game::new(Map::default_map(), TankKind::Standard).unwrap();
    let p = g.player.as_mut().unwrap();
    p.shield = 0;
    let pos = p.center();
    g.bullets.push(Bullet {
        pos,
        dir: Dir::Right,
        friendly: true,
        damage: 1,
            siege:false,protect_hq:false,speed: 360,
    });
    g.update(Input::default(), STEP);
    assert_eq!(g.player.as_ref().unwrap().hp, 2);
    assert!(g.bullets.is_empty());
    g.friendly_fire = true;
    g.bullets.push(Bullet {
        pos,
        dir: Dir::Right,
        friendly: true,
        damage: 1,
            siege:false,protect_hq:false,speed: 360,
    });
    g.update(Input::default(), STEP);
    assert_eq!(g.player.as_ref().unwrap().hp, 1);
}
#[cfg(test)]
#[test]
fn allies_spawn_without_overlap() {
    let mut g = Game::new(Map::default_map(), TankKind::Standard).unwrap();
    g.set_allies(2);
    assert_eq!(g.allies.len(), 2);
    let p = g.player.as_ref().unwrap().pos;
    assert!(g.allies.iter().all(|a| !map::overlaps(a.pos, p)));
    assert!(!map::overlaps(g.allies[0].pos, g.allies[1].pos));
}

#[cfg(test)]
#[test]
fn firing_lane_and_sensor_direction() {
    let m = Map::default_map();
    let shooter = Tank::new((10, 10), Dir::Up, TankKind::Standard);
    let p = shooter.center();
    assert!(ai::in_cone(&shooter, p + vec2(0., -100.)));
    assert!(!ai::in_cone(&shooter, p + vec2(0., 100.)));
    let friend = map::anchor((10, 7));
    assert!(!ai::safe_fire(&m, &shooter, Dir::Up, &[friend], 100.));
    assert!(ai::safe_fire(
        &m,
        &shooter,
        Dir::Up,
        &[map::anchor((15, 7))],
        100.
    ));
}
#[cfg(test)]
#[test]
fn replacement_after_death_and_between_missions() {
    let mut g = Game::new(Map::default_map(), TankKind::Standard).unwrap();
    g.credits = 500;
    g.update(Input::default(), STEP);
    assert!(!g.can_buy());
    g.player = None;
    g.lives = 2;
    assert!(g.buy(TankKind::Scout).is_ok());
    g.status = Status::Won;
    assert!(g.buy(TankKind::Heavy).is_ok());
}

#[cfg(test)]
#[test]
fn fog_visibility_uses_current_detection() {
    let mut g = Game::new(Map::default_map(), TankKind::Standard).unwrap();
    for y in 0..8 {
        for x in 0..10 {
            g.map.set((x, y), Tile::Floor);
        }
    }
    g.player = Some(Tank::new((4, 5), Dir::Up, TankKind::Standard));
    let enemy = Tank::new((4, 1), Dir::Down, TankKind::Standard);
    assert!(g.tank_visible(&enemy, false, true, false));
    g.map.set((4, 3), Tile::Steel);
    g.map.set((5, 3), Tile::Steel);
    assert!(!g.tank_visible(&enemy, false, true, false));
    assert!(g.tank_visible(&enemy, false, true, true));
    assert!(g.tank_visible(&enemy, false, false, false));
    g.map.set((4, 3), Tile::Floor);
    g.map.set((5, 3), Tile::Floor);
    g.player.as_mut().unwrap().dir = Dir::Down;
    assert!(!g.tank_visible(&enemy, false, true, false));
}

#[cfg(test)]
#[test]
fn siege_is_not_the_same_as_tank_damage(){
    let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();let c=(4,4);let p=map::anchor(c);g.map.paint(c,Tile::Reinforced,map::Shape::Horizontal);
    for (siege,expected) in [(false,Tile::Reinforced),(true,Tile::ReinforcedDamaged),(true,Tile::ReinforcedCritical),(true,Tile::Floor)]{
        g.bullets.push(Bullet{pos:vec2(p.0 as f32+8.,p.1 as f32+8.),dir:Dir::Right,friendly:true,damage:2,siege,protect_hq:false,speed:360});g.update(Input::default(),STEP);assert_eq!(g.map.get(c),expected);
    }
}
#[cfg(test)]
#[test]
fn mystery_crates_transform_both_sides_and_survive_save(){
    let mut g=Game::new(Map::default_map(),TankKind::Heavy).unwrap();
    let p=g.player_spawn;g.pickups.push(Pickup{cell:p,kind:TankKind::Standard});g.collect_pickups();assert_eq!(g.kind,TankKind::Standard);assert_eq!(g.player.as_ref().unwrap().hp,2);
    g.update(Input::default(),STEP);let pos=g.enemies[0].pos;let cell=((pos.0/UNIT) as usize,(pos.1/UNIT) as usize);
    g.pickups.push(Pickup{cell,kind:TankKind::Assault});g.collect_pickups();assert_eq!(g.enemies[0].kind,TankKind::Assault);
    g.drop_pickup();assert_eq!(g.pickups.len(),1);
    let json=serde_json::to_string(&g).unwrap();let mut restored:Game=serde_json::from_str(&json).unwrap();restored.restore().unwrap();assert_eq!(json,serde_json::to_string(&restored).unwrap());
    g.drop_pickup();restored.drop_pickup();assert_eq!(serde_json::to_string(&g).unwrap(),serde_json::to_string(&restored).unwrap());
}
#[cfg(test)]
#[test]
fn all_tank_types_can_be_rolled(){let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();g.rng_state=123;let mut counts=[0;4];for _ in 0..4000{counts[g.random_index(4)]+=1;}assert!(counts.iter().all(|&n|(850..1150).contains(&n)));}

#[cfg(test)]
#[test]
fn enemy_kill_drops_one_crate(){
    let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();
    g.rng_state=123;
    g.update(Input::default(),STEP);
    let enemy=&mut g.enemies[0];
    enemy.hp=1;
    let pos=enemy.center();
    g.bullets.push(Bullet{pos,dir:Dir::Right,friendly:true,damage:1,siege:false,protect_hq:false,speed:360});
    g.update(Input::default(),STEP);
    assert_eq!(g.kills,1);
    assert_eq!(g.pickups.len(),1);
    let c=g.pickups[0].cell;
    assert!(g.map.fits(map::anchor(c),false));
    assert_eq!(g.credits,TankKind::Standard.specs().bounty);
}

#[cfg(test)]
#[test]
fn cosmetics_do_not_change_battle_save(){
    let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();
    let before=serde_json::to_string(&g).unwrap();
    g.effects.push(Fx{pos:vec2(50.,50.),kind:FxKind::Blast,born:0});
    assert_eq!(before,serde_json::to_string(&g).unwrap());
    let restored:Game=serde_json::from_str(&before).unwrap();assert!(restored.effects.is_empty());
}
#[cfg(test)]
#[test]
fn shot_and_movement_drive_cosmetics(){
    let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();
    g.update(Input{dir:Some(Dir::Right),fire:true},STEP);
    let t=g.player.as_ref().unwrap();assert!(t.tread_distance>0);assert!(t.muzzle_flash>0);assert_eq!(t.reload_fraction(),0.);
}

#[cfg(test)]
#[test]
fn revealed_pickups_reject_downgrades(){
    let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();
    g.update(Input::default(),STEP);
    let enemy=&mut g.enemies[0];enemy.transform(TankKind::Heavy);
    let c=((enemy.pos.0/UNIT)as usize,(enemy.pos.1/UNIT)as usize);
    g.pickups.push(Pickup{cell:c,kind:TankKind::Scout});
    g.collect_pickups();assert_eq!(g.enemies[0].kind,TankKind::Heavy);assert_eq!(g.pickups.len(),1);
    g.pickups_known=false;g.collect_pickups();assert_eq!(g.enemies[0].kind,TankKind::Scout);assert!(g.pickups.is_empty());
}
#[cfg(test)]
#[test]
fn allied_ai_shell_preserves_hq_wall(){
    let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();
    let c=(19,26);let before=g.map.get(c);assert!(before.is_wall());
    let p=map::anchor(c);
    g.bullets.push(Bullet{pos:vec2(p.0 as f32+8.,p.1 as f32+8.),dir:Dir::Right,friendly:true,damage:2,siege:true,protect_hq:true,speed:360});
    g.update(Input::default(),STEP);assert_eq!(g.map.get(c),before);
}
#[cfg(test)]
#[test]
fn forward_vision_crosses_open_battlefield(){
    let m=Map::default_map();let mut map=m.clone();
    for y in 0..H{for x in 0..W{map.set((x,y),Tile::Floor);}}
    let t=Tank::new((2,2),Dir::Right,TankKind::Standard);
    let other=Tank::new((30,2),Dir::Left,TankKind::Standard);
    assert!(ai::detects(&map,&t,&other));
    map.set((15,3),Tile::Steel);assert!(!ai::detects(&map,&t,&other));
}

#[cfg(test)]
#[test]
fn continuous_navigation_spends_pixel_budget_across_waypoints(){
    let mut map=Map::default_map();
    for y in 0..H{for x in 0..W{map.set((x,y),Tile::Floor);}}
    let mut knowledge=Knowledge::default();
    for y in 0..H{for x in 0..W{knowledge.learn((x,y),Tile::Floor,0);}}
    knowledge.contact=Some(((30,12),0));
    let mut team=vec![Tank::new((2,12),Dir::Right,TankKind::Standard)];
    let mut bullets=vec![];
    for tick in 1..=120{
        Game::drive_team(&mut team,&mut knowledge,&mut bullets,TeamContext{map:&map,hostiles:&[],player:None,pickups:&[],pickups_known:true,hq:None,has_hq:false,mode:Ai::Sweep,friendly:false,tick});
    }
    assert_eq!(team[0].tread_distance,TankKind::Standard.specs().speed*2/3);
    assert!(team[0].pos.0>map::anchor((2,12)).0+UNIT*3);
    assert!(bullets.is_empty());
}

#[cfg(test)]
#[test]
fn no_hq_mission_can_finish_and_resume(){
    let mut m=Map::default_map();
    let hq=m.find(Tile::Base)[0];m.paint(hq,Tile::Floor,map::Shape::Square);
    m.roster=vec![TankKind::Standard];
    let mut g=Game::new(m,TankKind::Standard).unwrap();
    assert!(!g.has_hq);assert!(!g.base_alive);
    let bytes=serde_json::to_string(&g).unwrap();let mut saved:Game=serde_json::from_str(&bytes).unwrap();saved.restore().unwrap();
    g.update(Input::default(),STEP);
    let enemy=&mut g.enemies[0];enemy.hp=1;let pos=enemy.center();
    g.bullets.push(Bullet{pos,dir:Dir::Right,friendly:true,damage:1,siege:false,protect_hq:false,speed:360});
    g.update(Input::default(),STEP);assert_eq!(g.status,Status::Won);
}
