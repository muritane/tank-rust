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
#[derive(Clone, Debug)]
pub struct Map {
    tiles: [[Tile; W]; H],
    pub roster: Vec<TankKind>,
    pub victory_bonus: u32,
}
impl Map {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        let legacy = match lines.next() {
            Some("TANK-RUST 2") => true,
            Some("TANK-RUST 3") => true,
            Some("TANK-RUST 4") => false,
            _ => return Err("Expected TANK-RUST 2, 3 or 4 map".into()),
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
        let rows: Vec<_> = lines.collect();
        if rows.len() != H {
            return Err(format!("Expected {H} terrain rows, found {}", rows.len()));
        }
        let mut map = Self {
            tiles: [[Tile::Floor; W]; H],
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
        if legacy {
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
        Ok(map)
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
        for y in c.1.saturating_sub(FOOTPRINT - 1)..=c.1 {
            for x in c.0.saturating_sub(FOOTPRINT - 1)..=c.0 {
                if self.tiles[y][x] == Tile::Base {
                    return Tile::Base;
                }
            }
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
    pub fn paint(&mut self, c: Cell, t: Tile) {
        if matches!(t, Tile::Base | Tile::Player | Tile::Enemy) {
            if c.0 + FOOTPRINT > W || c.1 + FOOTPRINT > H {
                return;
            }
            if matches!(t, Tile::Base | Tile::Player) {
                for old in self.find(t) {
                    self.set(old, Tile::Floor);
                }
            }
            for y in c.1..c.1 + FOOTPRINT {
                for x in c.0..c.0 + FOOTPRINT {
                    if let Some(old) = self.object_at((x, y)) {
                        self.set(old, Tile::Floor);
                    }
                    self.set((x, y), Tile::Floor);
                }
            }
            self.set(c, t);
        } else {
            if let Some(old) = self.object_at(c) {
                self.set(old, Tile::Floor);
            }
            self.set(c, t);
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
            "TANK-RUST 4\nenemies={}\nbonus={}\n",
            self.roster_string(),
            self.victory_bonus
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
        let p = self.find(Tile::Player);
        let b = self.find(Tile::Base);
        let e = self.find(Tile::Enemy);
        if p.len() != 1 || b.len() != 1 || e.is_empty() {
            return Err("Need one player, one HQ and at least one enemy spawn".into());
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
        let d = self.distances();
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
                    "Spawn at {},{} has no tank-width route to HQ",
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
    for tile in [Tile::BrickDamaged,Tile::BrickCritical,Tile::Reinforced,Tile::ReinforcedDamaged,Tile::ReinforcedCritical]{m.set(c,tile);assert_eq!(Map::parse(&m.encode()).unwrap().get(c),tile);}
}

#[cfg(test)]
#[test]
fn migrate_v3_anchors_to_three_cells(){
    let mut lines=DEFAULT_MAP.lines().map(str::to_owned).collect::<Vec<_>>();
    lines[0]="TANK-RUST 3".into();
    let map=Map::parse(&lines.join("\n")).unwrap();
    assert!(map.validate().is_ok());
    assert!(map.encode().starts_with("TANK-RUST 4\n"));
}
