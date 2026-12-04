use crate::{
    game::{Ai, Game, Status},
    map::Map,
    tank::TankKind,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Serialize, Deserialize)]
struct Manifest {
    name: String,
    levels: Vec<String>,
}
#[derive(Serialize, Deserialize)]
pub struct Session {
    version: u32,
    pub name: String,
    levels: Vec<String>,
    pub index: usize,
    pub game: Game,
    pub speed: f32,
    pub debug: bool,
    #[serde(default)]
    pub allied_view: bool,
    #[serde(default = "default_show_all_tanks")]
    pub show_all_tanks: bool,
    #[serde(default = "default_show_all_tanks")]
    pub reveal_pickups: bool,
}
fn default_show_all_tanks() -> bool {
    true
}
impl Session {
    pub fn bundled() -> Result<Self, String> {
        Self::new(
            "First campaign".into(),
            vec![
                include_str!("../maps/01.map").into(),
                include_str!("../maps/02.map").into(),
            ],
        )
    }
    pub fn from_manifest(path: &Path) -> Result<Self, String> {
        let m: Manifest =
            serde_json::from_str(&fs::read_to_string(path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        if m.levels.is_empty() || m.levels.len() > 100 {
            return Err("Campaign needs 1-100 levels".into());
        }
        let root = path.parent().unwrap_or(Path::new("."));
        let levels = m
            .levels
            .iter()
            .map(|p| fs::read_to_string(root.join(p)).map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(m.name, levels)
    }
    fn new(name: String, levels: Vec<String>) -> Result<Self, String> {
        for level in &levels {
            Map::parse(level)?.validate()?;
        }
        let game = Game::new(
            Map::parse(levels.first().ok_or("Empty campaign")?)?,
            TankKind::Standard,
        )?;
        Ok(Self {
            version: 3,
            name,
            levels,
            index: 0,
            game,
            speed: 1.,
            debug: false,
            allied_view: false,
            show_all_tanks: true,
            reveal_pickups: true,
        })
    }
    pub fn count(&self) -> usize {
        self.levels.len()
    }
    pub fn advance(&mut self) -> Result<(), String> {
        if self.game.status != Status::Won {
            return Err("Complete this mission first".into());
        }
        let next = self.index + 1;
        if next >= self.levels.len() {
            return Err("Campaign complete".into());
        }
        let mut game = Game::new(Map::parse(&self.levels[next])?, self.game.kind)?;
        game.credits = self.game.credits;
        game.ai = self.game.ai;
        game.friendly_fire = self.game.friendly_fire;
        game.pickups_known = self.reveal_pickups;
        game.set_allies(self.game.ally_count);
        self.game = game;
        self.index = next;
        Ok(())
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, bytes).map_err(|e| e.to_string())
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("Save exceeds 16 MiB".into());
        }
        let value:serde_json::Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
        if value.get("version").and_then(serde_json::Value::as_u64)!=Some(3){
            return Err("Old battle saves predate segmented terrain. Start a new campaign; old map layouts can be converted in the editor.".into());
        }
        let mut s: Self = serde_json::from_value(value).map_err(|e| e.to_string())?;
        if s.version != 3
            || s.levels.is_empty()
            || s.levels.len() > 100
            || s.index >= s.levels.len()
            || !s.speed.is_finite()
            || !(0.25..=3.).contains(&s.speed)
        {
            return Err("Unsupported or invalid campaign save".into());
        }
        for m in &s.levels {
            Map::parse(m)?.validate()?;
        }
        s.game.restore()?;
        Ok(s)
    }
    pub fn set_defaults(&mut self, ai: Ai, speed: f32, debug: bool) {
        self.game.ai = ai;
        self.speed = speed;
        self.debug = debug;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn built_in_progression() {
        let mut s = Session::bundled().unwrap();
        assert_eq!(s.count(), 2);
        s.game.status = Status::Won;
        s.game.credits = 123;
        s.game.kind = TankKind::Scout;
        s.advance().unwrap();
        assert_eq!(s.index, 1);
        assert_eq!(s.game.credits, 123);
        assert_eq!(s.game.kind, TankKind::Scout);
    }
}
