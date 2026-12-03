use crate::map::{self, Cell, Map, Pos, Tile, CELL, H, HULL, UNIT, UNREACHABLE, W};
use crate::tank::TankKind;
use macroquad::prelude::*;
use serde::{Serialize, Deserialize};

pub const STEP: f32=1.0/120.0;
const MAX_ACTIVE:usize=4;
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
pub enum Dir{Up,Right,Down,Left}
impl Dir{
    pub const ALL:[Self;4]=[Self::Up,Self::Right,Self::Down,Self::Left];
    pub fn delta(self)->(i32,i32){match self{Self::Up=>(0,-1),Self::Right=>(1,0),Self::Down=>(0,1),Self::Left=>(-1,0)}}
    pub fn vec(self)->Vec2{let(x,y)=self.delta();vec2(x as f32,y as f32)}
    pub fn next(self,c:Cell)->Option<Cell>{let(x,y)=self.delta();map::offset(c,x,y)}
    fn from_delta(d:(i32,i32))->Self{Self::ALL.into_iter().find(|k|k.delta()==d).expect("cardinal direction")}
}
pub fn cell_at(p:Vec2)->Option<Cell>{
    if p.x>=0.&&p.y>=0.&&p.x<W as f32*CELL&&p.y<H as f32*CELL{Some(((p.x/CELL)as usize,(p.y/CELL)as usize))}else{None}
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Tank{
    pub pos:Pos,pub dir:Dir,pub kind:TankKind,pub hp:u8,pub shield:u32,
    cooldown:u32,carry:u32,pub target:Option<Cell>,
}
impl Tank{
    fn new(c:Cell,dir:Dir,kind:TankKind)->Self{Self{pos:map::anchor(c),dir,kind,hp:kind.specs().hp,shield:0,cooldown:0,carry:0,target:None}}
    pub fn center(&self)->Vec2{vec2((self.pos.0+HULL/2)as f32,(self.pos.1+HULL/2)as f32)}
    fn timers(&mut self){self.cooldown=self.cooldown.saturating_sub(1);self.shield=self.shield.saturating_sub(1);}
    fn budget(&mut self,enemy:bool)->i32{
        let speed=self.kind.specs().speed;
        self.carry+=if enemy{speed*2/3}else{speed};
        let pixels=self.carry/120;self.carry%=120;pixels as i32
    }
    fn step(&mut self,map:&Map,others:&[Pos],pixels:i32){
        let(dx,dy)=self.dir.delta();
        for _ in 0..pixels{
            let p=(self.pos.0+dx,self.pos.1+dy);
            if !map.fits(p,false)||others.iter().any(|&o|map::overlaps(p,o)){break;}
            self.pos=p;
        }
    }
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
pub struct Bullet{#[serde(with="vec2_serde")] pub pos:Vec2,pub dir:Dir,pub friendly:bool,pub damage:u8,pub speed:u32}
mod vec2_serde{
    use macroquad::prelude::*;
    use serde::{Serialize,Deserialize,Serializer,Deserializer};
    pub fn serialize<S:Serializer>(v:&Vec2,s:S)->Result<S::Ok,S::Error>{(v.x,v.y).serialize(s)}
    pub fn deserialize<'de,D:Deserializer<'de>>(d:D)->Result<Vec2,D::Error>{let(x,y)=<(f32,f32)>::deserialize(d)?;Ok(vec2(x,y))}
}
mod map_serde{
    use crate::map::Map;
    use serde::{Serialize,Deserialize,Serializer,Deserializer,de::Error};
    pub fn serialize<S:Serializer>(m:&Map,s:S)->Result<S::Ok,S::Error>{m.encode().serialize(s)}
    pub fn deserialize<'de,D:Deserializer<'de>>(d:D)->Result<Map,D::Error>{Map::parse(&String::deserialize(d)?).map_err(D::Error::custom)}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
pub enum Ai{Assault,Sweep,Hunt}
impl Ai{
    pub const ALL:[Self;3]=[Self::Assault,Self::Sweep,Self::Hunt];
    pub fn name(self)->&'static str{match self{Self::Assault=>"HQ assault",Self::Sweep=>"Explore / sweep",Self::Hunt=>"Hunt player"}}
}
fn empty_distances()->[[u16;W];H]{[[UNREACHABLE;W];H]}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
pub enum Status{Playing,Won,Lost}
#[derive(Clone,Copy,Default)]
pub struct Input{pub dir:Option<Dir>,pub fire:bool}
#[derive(Serialize,Deserialize)]
pub struct Game{
    #[serde(with="map_serde")] pub map:Map,pub player:Option<Tank>,pub enemies:Vec<Tank>,pub bullets:Vec<Bullet>,
    pub lives:u32,pub kills:usize,pub status:Status,pub base_alive:bool,pub earned:u32,
    pub total_enemies:usize,
    pub kind:TankKind,pub credits:u32,pub ai:Ai,pub visits:Vec<u32>,
    spawned:usize,spawn_timer:u32,respawn:u32,player_spawn:Cell,
    enemy_spawns:Vec<Cell>,#[serde(skip,default="empty_distances")] distances:[[u16;W];H],tick:u64,
}
impl Game{
    pub fn new(map:Map,kind:TankKind)->Result<Self,String>{
        map.validate()?;
        let player_spawn=map.find(Tile::Player)[0];
        let enemy_spawns=map.find(Tile::Enemy);
        let distances=map.distances();let total_enemies=map.roster.len();
        let mut p=Tank::new(player_spawn,Dir::Up,kind);p.shield=180;
        Ok(Self{map,player:Some(p),enemies:vec![],bullets:vec![],lives:3,kills:0,status:Status::Playing,base_alive:true,earned:0,total_enemies,kind,credits:0,ai:Ai::Sweep,visits:vec![0;W*H],spawned:0,spawn_timer:0,respawn:0,player_spawn,enemy_spawns,distances,tick:0})
    }
    pub fn buy(&mut self,kind:TankKind)->Result<(),String>{
        if self.status!=Status::Playing{return Err("Start the next mission before buying".into());}
        if kind==self.kind{return Ok(());}
        let price=kind.specs().price;
        if price>self.credits{return Err("Not enough credits".into());}
        self.credits-=price;self.kind=kind;
        if let Some(t)=self.player.as_mut(){t.kind=kind;t.hp=kind.specs().hp;t.cooldown=t.cooldown.max(kind.specs().reload);t.carry=0;}
        Ok(())
    }
    pub fn restore(&mut self)->Result<(),String>{
        let in_bounds=|(x,y):Cell|x<W&&y<H;
        if self.visits.len()!=W*H||self.total_enemies!=self.map.roster.len()||self.spawned>self.total_enemies||self.kills>self.spawned||self.enemies.len()!=self.spawned-self.kills||self.enemies.len()>MAX_ACTIVE||self.lives>3||!in_bounds(self.player_spawn)||self.enemy_spawns.is_empty()||!self.enemy_spawns.iter().copied().all(in_bounds){
            return Err("Invalid save counters or spawn coordinates".into());
        }
        if self.status==Status::Playing&&(!self.base_alive||self.lives==0||self.map.find(Tile::Base).len()!=1){return Err("Invalid active mission".into());}
        for t in self.player.iter().chain(self.enemies.iter()){
            if t.pos.0<0||t.pos.1<0||t.pos.0>W as i32*UNIT-HULL||t.pos.1>H as i32*UNIT-HULL||!self.map.fits(t.pos,false)||t.hp==0||t.hp>t.kind.specs().hp||t.carry>=120||t.target.is_some_and(|c|!in_bounds(c)){
                return Err("Invalid saved tank".into());
            }
        }
        if self.player.as_ref().is_some_and(|t|t.kind!=self.kind){return Err("Active tank mismatch".into());}
        if self.bullets.len()>10000||self.bullets.iter().any(|b|cell_at(b.pos).is_none()||b.speed==0||b.speed>1200||b.damage==0||b.damage>2){return Err("Invalid saved projectile".into());}
        self.distances=self.map.distances();Ok(())
    }
    fn clear(&self,p:Pos)->bool{
        self.map.fits(p,false)&&!self.player.as_ref().is_some_and(|t|map::overlaps(t.pos,p))&&!self.enemies.iter().any(|t|map::overlaps(t.pos,p))
    }
    fn shoot(bullets:&mut Vec<Bullet>,t:&mut Tank,friendly:bool){
        if t.cooldown==0{
            // Start at the center so a wall immediately beside the hull cannot be skipped.
            bullets.push(Bullet{pos:t.center(),dir:t.dir,friendly,damage:t.kind.specs().damage,speed:t.kind.specs().projectile_speed});
            let reload=t.kind.specs().reload;t.cooldown=if friendly{reload}else{reload*2};
        }
    }
    pub fn update(&mut self,input:Input,_dt:f32){
        if self.status!=Status::Playing{return;}
        self.tick=self.tick.wrapping_add(1);self.spawn_timer=self.spawn_timer.saturating_sub(1);self.respawn=self.respawn.saturating_sub(1);
        if self.player.is_none()&&self.lives>0&&self.respawn==0&&self.clear(map::anchor(self.player_spawn)){
            let mut p=Tank::new(self.player_spawn,Dir::Up,self.kind);p.shield=240;self.player=Some(p);
        }
        if self.spawned<self.total_enemies&&self.enemies.len()<MAX_ACTIVE&&self.spawn_timer==0{
            let n=self.enemy_spawns.len();
            if let Some(c)=(0..n).map(|i|self.enemy_spawns[(i+self.spawned)%n]).find(|&c|self.clear(map::anchor(c))){
                self.enemies.push(Tank::new(c,Dir::Down,self.map.roster[self.spawned]));self.spawned+=1;self.spawn_timer=144;
            }
        }
        let enemy_positions:Vec<_>=self.enemies.iter().map(|t|t.pos).collect();
        if let Some(p)=self.player.as_mut(){
            p.timers();
            if let Some(d)=input.dir{p.dir=d;let pixels=p.budget(false);p.step(&self.map,&enemy_positions,pixels);}
            else{p.carry=0;}
            if input.fire{Self::shoot(&mut self.bullets,p,true);}
        }
        for i in 0..self.enemies.len(){
            let others:Vec<_>=self.enemies.iter().enumerate().filter(|(j,_)|*j!=i).map(|(_,t)|t.pos).chain(self.player.iter().map(|t|t.pos)).collect();
            let e=&mut self.enemies[i];e.timers();
            if e.target.is_none(){
                let c=((e.pos.0/UNIT)as usize,(e.pos.1/UNIT)as usize);
                self.visits[c.1*W+c.0]=self.visits[c.1*W+c.0].saturating_add(1);
                if let Some(d)=self.map.base_direction(c).filter(|_|self.ai==Ai::Assault||self.tick%600<120){
                    e.dir=Dir::from_delta(d);Self::shoot(&mut self.bullets,e,false);
                }else{
                    let mut options:Vec<_>=Dir::ALL.into_iter().filter_map(|dir|{
                        let n=dir.next(c)?;let pos=map::anchor(n);let distance=self.distances[n.1][n.0];
                        if distance==UNREACHABLE||!self.map.fits(pos,true)||others.iter().any(|&o|map::overlaps(o,pos)){return None;}
                        let priority=match self.ai{
                            Ai::Assault=>distance as u32,
                            Ai::Sweep=>self.visits[n.1*W+n.0].saturating_mul(8).saturating_add(if self.map.fits(pos,false){0}else{3}),
                            Ai::Hunt=>self.player.as_ref().map_or(distance as u32,|p|((p.pos.0-pos.0).abs()+(p.pos.1-pos.1).abs()) as u32/UNIT as u32).saturating_add(self.visits[n.1*W+n.0].min(12)),
                        };
                        Some((priority,(dir as u64+self.tick/60+i as u64)%4,dir,n))
                    }).collect();
                    options.sort_by_key(|v|(v.0,v.1));
                    if let Some(&(_,_,dir,n))=options.first(){e.dir=dir;e.target=Some(n);}
                }
            }
            if let Some(target)=e.target{
                let p=map::anchor(target);
                let remaining=(p.0-e.pos.0).abs()+(p.1-e.pos.1).abs();
                let budget=e.budget(true).min(remaining);
                let before=e.pos;e.step(&self.map,&others,budget);
                if e.pos==p{e.target=None;}
                else if budget>0&&e.pos==before{
                    Self::shoot(&mut self.bullets,e,false);
                    // At an aligned position, replan around a temporarily blocked neighbor.
                    if e.pos.0%UNIT==0&&e.pos.1%UNIT==0&&others.iter().any(|&o|map::overlaps(o,p)){e.target=None;}
                }
            }
            if (self.tick+i as u64*19)%53==0{Self::shoot(&mut self.bullets,e,false);}
        }
        let mut survivors=Vec::with_capacity(self.bullets.len());
        for mut b in std::mem::take(&mut self.bullets){
            b.pos+=b.dir.vec()*(b.speed as f32/120.);
            if cell_at(b.pos).is_none(){continue;}
            // A narrow shell has a small physical radius. This also lets a tank
            // clear both lanes of brick along its 2-cell-wide footprint.
            let d=b.dir.vec();let side=vec2(-d.y,d.x)*3.;
            let cells=[b.pos,b.pos+side,b.pos-side].into_iter().filter_map(cell_at).collect::<Vec<_>>();
            if cells.iter().any(|&c|self.map.get(c)==Tile::Base){
                self.base_alive=false;self.status=Status::Lost;
                for c in self.map.find(Tile::Base){self.map.set(c,Tile::Floor);}continue;
            }
            let mut blocked=false;
            for c in cells{match self.map.get(c){Tile::Brick=>{self.map.set(c,Tile::Floor);blocked=true;},Tile::Steel=>blocked=true,_=>{}}}
            if blocked{continue;}
            if b.friendly{
                if let Some(i)=self.enemies.iter().position(|t|hit(t,b.pos)){
                    let e=&mut self.enemies[i];e.hp=e.hp.saturating_sub(b.damage);
                    if e.hp==0{let e=self.enemies.remove(i);self.kills+=1;self.earned+=e.kind.specs().bounty;self.credits=self.credits.saturating_add(e.kind.specs().bounty);}
                    continue;
                }
            }else if self.player.as_ref().is_some_and(|t|hit(t,b.pos)){
                if let Some(p)=self.player.as_mut(){if p.shield==0{p.hp=p.hp.saturating_sub(b.damage);}}
                if self.player.as_ref().is_some_and(|p|p.hp==0){
                    self.player=None;self.kind=TankKind::Standard;self.lives-=1;self.respawn=120;if self.lives==0{self.status=Status::Lost;}
                }
                continue;
            }
            survivors.push(b);
        }
        self.bullets=survivors;
        let mut dead=vec![false;self.bullets.len()];
        for i in 0..self.bullets.len(){if dead[i]{continue;}for j in i+1..self.bullets.len(){
            if !dead[j]&&self.bullets[i].friendly!=self.bullets[j].friendly&&self.bullets[i].pos.distance(self.bullets[j].pos)<6.{dead[i]=true;dead[j]=true;break;}
        }}
        let mut i=0;self.bullets.retain(|_|{let keep=!dead[i];i+=1;keep});
        if self.status==Status::Playing&&self.kills==self.total_enemies{self.status=Status::Won;self.earned+=self.map.victory_bonus;self.credits=self.credits.saturating_add(self.map.victory_bonus);}
    }
}
fn hit(t:&Tank,p:Vec2)->bool{let d=(t.center()-p).abs();d.x<HULL as f32/2.+2.&&d.y<HULL as f32/2.+2.}
#[cfg(test)]
mod tests{
    use super::*;
    fn game()->Game{Game::new(Map::default_map(),TankKind::Standard).unwrap()}
    #[test]fn immediate_stop_and_turn(){
        let mut g=game();let p=g.player.as_ref().unwrap().pos;
        for _ in 0..3{g.update(Input{dir:Some(Dir::Right),fire:false},STEP);}
        let q=g.player.as_ref().unwrap().pos;assert!(q.0>p.0&&q.0-p.0<UNIT);
        g.update(Input::default(),STEP);assert_eq!(g.player.as_ref().unwrap().pos,q);
        g.update(Input{dir:Some(Dir::Up),fire:false},STEP);assert!(g.player.as_ref().unwrap().pos.1<q.1);
    }
    #[test]fn brick_destroyed(){
        let mut g=game();let c=(4,4);g.map.set(c,Tile::Brick);
        let p=map::anchor(c);g.bullets.push(Bullet{pos:vec2(p.0 as f32+8.,p.1 as f32+8.),dir:Dir::Right,friendly:true,damage:1,speed:360});
        g.update(Input::default(),STEP);assert_eq!(g.map.get(c),Tile::Floor);
    }
    #[test]fn base_loss(){
        let mut g=game();let p=map::anchor(g.map.find(Tile::Base)[0]);
        g.bullets.push(Bullet{pos:vec2(p.0 as f32+8.,p.1 as f32+8.),dir:Dir::Up,friendly:false,damage:1,speed:360});
        g.update(Input::default(),STEP);assert_eq!(g.status,Status::Lost);
    }
    #[test]fn replacement_costs_credits(){let mut g=game();assert!(g.buy(TankKind::Scout).is_err());g.credits=500;g.buy(TankKind::Scout).unwrap();assert_eq!(g.credits,350);assert_eq!(g.player.as_ref().unwrap().kind,TankKind::Scout);g.buy(TankKind::Heavy).unwrap();assert_eq!(g.credits,0);assert_eq!(g.player.as_ref().unwrap().hp,4);}
    #[test]fn save_roundtrip(){let mut g=game();g.update(Input{dir:Some(Dir::Right),fire:true},STEP);let before=serde_json::to_string(&g).unwrap();let mut loaded:Game=serde_json::from_str(&before).unwrap();loaded.restore().unwrap();assert_eq!(before,serde_json::to_string(&loaded).unwrap());g.update(Input::default(),STEP);loaded.update(Input::default(),STEP);assert_eq!(serde_json::to_string(&g).unwrap(),serde_json::to_string(&loaded).unwrap());}
    #[test]fn roster_drives_spawn(){let mut g=game();g.map.roster[0]=TankKind::Heavy;g.update(Input::default(),STEP);assert_eq!(g.enemies[0].kind,TankKind::Heavy);assert_eq!(g.enemies[0].hp,4);}
}

#[cfg(test)]
#[test] fn destroyed_upgrade_falls_back_to_standard(){
    let mut g=Game::new(Map::default_map(),TankKind::Scout).unwrap();
    let p=g.player.as_mut().unwrap();p.shield=0;let pos=p.center();
    g.bullets.push(Bullet{pos,dir:Dir::Right,friendly:false,damage:2,speed:360});
    g.update(Input::default(),STEP);
    assert!(g.player.is_none());assert_eq!(g.kind,TankKind::Standard);assert_eq!(g.lives,2);
    for _ in 0..121{g.update(Input::default(),STEP);}
    assert_eq!(g.player.as_ref().unwrap().kind,TankKind::Standard);
}
#[cfg(test)]
#[test] fn projectile_speeds_differ(){
    let mut g=Game::new(Map::default_map(),TankKind::Standard).unwrap();
    g.bullets.push(Bullet{pos:vec2(200.,45.),dir:Dir::Right,friendly:true,damage:1,speed:360});
    g.bullets.push(Bullet{pos:vec2(200.,65.),dir:Dir::Right,friendly:true,damage:1,speed:480});
    g.update(Input::default(),STEP);
    assert_eq!(g.bullets[0].pos.x,203.);assert_eq!(g.bullets[1].pos.x,204.);
}
