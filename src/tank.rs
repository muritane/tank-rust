//! Shared catalog: player purchases and enemy spawns use the same definitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TankKind {
    Standard,
    Scout,
    Heavy,
    Assault,
}

#[derive(Clone, Copy, Debug)]
pub struct Specs {
    pub speed: u32, // integer pixels per second
    pub hp: u8,
    pub damage: u8,
    pub siege: bool, // separate from damage against tanks
    pub projectile_speed: u32,
    pub reload: u32, // simulation ticks at 120 Hz
    pub price: u32,
    pub bounty: u32,
}
/// Tactical biases; combat capability and role are intentionally independent.
pub struct Role {
    pub name: &'static str,
    pub explore: i32,
    pub fight: i32,
    pub objective: i32,
    pub demolition: u32,
}
impl TankKind {
    pub fn role(self) -> Role {
        match self {
            Self::Scout => Role { name: "Recon", explore: 55, fight: -25, objective: -15, demolition: 4 },
            Self::Standard => Role { name: "Fighter", explore: 5, fight: 45, objective: -12, demolition: 3 },
            Self::Heavy => Role { name: "Breaker", explore: 0, fight: 5, objective: 55, demolition: 1 },
            Self::Assault => Role { name: "Siege", explore: -5, fight: 8, objective: 65, demolition: 1 },
        }
    }
    pub const ALL: [Self; 4] = [Self::Standard, Self::Scout, Self::Heavy, Self::Assault];
    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Scout => "Scout",
            Self::Heavy => "Heavy",
            Self::Assault => "Assault",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Scout => "scout",
            Self::Heavy => "heavy",
            Self::Assault => "assault",
        }
    }
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }
    pub fn specs(self) -> Specs {
        match self {
            Self::Standard => Specs {
                speed: 132,
                hp: 2,
                damage: 1,
                siege: false,
                projectile_speed: 360,
                reload: 40,
                price: 0,
                bounty: 60,
            },
            Self::Scout => Specs {
                speed: 180,
                hp: 1,
                damage: 1,
                siege: false,
                projectile_speed: 480,
                reload: 31,
                price: 150,
                bounty: 40,
            },
            Self::Heavy => Specs {
                speed: 84,
                hp: 4,
                damage: 2,
                siege: false,
                projectile_speed: 300,
                reload: 65,
                price: 350,
                bounty: 100,
            },
            Self::Assault => Specs {
                speed: 108,
                hp: 2,
                damage: 2,
                siege: true,
                projectile_speed: 540,
                reload: 28,
                price: 500,
                bounty: 120,
            },
        }
    }
}
