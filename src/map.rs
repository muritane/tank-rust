use crate::tank::TankKind;
use std::{collections::VecDeque, fs, path::Path};

pub const W: usize = 40;
pub const H: usize = 30;
pub const UNIT: i32 = 18;
pub const CELL: f32 = UNIT as f32;
pub const FOOTPRINT: usize = 3;
pub const HULL: i32 = UNIT * FOOTPRINT as i32;
pub const DEFAULT_MAP: &str = include_str!("../maps/01.map");
pub type Cell = (usize, usize);
pub type Pos = (i32, i32);
pub const UNREACHABLE: u16 = u16::MAX;
pub const DIRECTIONS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Floor,
    Brick,
    BrickDamaged,
    BrickCritical,
    Reinforced,
    ReinforcedDamaged,
    ReinforcedCritical,
    Steel,
    Water,
    Forest,
    Base,
    Player,
    Enemy,
}
impl Tile {
    pub const ALL: [Self; 9] = [
        Self::Floor,
        Self::Brick,
        Self::Steel,
        Self::Water,
        Self::Forest,
        Self::Base,
        Self::Player,
        Self::Enemy,
        Self::Reinforced,
    ];
    pub fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '.' => Self::Floor,
            '#' => Self::Brick,
            '1' => Self::BrickDamaged,
            '2' => Self::BrickCritical,
            'R' => Self::Reinforced,
            'r' => Self::ReinforcedDamaged,
            '3' => Self::ReinforcedCritical,
            'X' => Self::Steel,
            '~' => Self::Water,
            '+' => Self::Forest,
            'B' => Self::Base,
            'P' => Self::Player,
            'E' => Self::Enemy,
            _ => return None,
        })
    }
    pub fn ch(self) -> char {
        match self {
            Self::Floor => '.',
            Self::Brick => '#',
            Self::BrickDamaged => '1',
            Self::BrickCritical => '2',
            Self::Reinforced => 'R',
            Self::ReinforcedDamaged => 'r',
            Self::ReinforcedCritical => '3',
            Self::Steel => 'X',
            Self::Water => '~',
            Self::Forest => '+',
            Self::Base => 'B',
            Self::Player => 'P',
            Self::Enemy => 'E',
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Floor => "Ground / erase",
            Self::Brick => "Brick wall",
            Self::BrickDamaged => "Damaged brick",
            Self::BrickCritical => "Critical brick",
            Self::Reinforced => "Reinforced wall",
            Self::ReinforcedDamaged => "Damaged reinforced",
            Self::ReinforcedCritical => "Critical reinforced",
            Self::Steel => "Solid steel",
            Self::Water => "Water",
            Self::Forest => "Forest",
            Self::Base => "HQ / base",
            Self::Player => "Player spawn",
            Self::Enemy => "Enemy spawn",
        }
    }
    pub fn blocks_tank(self) -> bool {
        self.is_wall() || matches!(self, Self::Water | Self::Base)
    }
    pub fn is_wall(self) -> bool {
        matches!(self, Self::Brick | Self::BrickDamaged | Self::BrickCritical | Self::Reinforced | Self::ReinforcedDamaged | Self::ReinforcedCritical | Self::Steel)
    }
    pub fn can_demolish(self, siege: bool) -> bool {
        matches!(self, Self::Brick | Self::BrickDamaged | Self::BrickCritical)
            || (siege && matches!(self, Self::Reinforced | Self::ReinforcedDamaged | Self::ReinforcedCritical))
    }
    pub fn after_hit(self, siege: bool) -> Self {
        match self {
            Self::Brick => Self::BrickDamaged,
            Self::BrickDamaged => Self::BrickCritical,
            Self::BrickCritical => Self::Floor,
            Self::Reinforced if siege => Self::ReinforcedDamaged,
            Self::ReinforcedDamaged if siege => Self::ReinforcedCritical,
            Self::ReinforcedCritical if siege => Self::Floor,
            _ => self,
        }
    }
    pub fn wall_stage(self) -> Option<(bool,u8)> {
        Some(match self {
            Self::Brick => (false,3), Self::BrickDamaged => (false,2), Self::BrickCritical => (false,1),
            Self::Reinforced => (true,3), Self::ReinforcedDamaged => (true,2), Self::ReinforcedCritical => (true,1),
            _ => return None,
        })
    }
}
/// Terrain building units; internal collision still works on individual 18px cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape { Horizontal, Vertical, Square }
impl Shape {
    pub fn size(self)->(usize,usize){match self{Self::Horizontal=>(3,1),Self::Vertical=>(1,3),Self::Square=>(3,3)}}
    pub fn code(self)->char{match self{Self::Horizontal=>'H',Self::Vertical=>'V',Self::Square=>'S'}}
    fn parse(s:&str)->Option<Self>{match s{"H"=>Some(Self::Horizontal),"V"=>Some(Self::Vertical),"S"=>Some(Self::Square),_=>None}}
    pub fn label(self)->&'static str{match self{Self::Horizontal=>"3 x 1",Self::Vertical=>"1 x 3",Self::Square=>"3 x 3"}}
    pub fn next(self)->Self{match self{Self::Horizontal=>Self::Vertical,Self::Vertical=>Self::Square,Self::Square=>Self::Horizontal}}
    pub fn snap(self,c:Cell)->Cell{let(w,h)=self.size();(c.0/w*w,c.1/h*h)}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment { pub origin:Cell,pub shape:Shape }
impl Segment {
    pub fn in_bounds(self)->bool{let(w,h)=self.shape.size();self.origin.0<=W-w&&self.origin.1<=H-h}
    pub fn cells(self)->impl Iterator<Item=Cell>{
        let(x,y)=self.origin;let(w,h)=self.shape.size();
        (y..y+h).flat_map(move|yy|(x..x+w).map(move|xx|(xx,yy)))
    }
    pub fn contains(self,(x,y):Cell)->bool{let(w,h)=self.shape.size();x>=self.origin.0&&x-self.origin.0<w&&y>=self.origin.1&&y-self.origin.1<h}
}
fn terrain(t:Tile)->bool{t.is_wall()||matches!(t,Tile::Water|Tile::Forest)}
#[derive(Clone, Debug)]
pub struct Map {
    tiles: [[Tile; W]; H],
    pub segments:Vec<Segment>,
    pub roster: Vec<TankKind>,
    pub victory_bonus: u32,
}
impl Map {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        let version = match lines.next() {
            Some("TANK-RUST 2") => 2,
            Some("TANK-RUST 3") => 3,
            Some("TANK-RUST 4") => 4,
            Some("TANK-RUST 5") => 5,
            _ => return Err("Expected TANK-RUST 2, 3, 4 or 5 map".into()),
        };
        let roster_line = lines
            .next()
            .and_then(|s| s.strip_prefix("enemies="))
            .ok_or("Missing enemies= line")?;
        let roster = if roster_line.trim().is_empty() {
            Vec::new()
        } else {
            Self::parse_roster(roster_line)?
        };
        let victory_bonus = lines
            .next()
            .and_then(|s| s.strip_prefix("bonus="))
            .ok_or("Missing bonus= line")?
            .parse::<u32>()
            .map_err(|_| "Invalid victory bonus")?;
        if victory_bonus > 1_000_000 {
            return Err("Victory bonus exceeds 1000000".into());
        }
        let segment_line=if version==5{Some(lines.next().and_then(|s|s.strip_prefix("segments=")).ok_or("Missing segments= line")?)}else{None};
        let rows: Vec<_> = lines.collect();
        if rows.len() != H {
            return Err(format!("Expected {H} terrain rows, found {}", rows.len()));
        }
        let mut map = Self {
            tiles: [[Tile::Floor; W]; H],
            segments:Vec::new(),
            roster,
            victory_bonus,
        };
        for (y, row) in rows.iter().enumerate() {
            if row.chars().count() != W {
                return Err(format!("Row {} must contain {W} cells", y + 1));
            }
            for (x, ch) in row.chars().enumerate() {
                map.tiles[y][x] = Tile::from_char(ch)
                    .ok_or_else(|| format!("Unknown tile '{ch}' at {},{}", x + 1, y + 1))?;
            }
        }
        if version<4 {
            // Migrate only level layouts, not live game snapshots. Preserve anchor types,
            // clamp edge anchors inward and clear the enlarged object footprint.
            let mut objects=Vec::new();
            for tile in [Tile::Base,Tile::Player,Tile::Enemy] {
                for c in map.find(tile) {
                    map.set(c,Tile::Floor);
                    let at=(c.0.min(W-FOOTPRINT),c.1.min(H-FOOTPRINT));
                    if objects.iter().any(|&(p,_)|overlaps(anchor(p),anchor(at))) {
                        return Err("Legacy object footprints overlap after enlargement; adjust the old map".into());
                    }
                    objects.push((at,tile));
                }
            }
            for (at,tile) in objects {
                for y in at.1..at.1+FOOTPRINT {for x in at.0..at.0+FOOTPRINT {map.set((x,y),Tile::Floor);}}
                map.set(at,tile);
            }
        }
        if let Some(line)=segment_line{
            for entry in line.split(',').filter(|s|!s.is_empty()){
                let fields:Vec<_>=entry.split(':').collect();
                if fields.len()!=3{return Err("Expected x:y:H/V/S segment descriptor".into());}
                let x=fields[0].parse::<usize>().map_err(|_|"Invalid segment x")?;
                let y=fields[1].parse::<usize>().map_err(|_|"Invalid segment y")?;
                let shape=Shape::parse(fields[2]).ok_or("Invalid segment shape")?;
                map.segments.push(Segment{origin:(x,y),shape});
            }
            map.validate_segments()?;
        }else{
            map.migrate_segments();
        }
        Ok(map)
    }
    fn validate_segments(&self)->Result<(),String>{
        let mut covered=[[false;W];H];
        for &s in &self.segments{
            if !s.in_bounds(){return Err("Terrain segment is outside map".into());}
            let tile=self.raw(s.origin);
            if !terrain(tile){return Err("Terrain segment must contain terrain".into());}
            for(x,y)in s.cells(){
                if covered[y][x]||self.raw((x,y))!=tile||self.object_at((x,y)).is_some(){
                    return Err("Overlapping, inconsistent or obstructed terrain segment".into());
                }
                covered[y][x]=true;
            }
        }
        for(y,row)in covered.iter().enumerate(){for(x,&is_covered)in row.iter().enumerate(){
            if terrain(self.raw((x,y)))!=is_covered{return Err("Terrain outside a 3-cell segment".into());}
        }}
        Ok(())
    }
    /// Older cell maps are converted deterministically: keep exact rectangles first,
    /// then extend remnants into free ground when possible; discard unfit remnants.
    fn migrate_segments(&mut self){
        let original=self.tiles;
        for(y,row)in original.iter().enumerate(){for(x,&t)in row.iter().enumerate(){if terrain(t){self.set((x,y),Tile::Floor);}}}
        for exact in [true,false]{
            for(y,row)in original.iter().enumerate(){for(x,&t)in row.iter().enumerate(){
                if !terrain(t)||self.segment_at((x,y)).is_some()||self.object_at((x,y)).is_some(){continue;}
                let mut selected=None;
                'shapes:for shape in [Shape::Square,Shape::Horizontal,Shape::Vertical]{
                    let(w,h)=shape.size();
                    for oy in y.saturating_sub(h-1)..=y{
                        for ox in x.saturating_sub(w-1)..=x{
                            let s=Segment{origin:(ox,oy),shape};
                            if s.in_bounds()&&s.cells().all(|(xx,yy)|self.raw((xx,yy))==Tile::Floor&&self.object_at((xx,yy)).is_none()&&(original[yy][xx]==t||(!exact&&original[yy][xx]==Tile::Floor))){
                                selected=Some(s);break 'shapes;
                            }
                        }
                    }
                }
                if let Some(s)=selected{for n in s.cells(){self.set(n,t);}self.segments.push(s);}
            }}
        }
    }
    pub fn parse_roster(s: &str) -> Result<Vec<TankKind>, String> {
        let mut out = Vec::new();
        for entry in s.split(',') {
            let (id, n) = entry
                .trim()
                .split_once(':')
                .ok_or("Expected tank:count entries")?;
            let k = TankKind::parse(id.trim()).ok_or_else(|| format!("Unknown tank '{id}'"))?;
            let n = n
                .trim()
                .parse::<usize>()
                .map_err(|_| "Invalid enemy count")?;
            if n == 0 || n > 100 || out.len() + n > 100 {
                return Err("Enemy roster must contain 1-100 tanks".into());
            }
            out.extend(std::iter::repeat_n(k, n));
        }
        if out.is_empty() {
            return Err("Enemy roster is empty".into());
        }
        Ok(out)
    }
    pub fn roster_string(&self) -> String {
        let mut groups: Vec<(TankKind, usize)> = Vec::new();
        for &k in &self.roster {
            if let Some((last, n)) = groups.last_mut() {
                if *last == k {
                    *n += 1;
                    continue;
                }
            }
            groups.push((k, 1));
        }
        groups
            .into_iter()
            .map(|(k, n)| format!("{}:{n}", k.id()))
            .collect::<Vec<_>>()
            .join(",")
    }
    pub fn default_map() -> Self {
        Self::parse(DEFAULT_MAP).expect("bundled map must parse")
    }
    pub fn get(&self, c: Cell) -> Tile {
        for row in &self.tiles[c.1.saturating_sub(FOOTPRINT-1)..=c.1] {
            if row[c.0.saturating_sub(FOOTPRINT-1)..=c.0].contains(&Tile::Base){return Tile::Base;}
        }
        self.tiles[c.1][c.0]
    }
    pub fn raw(&self, c: Cell) -> Tile {
        self.tiles[c.1][c.0]
    }
    fn object_at(&self, c: Cell) -> Option<Cell> {
        for y in c.1.saturating_sub(FOOTPRINT - 1)..=c.1 {
            for x in c.0.saturating_sub(FOOTPRINT - 1)..=c.0 {
                if matches!(self.raw((x, y)), Tile::Base | Tile::Player | Tile::Enemy) {
                    return Some((x, y));
                }
            }
        }
        None
    }
    pub fn set(&mut self, c: Cell, t: Tile) {
        self.tiles[c.1][c.0] = t;
    }
    pub fn segment_at(&self,c:Cell)->Option<Segment>{
        self.segments.iter().copied().find(|s|s.contains(c))
    }
    fn erase_at(&mut self,c:Cell){
        if let Some(s)=self.segment_at(c){
            self.segments.retain(|&other|other!=s);
            for n in s.cells(){self.set(n,Tile::Floor);}
        }else if let Some(old)=self.object_at(c){self.set(old,Tile::Floor);}
        else{self.set(c,Tile::Floor);}
    }
    pub fn paint(&mut self,c:Cell,t:Tile,shape:Shape){
        if t==Tile::Floor{self.erase_at(c);return;}
        let object=matches!(t,Tile::Base|Tile::Player|Tile::Enemy);
        let s=Segment{origin:c,shape:if object{Shape::Square}else{shape}};
        if !s.in_bounds(){return;}
        if object&&matches!(t,Tile::Base|Tile::Player){for old in self.find(t){self.set(old,Tile::Floor);}}
        if terrain(t)&&self.segment_at(c)==Some(s)&&self.raw(c)==t{return;}
        for n in s.cells(){self.erase_at(n);}
        if object{self.set(c,t);}else if terrain(t){
            for n in s.cells(){self.set(n,t);}
            self.segments.push(s);
        }
    }
    /// Hit one complete wall segment. A destroyed unit is removed from the layout.
    pub fn hit_wall(&mut self,c:Cell,siege:bool)->Vec<(Cell,Tile)>{
        let t=self.get(c);
        if !t.is_wall(){return Vec::new();}
        let next=t.after_hit(siege);
        if let Some(s)=self.segment_at(c){
            for n in s.cells(){self.set(n,next);}
            if next==Tile::Floor{self.segments.retain(|&other|other!=s);}
            s.cells().map(|n|(n,next)).collect()
        }else{
            // Raw cell fixtures are used by low-level collision tests.
            self.set(c,next);vec![(c,next)]
        }
    }
    pub fn find(&self, t: Tile) -> Vec<Cell> {
        (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|&c| self.raw(c) == t)
            .collect()
    }
    pub fn encode(&self) -> String {
        let mut s = format!(
            "TANK-RUST 5\nenemies={}\nbonus={}\nsegments={}\n",
            self.roster_string(),
            self.victory_bonus,
            self.segments.iter().map(|s|format!("{}:{}:{}",s.origin.0,s.origin.1,s.shape.code())).collect::<Vec<_>>().join(",")
        );
        for row in &self.tiles {
            for t in row {
                s.push(t.ch());
            }
            s.push('\n');
        }
        s
    }
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let p = path.as_ref();
        if let Some(parent) = p.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(p, self.encode()).map_err(|e| e.to_string())
    }
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        Self::parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)
    }
    /// Full integer hull collision, including intermediate positions.
    pub fn fits(&self, p: Pos, allow_bricks: bool) -> bool {
        if p.0 < 0 || p.1 < 0 || p.0 + HULL > W as i32 * UNIT || p.1 + HULL > H as i32 * UNIT {
            return false;
        }
        for y in p.1 / UNIT..=(p.1 + HULL - 1) / UNIT {
            for x in p.0 / UNIT..=(p.0 + HULL - 1) / UNIT {
                let t = self.get((x as usize, y as usize));
                if t.blocks_tank() && !(allow_bricks && t.can_demolish(true)) {
                    return false;
                }
            }
        }
        true
    }
    /// At an aligned anchor, a straight shot reaches an adjacent HQ.
    pub fn base_direction(&self, c: Cell) -> Option<(i32, i32)> {
        DIRECTIONS.into_iter().find(|&(dx, dy)| {
            let k = if dx > 0 || dy > 0 { FOOTPRINT as i32 } else { 1 };
            let mid=(FOOTPRINT/2) as i32;
            offset(c, dx*k+dy.abs()*mid, dy*k+dx.abs()*mid).is_some_and(|n| self.get(n)==Tile::Base)
        })
    }
    /// AI uses small-cell anchors; tank positions themselves are integer pixels.
    pub fn distances(&self) -> [[u16; W]; H] {
        let mut d = [[UNREACHABLE; W]; H];
        let mut q = VecDeque::new();
        for (y, row) in d.iter_mut().enumerate() {
            for (x, distance) in row.iter_mut().enumerate() {
                let c = (x, y);
                if self.fits(anchor(c), true) && self.base_direction(c).is_some() {
                    *distance = 0;
                    q.push_back(c);
                }
            }
        }
        while let Some(c) = q.pop_front() {
            for (dx, dy) in DIRECTIONS {
                if let Some(n) = offset(c, dx, dy) {
                    if d[n.1][n.0] == UNREACHABLE && self.fits(anchor(n), true) {
                        d[n.1][n.0] = d[c.1][c.0] + 1;
                        q.push_back(n);
                    }
                }
            }
        }
        d
    }
    pub fn validate(&self) -> Result<(), String> {
        self.validate_segments()?;
        let p = self.find(Tile::Player);
        let b = self.find(Tile::Base);
        let e = self.find(Tile::Enemy);
        if p.len() != 1 || b.len() > 1 || e.is_empty() {
            return Err("Need one player, at most one HQ and at least one enemy spawn".into());
        }
        if self.roster.is_empty() || self.roster.len() > 100 {
            return Err("Enemy roster must contain 1-100 tanks".into());
        }
        let objects: Vec<_> = p.iter().chain(b.iter()).chain(e.iter()).copied().collect();
        for (i, c) in objects.iter().copied().enumerate() {
            if c.0 + FOOTPRINT > W || c.1 + FOOTPRINT > H {
                return Err("Object needs a full 3x3 footprint".into());
            }
            if objects[i + 1..]
                .iter()
                .any(|&n| overlaps(anchor(c), anchor(n)))
            {
                return Err("Object footprints overlap".into());
            }
            if self.raw(c) == Tile::Base {
                for y in c.1..c.1 + FOOTPRINT {
                    for x in c.0..c.0 + FOOTPRINT {
                        if (x, y) != c && self.raw((x, y)) != Tile::Floor {
                            return Err("HQ footprint must be clear".into());
                        }
                    }
                }
            }
        }
        let d=if b.is_empty(){
            // Elimination-only maps must provide a potential tank-width path
            // between the player and enemy spawns, including removable walls.
            let mut d=[[UNREACHABLE;W];H];
            let start=p[0];let mut q=VecDeque::new();
            if self.fits(anchor(start),true){d[start.1][start.0]=0;q.push_back(start);}
            while let Some(c)=q.pop_front(){
                for(dx,dy)in DIRECTIONS{
                    if let Some(n)=offset(c,dx,dy){
                        if d[n.1][n.0]==UNREACHABLE&&self.fits(anchor(n),true){d[n.1][n.0]=d[c.1][c.0]+1;q.push_back(n);}
                    }
                }
            }
            d
        }else{self.distances()};
        for c in p.into_iter().chain(e) {
            if !self.fits(anchor(c), false) {
                return Err(format!(
                    "Spawn at {},{} needs a clear 3x3 area",
                    c.0 + 1,
                    c.1 + 1
                ));
            }
            if d[c.1][c.0] == UNREACHABLE {
                return Err(format!(
                    "Spawn at {},{} has no tank-width route to mission objective",
                    c.0 + 1,
                    c.1 + 1
                ));
            }
        }
        Ok(())
    }
}
pub fn anchor(c: Cell) -> Pos {
    (c.0 as i32 * UNIT, c.1 as i32 * UNIT)
}
pub fn offset(c: Cell, dx: i32, dy: i32) -> Option<Cell> {
    let x = c.0 as i32 + dx;
    let y = c.1 as i32 + dy;
    if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
        Some((x as usize, y as usize))
    } else {
        None
    }
}
pub fn overlaps(a: Pos, b: Pos) -> bool {
    a.0 < b.0 + HULL && b.0 < a.0 + HULL && a.1 < b.1 + HULL && b.1 < a.1 + HULL
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundled_roundtrip() {
        let m = Map::default_map();
        assert!(m.validate().is_ok());
        assert_eq!(Map::parse(&m.encode()).unwrap().encode(), m.encode());
    }
    #[test]
    fn invalid_roster() {
        assert!(Map::parse_roster("heavy:0").is_err());
        assert!(Map::parse_roster("scout:101").is_err());
        assert!(Map::parse_roster("unknown:2").is_err());
    }
    #[test]
    fn exact_hull_collision() {
        let mut m = Map::default_map();
        for y in 0..4 {
            for x in 0..5 {
                m.set((x, y), Tile::Floor);
            }
        }
        m.set((3, 0), Tile::Steel);
        assert!(m.fits((0, 0), false));
        assert!(!m.fits((1, 0), false));
    }
    #[test]
    fn spawn_requires_full_footprint() {
        let mut m = Map::default_map();
        let p = m.find(Tile::Player)[0];
        m.set((p.0 + 1, p.1), Tile::Steel);
        assert!(m.validate().is_err());
    }
    #[test]
    fn no_overlapping_hulls() {
        assert!(overlaps((0, 0), (HULL-1, HULL-1)));
        assert!(!overlaps((0, 0), (HULL, 0)));
    }
    #[test]
    fn rejects_legacy() {
        assert!(Map::parse("....................").is_err());
    }
}

#[cfg(test)]
#[test]
fn headquarters_is_nine_cells() {
    let m = Map::default_map();
    let c = m.find(Tile::Base)[0];
    for y in c.1..c.1+FOOTPRINT {for x in c.0..c.0+FOOTPRINT {assert_eq!(m.get((x,y)),Tile::Base);}}
    assert_eq!(m.find(Tile::Base).len(), 1);
    assert!(!m.fits(anchor(c), false));
}

#[cfg(test)]
#[test]
fn unfinished_roster_roundtrips() {
    let mut m = Map::default_map();
    m.roster.clear();
    let loaded = Map::parse(&m.encode()).unwrap();
    assert!(loaded.roster.is_empty());
    assert!(loaded.validate().is_err());
}

#[cfg(test)]
#[test]
fn wall_materials_and_roundtrip(){
    let mut m=Map::default_map();let c=(4,4);
    let mut brick=Tile::Brick;
    for expected in [Tile::BrickDamaged,Tile::BrickCritical,Tile::Floor]{brick=brick.after_hit(false);assert_eq!(brick,expected);}
    let mut reinforced=Tile::Reinforced;assert_eq!(reinforced.after_hit(false),reinforced);
    for expected in [Tile::ReinforcedDamaged,Tile::ReinforcedCritical,Tile::Floor]{reinforced=reinforced.after_hit(true);assert_eq!(reinforced,expected);}
    assert_eq!(Tile::Steel.after_hit(true),Tile::Steel);
    for tile in [Tile::BrickDamaged,Tile::BrickCritical,Tile::Reinforced,Tile::ReinforcedDamaged,Tile::ReinforcedCritical]{m.paint(c,tile,Shape::Horizontal);assert_eq!(Map::parse(&m.encode()).unwrap().get(c),tile);}
}

#[cfg(test)]
#[test]
fn migrate_v3_anchors_to_three_cells(){
    let mut lines=DEFAULT_MAP.lines().map(str::to_owned).collect::<Vec<_>>();
    lines[0]="TANK-RUST 3".into();
    lines.remove(3);
    let map=Map::parse(&lines.join("\n")).unwrap();
    assert!(map.validate().is_ok());
    assert!(map.encode().starts_with("TANK-RUST 5\n"));
}

#[cfg(test)]
#[test]
fn segments_are_atomic_and_roundtrip(){
    let mut m=Map::default_map();let c=(4,2);
    m.paint(c,Tile::Brick,Shape::Horizontal);
    let s=m.segment_at(c).unwrap();
    assert_eq!(s.cells().count(),3);
    assert_eq!(m.hit_wall((5,2),false).len(),3);
    assert!(s.cells().all(|n|m.get(n)==Tile::BrickDamaged));
    let encoded=m.encode();assert_eq!(Map::parse(&encoded).unwrap().encode(),encoded);
    m.paint((5,2),Tile::Floor,Shape::Square);
    assert!(s.cells().all(|n|m.get(n)==Tile::Floor));
    m.paint((4,2),Tile::Reinforced,Shape::Square);
    let s=m.segment_at((6,4)).unwrap();assert_eq!(s.cells().count(),9);
    m.hit_wall((6,4),false);assert!(s.cells().all(|n|m.get(n)==Tile::Reinforced));
    for _ in 0..3{m.hit_wall((6,4),true);}
    assert!(s.cells().all(|n|m.get(n)==Tile::Floor));assert!(m.segment_at((6,4)).is_none());
}
