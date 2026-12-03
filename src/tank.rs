//! Shared catalog: player purchases and enemy spawns use the same definitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TankKind { Standard, Scout, Heavy, Assault }

#[derive(Clone, Copy, Debug)]
pub struct Specs {
    pub speed: u32, // integer pixels per second
    pub hp: u8,
    pub damage: u8,
    pub reload: u32, // simulation ticks at 120 Hz
    pub price: u32,
    pub bounty: u32,
}
impl TankKind {
    pub const ALL: [Self; 4] = [Self::Standard, Self::Scout, Self::Heavy, Self::Assault];
    pub fn name(self) -> &'static str { match self { Self::Standard=>"Standard", Self::Scout=>"Scout", Self::Heavy=>"Heavy", Self::Assault=>"Assault" } }
    pub fn id(self) -> &'static str { match self { Self::Standard=>"standard", Self::Scout=>"scout", Self::Heavy=>"heavy", Self::Assault=>"assault" } }
    pub fn parse(id: &str) -> Option<Self> { Self::ALL.into_iter().find(|k| k.id() == id) }
    pub fn specs(self) -> Specs { match self {
        Self::Standard => Specs { speed:132, hp:2, damage:1, reload:40, price:0, bounty:60 },
        Self::Scout => Specs { speed:180, hp:1, damage:1, reload:31, price:150, bounty:40 },
        Self::Heavy => Specs { speed:84, hp:4, damage:2, reload:65, price:350, bounty:100 },
        Self::Assault => Specs { speed:108, hp:2, damage:2, reload:28, price:500, bounty:120 },
    } }
}
pub struct Garage { pub credits: u32, pub selected: TankKind, owned: [bool; 4] }
impl Default for Garage {
    fn default() -> Self { Self { credits:0, selected:TankKind::Standard, owned:[true,false,false,false] } }
}
impl Garage {
    pub fn owns(&self, k: TankKind) -> bool { self.owned[k as usize] }
    pub fn select_or_buy(&mut self, k: TankKind) -> Result<(), &'static str> {
        if !self.owns(k) {
            let price=k.specs().price;
            if self.credits < price { return Err("Not enough credits"); }
            self.credits -= price;
            self.owned[k as usize]=true;
        }
        self.selected=k;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn purchase_only_once() {
        let mut g=Garage::default();
        assert!(g.select_or_buy(TankKind::Scout).is_err());
        g.credits=200;
        assert!(g.select_or_buy(TankKind::Scout).is_ok());
        assert_eq!(g.credits,50);
        assert!(g.select_or_buy(TankKind::Scout).is_ok());
        assert_eq!(g.credits,50);
    }
}
