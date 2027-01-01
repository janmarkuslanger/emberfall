use serde::{Deserialize, Serialize};

use crate::hero::Class;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    /// Explodes and leaves the target burning.
    Fire,
    /// Leaps to nearby foes.
    Lightning,
    /// Passes through foes and hurls them back.
    Wind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
    OneHanded,
    TwoHanded,
    /// A sword in each hand, striking twice per attack.
    TwinBlades,
    Bow,
    Magic(Element),
}

impl WeaponKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::OneHanded => "One-handed sword",
            Self::TwoHanded => "Two-handed sword",
            Self::TwinBlades => "Twin swords",
            Self::Bow => "Bow",
            Self::Magic(Element::Fire) => "Fire magic",
            Self::Magic(Element::Lightning) => "Lightning magic",
            Self::Magic(Element::Wind) => "Wind magic",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponId {
    IronSword,
    SteelSword,
    Greatsword,
    DragonboneGreatsword,
    TwinKatanas,
    MoonlitKatanas,
    HuntingBow,
    FrostwoodBow,
    EmberStaff,
    InfernoStaff,
    SparkStaff,
    StormStaff,
    GaleStaff,
    TempestStaff,
}

#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub name: &'static str,
    pub kind: WeaponKind,
    /// Damage of a single strike before attributes.
    pub damage: f32,
    /// Seconds between attacks at base speed.
    pub interval: f32,
    /// Mana spent per attack.
    pub mana: f32,
    /// Reach of a swing, or flight distance of a projectile, in world units.
    pub reach: f32,
    pub price: u32,
}

impl WeaponId {
    pub const ALL: [Self; 14] = [
        Self::IronSword,
        Self::SteelSword,
        Self::Greatsword,
        Self::DragonboneGreatsword,
        Self::TwinKatanas,
        Self::MoonlitKatanas,
        Self::HuntingBow,
        Self::FrostwoodBow,
        Self::EmberStaff,
        Self::InfernoStaff,
        Self::SparkStaff,
        Self::StormStaff,
        Self::GaleStaff,
        Self::TempestStaff,
    ];

    pub fn stats(self) -> Weapon {
        use Element::*;
        use WeaponKind::*;
        let weapon = |name, kind, damage, interval, mana, reach, price| Weapon {
            name,
            kind,
            damage,
            interval,
            mana,
            reach,
            price,
        };
        match self {
            Self::IronSword => weapon("Iron Sword", OneHanded, 14.0, 0.45, 0.0, 28.0, 40),
            Self::SteelSword => weapon("Steel Sword", OneHanded, 23.0, 0.45, 0.0, 28.0, 220),
            Self::Greatsword => weapon("Greatsword", TwoHanded, 27.0, 0.9, 0.0, 36.0, 90),
            Self::DragonboneGreatsword => weapon(
                "Dragonbone Greatsword",
                TwoHanded,
                46.0,
                0.9,
                0.0,
                38.0,
                480,
            ),
            Self::TwinKatanas => weapon("Twin Katanas", TwinBlades, 9.0, 0.5, 0.0, 27.0, 110),
            Self::MoonlitKatanas => {
                weapon("Moonlit Katanas", TwinBlades, 16.0, 0.48, 0.0, 28.0, 460)
            }
            Self::HuntingBow => weapon("Hunting Bow", Bow, 14.0, 0.6, 0.0, 210.0, 50),
            Self::FrostwoodBow => weapon("Frostwood Bow", Bow, 24.0, 0.55, 0.0, 250.0, 260),
            Self::EmberStaff => weapon("Ember Staff", Magic(Fire), 19.0, 0.7, 9.0, 170.0, 80),
            Self::InfernoStaff => weapon("Inferno Staff", Magic(Fire), 33.0, 0.7, 13.0, 190.0, 450),
            Self::SparkStaff => weapon("Spark Staff", Magic(Lightning), 13.0, 0.4, 6.0, 180.0, 80),
            Self::StormStaff => weapon("Storm Staff", Magic(Lightning), 22.0, 0.4, 9.0, 200.0, 320),
            Self::GaleStaff => weapon("Gale Staff", Magic(Wind), 11.0, 0.55, 6.0, 120.0, 80),
            Self::TempestStaff => weapon("Tempest Staff", Magic(Wind), 20.0, 0.5, 9.0, 140.0, 300),
        }
    }

    /// Fighting with two swords at once is the samurai's art; everything else is open to all.
    pub fn usable_by(self, class: Class) -> bool {
        self.stats().kind != WeaponKind::TwinBlades || class == Class::Samurai
    }
}
