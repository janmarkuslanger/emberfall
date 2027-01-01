use serde::{Deserialize, Serialize};

use crate::hero::Class;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

/// How good a weapon is to begin with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    /// What one sets out with.
    Worn,
    Common,
    Fine,
    /// Only found in the far countries and the worst places.
    Legendary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
    RustySword,
    CrookedBow,
    ChippedKatanas,
    CrackedStaff,
    Dawnbreaker,
    Mountainfall,
    SnowAndSilence,
    LastFarewell,
    HeartOfTheWyrm,
    ElderThunder,
    TheOpenSky,
}

#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub name: &'static str,
    pub kind: WeaponKind,
    pub tier: Tier,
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
    pub const ALL: [Self; 25] = [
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
        Self::RustySword,
        Self::CrookedBow,
        Self::ChippedKatanas,
        Self::CrackedStaff,
        Self::Dawnbreaker,
        Self::Mountainfall,
        Self::SnowAndSilence,
        Self::LastFarewell,
        Self::HeartOfTheWyrm,
        Self::ElderThunder,
        Self::TheOpenSky,
    ];

    pub fn stats(self) -> Weapon {
        use Element::*;
        use Tier::*;
        use WeaponKind::*;
        let weapon = |name, kind, tier, [damage, interval, mana, reach]: [f32; 4], price| Weapon {
            name,
            kind,
            tier,
            damage,
            interval,
            mana,
            reach,
            price,
        };
        match self {
            Self::IronSword => weapon("Iron Sword", OneHanded, Common, [14.0, 0.45, 0.0, 28.0], 40),
            Self::SteelSword => {
                weapon("Steel Sword", OneHanded, Fine, [23.0, 0.45, 0.0, 28.0], 220)
            }
            Self::Greatsword => weapon("Greatsword", TwoHanded, Common, [27.0, 0.9, 0.0, 36.0], 90),
            Self::DragonboneGreatsword => weapon(
                "Dragonbone Greatsword",
                TwoHanded,
                Fine,
                [46.0, 0.9, 0.0, 38.0],
                480,
            ),
            Self::TwinKatanas => weapon(
                "Twin Katanas",
                TwinBlades,
                Common,
                [9.0, 0.5, 0.0, 27.0],
                110,
            ),
            Self::MoonlitKatanas => weapon(
                "Moonlit Katanas",
                TwinBlades,
                Fine,
                [16.0, 0.48, 0.0, 28.0],
                460,
            ),
            Self::HuntingBow => weapon("Hunting Bow", Bow, Common, [14.0, 0.6, 0.0, 210.0], 50),
            Self::FrostwoodBow => weapon("Frostwood Bow", Bow, Fine, [24.0, 0.55, 0.0, 250.0], 260),
            Self::EmberStaff => weapon(
                "Ember Staff",
                Magic(Fire),
                Common,
                [19.0, 0.7, 9.0, 170.0],
                80,
            ),
            Self::InfernoStaff => weapon(
                "Inferno Staff",
                Magic(Fire),
                Fine,
                [33.0, 0.7, 13.0, 190.0],
                450,
            ),
            Self::SparkStaff => weapon(
                "Spark Staff",
                Magic(Lightning),
                Common,
                [13.0, 0.4, 6.0, 180.0],
                80,
            ),
            Self::StormStaff => weapon(
                "Storm Staff",
                Magic(Lightning),
                Fine,
                [22.0, 0.4, 9.0, 200.0],
                320,
            ),
            Self::GaleStaff => weapon(
                "Gale Staff",
                Magic(Wind),
                Common,
                [11.0, 0.55, 6.0, 120.0],
                80,
            ),
            Self::TempestStaff => weapon(
                "Tempest Staff",
                Magic(Wind),
                Fine,
                [20.0, 0.5, 9.0, 140.0],
                300,
            ),
            Self::RustySword => weapon("Rusty Sword", OneHanded, Worn, [9.0, 0.45, 0.0, 28.0], 8),
            Self::CrookedBow => weapon("Crooked Bow", Bow, Worn, [9.0, 0.65, 0.0, 190.0], 8),
            Self::ChippedKatanas => weapon(
                "Chipped Katanas",
                TwinBlades,
                Worn,
                [6.0, 0.5, 0.0, 27.0],
                8,
            ),
            Self::CrackedStaff => weapon(
                "Cracked Staff",
                Magic(Fire),
                Worn,
                [12.0, 0.75, 8.0, 150.0],
                8,
            ),
            Self::Dawnbreaker => weapon(
                "Dawnbreaker",
                OneHanded,
                Legendary,
                [35.0, 0.43, 0.0, 30.0],
                900,
            ),
            Self::Mountainfall => weapon(
                "Mountainfall",
                TwoHanded,
                Legendary,
                [70.0, 0.9, 0.0, 40.0],
                1200,
            ),
            Self::SnowAndSilence => weapon(
                "Snow and Silence",
                TwinBlades,
                Legendary,
                [25.0, 0.46, 0.0, 29.0],
                1200,
            ),
            Self::LastFarewell => weapon(
                "Last Farewell",
                Bow,
                Legendary,
                [37.0, 0.52, 0.0, 270.0],
                1000,
            ),
            Self::HeartOfTheWyrm => weapon(
                "Heart of the Wyrm",
                Magic(Fire),
                Legendary,
                [50.0, 0.68, 16.0, 200.0],
                1200,
            ),
            Self::ElderThunder => weapon(
                "Elder Thunder",
                Magic(Lightning),
                Legendary,
                [34.0, 0.38, 11.0, 210.0],
                1100,
            ),
            Self::TheOpenSky => weapon(
                "The Open Sky",
                Magic(Wind),
                Legendary,
                [31.0, 0.48, 11.0, 155.0],
                1100,
            ),
        }
    }

    /// Fighting with two swords at once is the samurai's art; everything else is open to all.
    pub fn usable_by(self, class: Class) -> bool {
        self.stats().kind != WeaponKind::TwinBlades || class == Class::Samurai
    }

    /// What a trader pays for it.
    pub fn resale(self) -> u32 {
        self.stats().price / 4
    }
}
