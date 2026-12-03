use std::{collections::VecDeque, fs, path::Path};

pub const W: usize = 26;
pub const H: usize = 20;
pub const CELL: f32 = 28.0;
pub const DEFAULT_MAP: &str = include_str!("../maps/01.map");
pub const SAVE_PATH: &str = "maps/custom.map";
pub type Cell = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile { Floor, Brick, Steel, Water, Forest, Base, Player, Enemy }
impl Tile {
    pub const ALL: [Self; 8] = [Self::Floor, Self::Brick, Self::Steel, Self::Water, Self::Forest, Self::Base, Self::Player, Self::Enemy];
    pub fn from_char(c: char) -> Option<Self> { Some(match c { '.' => Self::Floor, '#' => Self::Brick, 'X' => Self::Steel, '~' => Self::Water, '+' => Self::Forest, 'B' => Self::Base, 'P' => Self::Player, 'E' => Self::Enemy, _ => return None }) }
    pub fn ch(self) -> char { match self { Self::Floor => '.', Self::Brick => '#', Self::Steel => 'X', Self::Water => '~', Self::Forest => '+', Self::Base => 'B', Self::Player => 'P', Self::Enemy => 'E' } }
    pub fn name(self) -> &'static str { match self { Self::Floor => "Ground / erase", Self::Brick => "Brick wall", Self::Steel => "Steel wall", Self::Water => "Water", Self::Forest => "Forest", Self::Base => "HQ / base", Self::Player => "Player spawn", Self::Enemy => "Enemy spawn" } }
    pub fn blocks_tank(self) -> bool { matches!(self, Self::Brick | Self::Steel | Self::Water | Self::Base) }
}
#[derive(Clone, Debug)]
pub struct Map { tiles: [[Tile; W]; H] }
impl Map {
    pub fn parse(text: &str) -> Result<Self, String> {
        let rows: Vec<_> = text.lines().collect();
        if rows.len() != H { return Err(format!("Expected {H} rows, found {}", rows.len())); }
        let mut map = Self { tiles: [[Tile::Floor; W]; H] };
        for (y, row) in rows.iter().enumerate() {
            if row.chars().count() != W { return Err(format!("Row {} must contain {W} tiles", y+1)); }
            for (x, ch) in row.chars().enumerate() { map.tiles[y][x] = Tile::from_char(ch).ok_or_else(|| format!("Unknown tile '{ch}' at {},{}", x+1,y+1))?; }
        }
        Ok(map)
    }
    pub fn default_map() -> Self { Self::parse(DEFAULT_MAP).expect("bundled map must be valid") }
    pub fn get(&self, c: Cell) -> Tile { self.tiles[c.1][c.0] }
    pub fn set(&mut self, c: Cell, tile: Tile) { self.tiles[c.1][c.0] = tile; }
    pub fn paint(&mut self, c: Cell, tile: Tile) {
        if matches!(tile, Tile::Base | Tile::Player) { for old in self.find(tile) { self.set(old, Tile::Floor); } }
        self.set(c, tile);
    }
    pub fn find(&self, tile: Tile) -> Vec<Cell> { (0..H).flat_map(|y| (0..W).map(move |x| (x,y))).filter(|&c| self.get(c)==tile).collect() }
    pub fn encode(&self) -> String { let mut s = String::new(); for row in &self.tiles { for t in row { s.push(t.ch()); } s.push('\n'); } s }
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), String> { let p=path.as_ref(); if let Some(parent)=p.parent().filter(|p| !p.as_os_str().is_empty()) { fs::create_dir_all(parent).map_err(|e| e.to_string())?; } fs::write(p,self.encode()).map_err(|e|e.to_string()) }
    pub fn load(path: impl AsRef<Path>) -> Result<Self,String> { Self::parse(&fs::read_to_string(path).map_err(|e| e.to_string())?) }
    pub fn validate(&self) -> Result<(),String> {
        let players=self.find(Tile::Player); let bases=self.find(Tile::Base); let enemies=self.find(Tile::Enemy);
        if players.len()!=1 { return Err("Map requires exactly one player spawn".into()); }
        if bases.len()!=1 { return Err("Map requires exactly one HQ".into()); }
        if enemies.is_empty() { return Err("Map requires at least one enemy spawn".into()); }
        // Treat bricks as traversable for validation, since they can be destroyed.
        let mut seen=[[false;W];H]; let mut q=VecDeque::from([players[0]]); seen[players[0].1][players[0].0]=true;
        while let Some(c)=q.pop_front() { for n in neighbors(c) { if !seen[n.1][n.0] && !matches!(self.get(n),Tile::Steel|Tile::Water|Tile::Base) { seen[n.1][n.0]=true; q.push_back(n); } } }
        if !enemies.iter().all(|&(x,y)|seen[y][x]) { return Err("An enemy spawn is sealed off by steel or water".into()); }
        if !neighbors(bases[0]).any(|(x,y)|seen[y][x]) { return Err("HQ is sealed off by steel or water".into()); }
        Ok(())
    }
}
pub fn offset(c: Cell, dx: i32, dy: i32) -> Option<Cell> { let x=c.0 as i32+dx; let y=c.1 as i32+dy; if x>=0 && y>=0 && x<W as i32 && y<H as i32 { Some((x as usize,y as usize)) } else { None } }
pub fn neighbors(c: Cell) -> impl Iterator<Item=Cell> { [(0,-1),(1,0),(0,1),(-1,0)].into_iter().filter_map(move |(dx,dy)|offset(c,dx,dy)) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_valid_and_roundtrips() { let m=Map::default_map(); assert!(m.validate().is_ok()); assert_eq!(Map::parse(&m.encode()).unwrap().encode(),m.encode()); }
    #[test] fn rejects_bad_dimensions_and_symbols() { assert!(Map::parse(".").is_err()); assert!(Map::parse(&DEFAULT_MAP.replacen('.',"?",1)).is_err()); }
    #[test] fn unique_markers() { let mut m=Map::default_map(); m.paint((0,0),Tile::Player); assert_eq!(m.find(Tile::Player),vec![(0,0)]); }
    #[test] fn rejects_no_enemy() { let mut m=Map::default_map(); for c in m.find(Tile::Enemy) {m.set(c,Tile::Floor);} assert!(m.validate().is_err()); }
}
