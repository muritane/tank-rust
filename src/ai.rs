//! Team-shared fog of war, directional sensors and optimistic frontier routing.
use crate::{
    game::{Ai, Dir, Tank},
    map::{self, Cell, Map, Pos, Tile, H, HULL, UNIT, W},
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const FRONT: i32 = 7 * UNIT;
pub const SIDE: i32 = 3 * UNIT;
pub const REAR: i32 = UNIT;
const MEMORY: u64 = 1200;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Knowledge {
    // 0 = unknown; otherwise ASCII tile code. Seen tick + 1 (zero = never).
    pub tiles: Vec<u8>,
    pub seen: Vec<u64>,
    pub visits: Vec<u32>,
    pub contact: Option<(Cell, u64)>,
}
impl Default for Knowledge {
    fn default() -> Self {
        Self {
            tiles: vec![0; W * H],
            seen: vec![0; W * H],
            visits: vec![0; W * H],
            contact: None,
        }
    }
}
pub struct PlanPolicy {
    pub mode: Ai,
    pub friendly: bool,
    pub siege: bool,
    pub pickup: Option<Cell>,
}
impl Knowledge {
    pub fn valid(&self) -> bool {
        self.tiles.len() == W * H
            && self.seen.len() == W * H
            && self.visits.len() == W * H
            && self
                .tiles
                .iter()
                .all(|&b| b == 0 || Tile::from_char(b as char).is_some())
            && self.contact.is_none_or(|((x, y), _)| x < W && y < H)
    }
    pub fn learn(&mut self, c: Cell, t: Tile, tick: u64) {
        let i = c.1 * W + c.0;
        self.tiles[i] = t.ch() as u8;
        self.seen[i] = tick.saturating_add(1);
    }
    pub fn tile(&self, c: Cell) -> Option<Tile> {
        Tile::from_char(self.tiles[c.1 * W + c.0] as char)
    }
    pub fn recent_contact(&self, tick: u64) -> Option<Cell> {
        self.contact
            .filter(|&(_, at)| tick.saturating_sub(at) <= MEMORY)
            .map(|(c, _)| c)
    }
    pub fn visit(&mut self, c: Cell) {
        let i = c.1 * W + c.0;
        self.visits[i] = self.visits[i].saturating_add(1);
    }
    fn fits(&self, c: Cell, siege: bool) -> bool {
        if c.0 + map::FOOTPRINT > W || c.1 + map::FOOTPRINT > H {
            return false;
        }
        (c.1..c.1 + map::FOOTPRINT).all(|y| {
            (c.0..c.0 + map::FOOTPRINT).all(|x| {
                self.tile((x,y)).is_none_or(|t|!t.blocks_tank()||t.can_demolish(siege))
            })
        })
    }
    fn frontier(&self, c: Cell) -> u32 {
        let mut unknown = 0;
        for dy in -2..=3 {
            for dx in -2..=3 {
                if let Some(n) = map::offset(c, dx, dy) {
                    if self.tile(n).is_none() {
                        unknown += 1;
                    }
                }
            }
        }
        unknown
    }
    /// Route over remembered terrain only. Unknown terrain is optimistically passable.
    /// Reservations are team-local; true physical collisions remain in the engine.
    pub fn plan(
        &self,
        start: Cell,
        policy: PlanPolicy,
        blocked: &[Pos],
        tick: u64,
        seed: usize,
    ) -> Option<Cell> {
        let PlanPolicy{mode,friendly,siege,pickup}=policy;
        let mut q = VecDeque::from([start]);
        let mut dist = vec![u16::MAX; W * H];
        let mut first = vec![None; W * H];
        dist[start.1 * W + start.0] = 0;
        let known_hq = (0..W * H)
            .filter(|&i| self.tiles[i] == b'B')
            .map(|i| (i % W, i / W))
            .collect::<Vec<_>>();
        let target = if mode == Ai::Hunt || friendly {
            self.recent_contact(tick)
        } else {
            None
        };
        let mut best: Option<(i64, Cell)> = None;
        while let Some(c) = q.pop_front() {
            let i = c.1 * W + c.0;
            let d = dist[i] as i64;
            if let Some(step) = first[i] {
                let frontier = self.frontier(c) as i64;
                let travel = d * 5;
                let demolition = (c.1..c.1+map::FOOTPRINT)
                    .flat_map(|y|(c.0..c.0+map::FOOTPRINT).map(move|x|(x,y)))
                    .filter(|&n|self.tile(n).is_some_and(|t|t.can_demolish(siege)))
                    .count() as i64*12;
                let revisit = self.visits[i].min(40) as i64 * 4;
                let hunt = target.map(|p| ((p.0.abs_diff(c.0) + p.1.abs_diff(c.1)) as i64) * 13);
                let assault = if !friendly && mode == Ai::Assault {
                    known_hq
                        .iter()
                        .map(|p| ((p.0.abs_diff(c.0) + p.1.abs_diff(c.1)) as i64) * 13)
                        .min()
                } else {
                    None
                };
                // A currently visible mystery crate is attractive to either team, regardless of type.
                let crate_score=pickup.map(|p|((p.0.abs_diff(c.0)+p.1.abs_diff(c.1)) as i64)*28);
                let score=travel+revisit+demolition+crate_score.or(hunt).or(assault).unwrap_or(-frontier*6);
                if pickup==Some(c){return Some(step);}
                if best.is_none_or(|(old, _)| score < old) {
                    best = Some((score, step));
                }
            }
            for k in 0..4 {
                let dir = Dir::ALL[(k + seed) % 4];
                let Some(n) = dir.next(c) else {
                    continue;
                };
                let j = n.1 * W + n.0;
                if dist[j] != u16::MAX
                    || !self.fits(n,siege)
                    || blocked.iter().any(|&p| map::overlaps(map::anchor(n), p))
                {
                    continue;
                }
                dist[j] = dist[i] + 1;
                first[j] = first[i].or(Some(n));
                q.push_back(n);
            }
        }
        best.map(|(_, c)| c)
    }
}
pub fn in_cone(t: &Tank, p: Vec2) -> bool {
    let v = p - t.center();
    let d = t.dir.vec();
    let forward = v.dot(d);
    let lateral = v.dot(vec2(-d.y, d.x)).abs();
    if forward < 0. {
        v.length() <= REAR as f32
    } else if forward <= SIDE as f32 {
        lateral <= SIDE as f32 && v.length() <= FRONT as f32
    } else {
        v.length() <= FRONT as f32 && lateral <= forward * 0.65 + UNIT as f32
    }
}
fn opaque(t: Tile) -> bool {
    t.is_wall() || matches!(t, Tile::Base | Tile::Forest)
}
/// The first opaque cell is visible, the cells beyond it are not.
pub fn visible(map: &Map, from: Vec2, to: Vec2, concealed: bool) -> bool {
    let Some(end) = crate::game::cell_at(to) else {
        return false;
    };
    let start = crate::game::cell_at(from);
    if concealed && map.get(end) == Tile::Forest && from.distance(to) > UNIT as f32 * 1.5 {
        return false;
    }
    if concealed && start == Some(end) && from.distance(to) <= UNIT as f32 * 1.5 {
        return true;
    }
    let n = (from.distance(to) / 4.).ceil().max(1.) as usize;
    for i in 1..n {
        let p = from + (to - from) * (i as f32 / n as f32);
        if let Some(c) = crate::game::cell_at(p) {
            if Some(c) != start && c != end && opaque(map.get(c)) {
                return false;
            }
        }
    }
    true
}
/// Live visual detection; remembered terrain or stale contacts alone cannot reveal a tank.
pub fn detects(map: &Map, observer: &Tank, target: &Tank) -> bool {
    in_cone(observer, target.center()) && visible(map, observer.center(), target.center(), true)
}
pub fn observe(k: &mut Knowledge, map: &Map, t: &Tank, hostiles: &[Tank], tick: u64) {
    let p = t.center();
    let Some(c) = crate::game::cell_at(p) else {
        return;
    };
    for dy in -7..=7 {
        for dx in -7..=7 {
            if let Some(n) = map::offset(c, dx, dy) {
                let q = vec2(
                    (n.0 as f32 + 0.5) * UNIT as f32,
                    (n.1 as f32 + 0.5) * UNIT as f32,
                );
                if in_cone(t, q) && visible(map, p, q, false) {
                    k.learn(n, map.get(n), tick);
                }
            }
        }
    }
    if let Some(enemy) = hostiles
        .iter()
        .filter(|e| detects(map, t, e))
        .min_by(|a, b| {
            p.distance_squared(a.center())
                .total_cmp(&p.distance_squared(b.center()))
        })
    {
        if let Some(c) = crate::game::cell_at(enemy.center()) {
            k.contact = Some((c, tick));
        }
    }
}
/// Scan the actual firing corridor for teammates. This safety check is deliberately
/// conservative; it never grants an AI a hostile target through fog.
pub fn safe_fire(map: &Map, t: &Tank, dir: Dir, friends: &[Pos], limit: f32) -> bool {
    let d = dir.vec();
    let p = t.center();
    let side = vec2(-d.y, d.x);
    for f in friends {
        let q = vec2((f.0 + HULL / 2) as f32, (f.1 + HULL / 2) as f32) - p;
        if q.dot(d) > 0.
            && q.dot(d) < limit + HULL as f32 / 2.
            && q.dot(side).abs() < HULL as f32 / 2. + 4.
        {
            return false;
        }
    }
    // A solid wall terminates the shot; it is safe to shoot it.
    let _ = map;
    true
}
pub fn firing_direction(
    map: &Map,
    t: &Tank,
    hostiles: &[Tank],
    friends: &[Pos],
    friendly: bool,
) -> Option<Dir> {
    let p = t.center();
    for dir in Dir::ALL {
        let d = dir.vec();
        let side = vec2(-d.y, d.x);
        let target = hostiles
            .iter()
            .filter(|e| {
                let v = e.center() - p;
                v.dot(d) > 0. && v.dot(side).abs() < HULL as f32 / 2. && detects(map, t, e)
            })
            .map(|e| p.distance(e.center()))
            .min_by(|a, b| a.total_cmp(b));
        if let Some(dist) = target {
            if safe_fire(map, t, dir, friends, dist) {
                // Do not fire through own HQ, even if a hostile is behind it.
                let mut ok = true;
                for n in 1..(dist / 4.) as i32 {
                    if let Some(c) = crate::game::cell_at(p + d * (n as f32 * 4.)) {
                        if friendly && map.get(c) == Tile::Base {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return Some(dir);
                }
            }
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_and_occlusion() {
        let mut m = Map::default_map();
        for y in 0..7 {
            for x in 0..8 {
                m.set((x, y), Tile::Floor);
            }
        }
        m.set((3, 2), Tile::Forest);
        let a = vec2(2.5 * 18., 2.5 * 18.);
        let b = vec2(4.5 * 18., 2.5 * 18.);
        assert!(!visible(&m, a, b, false));
        assert!(visible(&m, a, vec2(3.5 * 18., 2.5 * 18.), false));
        m.set((3, 2), Tile::Water);
        assert!(visible(&m, a, b, false));
        let k = Knowledge::default();
        assert!(k.tile((3, 2)).is_none());
    }
}

#[cfg(test)]
#[test]
fn remembered_reinforced_wall_requires_siege(){let mut k=Knowledge::default();k.learn((4,4),Tile::ReinforcedDamaged,1);assert!(!k.fits((3,3),false));assert!(k.fits((3,3),true));k.learn((4,4),Tile::Steel,2);assert!(!k.fits((3,3),true));}
