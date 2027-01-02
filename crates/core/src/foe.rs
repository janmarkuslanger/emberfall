use serde::{Deserialize, Serialize};

use crate::weapon::Element;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FoeKind {
    Wolf,
    Bandit,
    BanditArcher,
    Wight,
    FrostTroll,
    BanditChief,
    BarrowKing,
    Dragon,
    Spider,
    Drowned,
    EmberFiend,
    FenWitch,
    CinderLord,
    Bear,
    Scorpion,
    // The army from overseas.
    Orc,
    OrcArcher,
    OrcShaman,
    OrcBerserker,
    Warlord,
    /// People who turned on the hero. They keep their own name and face.
    TurnedBlade,
    TurnedArcher,
    TurnedMage,
    /// Somebody whom the hero has attacked in the street. They keep their own name and face, too.
    Citizen,
    /// The watch of a city.
    Guard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tactic {
    Melee,
    /// Keeps its distance and shoots arrows.
    Ranged,
    /// Keeps its distance and casts.
    Caster(Element),
    /// Bites up close and breathes a fan of fire from afar.
    Dragon,
}

/// What sort of being a foe is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nature {
    Beast,
    Person,
    /// The dead, and spirits of fire and water.
    Unnatural,
}

#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub name: &'static str,
    pub health: f32,
    pub damage: f32,
    pub speed: f32,
    /// Distance at which it notices the hero.
    pub sight: f32,
    pub reach: f32,
    /// Seconds between attacks.
    pub interval: f32,
    /// Body radius used for hit tests.
    pub radius: f32,
    pub xp: u32,
    pub gold: u32,
    pub tactic: Tactic,
}

impl FoeKind {
    pub const ALL: [Self; 25] = [
        Self::Wolf,
        Self::Bandit,
        Self::BanditArcher,
        Self::Wight,
        Self::FrostTroll,
        Self::BanditChief,
        Self::BarrowKing,
        Self::Dragon,
        Self::Spider,
        Self::Drowned,
        Self::EmberFiend,
        Self::FenWitch,
        Self::CinderLord,
        Self::Bear,
        Self::Scorpion,
        Self::Orc,
        Self::OrcArcher,
        Self::OrcShaman,
        Self::OrcBerserker,
        Self::Warlord,
        Self::TurnedBlade,
        Self::TurnedArcher,
        Self::TurnedMage,
        Self::Citizen,
        Self::Guard,
    ];

    pub fn stats(self) -> Foe {
        let melee = Foe {
            name: "",
            health: 0.0,
            damage: 0.0,
            speed: 0.0,
            sight: 110.0,
            reach: 18.0,
            interval: 1.2,
            radius: 7.0,
            xp: 0,
            gold: 0,
            tactic: Tactic::Melee,
        };
        // They know where the hero is and have thought about this for a while.
        let turned = Foe {
            name: "Traitor",
            health: 170.0,
            damage: 13.0,
            speed: 80.0,
            sight: 260.0,
            reach: 23.0,
            interval: 1.0,
            xp: 90,
            gold: 50,
            ..melee
        };
        match self {
            Self::TurnedBlade => turned,
            Self::TurnedArcher => Foe {
                health: 130.0,
                reach: 140.0,
                interval: 1.4,
                tactic: Tactic::Ranged,
                ..turned
            },
            Self::TurnedMage => Foe {
                health: 120.0,
                speed: 70.0,
                reach: 130.0,
                interval: 1.5,
                tactic: Tactic::Caster(Element::Fire),
                ..turned
            },
            // Hardly anything is learned from beating them.
            Self::Citizen => Foe {
                name: "Citizen",
                health: 42.0,
                damage: 5.0,
                speed: 66.0,
                sight: 130.0,
                interval: 1.3,
                xp: 2,
                ..melee
            },
            // Slower than a hero who runs for it, but not by much.
            Self::Guard => Foe {
                name: "City Guard",
                health: 120.0,
                damage: 12.0,
                speed: 92.0,
                sight: 170.0,
                reach: 23.0,
                interval: 1.1,
                xp: 5,
                ..melee
            },
            Self::Wolf => Foe {
                name: "Wolf",
                health: 36.0,
                damage: 7.0,
                speed: 84.0,
                interval: 1.0,
                xp: 12,
                ..melee
            },
            Self::Bandit => Foe {
                name: "Bandit",
                health: 60.0,
                damage: 11.0,
                speed: 66.0,
                reach: 22.0,
                xp: 20,
                gold: 9,
                ..melee
            },
            Self::BanditArcher => Foe {
                name: "Bandit Archer",
                health: 42.0,
                damage: 9.0,
                speed: 60.0,
                sight: 150.0,
                reach: 130.0,
                interval: 1.8,
                xp: 22,
                gold: 10,
                tactic: Tactic::Ranged,
                ..melee
            },
            Self::Wight => Foe {
                name: "Barrow Wight",
                health: 85.0,
                damage: 12.0,
                speed: 52.0,
                reach: 22.0,
                interval: 1.4,
                xp: 32,
                gold: 12,
                ..melee
            },
            Self::FrostTroll => Foe {
                name: "Grimjaw the Frost Troll",
                health: 340.0,
                damage: 20.0,
                speed: 70.0,
                sight: 140.0,
                reach: 30.0,
                interval: 1.5,
                radius: 13.0,
                xp: 150,
                gold: 60,
                ..melee
            },
            Self::BanditChief => Foe {
                name: "Korga Ashhand",
                health: 260.0,
                damage: 15.0,
                speed: 76.0,
                sight: 140.0,
                reach: 26.0,
                radius: 9.0,
                xp: 120,
                gold: 90,
                ..melee
            },
            Self::Spider => Foe {
                name: "Gloom Spider",
                health: 44.0,
                damage: 9.0,
                speed: 92.0,
                sight: 95.0,
                interval: 0.9,
                radius: 8.0,
                xp: 18,
                ..melee
            },
            Self::Bear => Foe {
                name: "Cave Bear",
                health: 130.0,
                damage: 15.0,
                speed: 70.0,
                reach: 24.0,
                interval: 1.5,
                radius: 10.0,
                xp: 42,
                ..melee
            },
            Self::Scorpion => Foe {
                name: "Sand Scorpion",
                health: 78.0,
                damage: 13.0,
                speed: 78.0,
                reach: 24.0,
                radius: 9.0,
                xp: 32,
                ..melee
            },
            Self::Orc => Foe {
                name: "Orc Raider",
                health: 76.0,
                damage: 12.0,
                speed: 64.0,
                sight: 130.0,
                reach: 23.0,
                interval: 1.3,
                radius: 8.0,
                xp: 28,
                gold: 11,
                ..melee
            },
            Self::OrcArcher => Foe {
                name: "Orc Bowman",
                health: 54.0,
                damage: 11.0,
                speed: 58.0,
                sight: 155.0,
                reach: 130.0,
                interval: 1.9,
                radius: 8.0,
                xp: 28,
                gold: 11,
                tactic: Tactic::Ranged,
            },
            Self::OrcShaman => Foe {
                name: "Orc Shaman",
                health: 72.0,
                damage: 14.0,
                speed: 54.0,
                sight: 155.0,
                reach: 125.0,
                interval: 2.0,
                radius: 8.0,
                xp: 42,
                gold: 18,
                tactic: Tactic::Caster(Element::Fire),
            },
            Self::OrcBerserker => Foe {
                name: "Orc Berserker",
                health: 150.0,
                damage: 17.0,
                speed: 82.0,
                sight: 130.0,
                reach: 26.0,
                interval: 1.4,
                radius: 9.0,
                xp: 60,
                gold: 20,
                ..melee
            },
            // Whoever gets to him has come a long way, and has become strong on it.
            Self::Warlord => Foe {
                name: "Ghorrak Oarbreaker",
                health: 6200.0,
                damage: 56.0,
                speed: 78.0,
                sight: 190.0,
                reach: 34.0,
                interval: 1.3,
                radius: 12.0,
                xp: 2400,
                gold: 1200,
                ..melee
            },
            Self::Drowned => Foe {
                name: "Drowned One",
                health: 95.0,
                damage: 11.0,
                speed: 44.0,
                reach: 22.0,
                interval: 1.4,
                xp: 28,
                gold: 8,
                ..melee
            },
            Self::EmberFiend => Foe {
                name: "Ember Fiend",
                health: 70.0,
                damage: 11.0,
                speed: 64.0,
                sight: 150.0,
                reach: 120.0,
                interval: 1.9,
                xp: 34,
                gold: 14,
                tactic: Tactic::Caster(Element::Fire),
                ..melee
            },
            Self::FenWitch => Foe {
                name: "Mother Grell",
                health: 320.0,
                damage: 15.0,
                speed: 74.0,
                sight: 170.0,
                reach: 140.0,
                interval: 1.1,
                radius: 8.0,
                xp: 170,
                gold: 110,
                tactic: Tactic::Caster(Element::Wind),
            },
            Self::CinderLord => Foe {
                name: "Azgrim the Cinder Lord",
                health: 560.0,
                damage: 22.0,
                speed: 66.0,
                sight: 160.0,
                reach: 32.0,
                interval: 1.3,
                radius: 12.0,
                xp: 320,
                gold: 220,
                ..melee
            },
            Self::BarrowKing => Foe {
                name: "The Barrow King",
                health: 400.0,
                damage: 18.0,
                speed: 62.0,
                sight: 140.0,
                reach: 30.0,
                interval: 1.3,
                radius: 10.0,
                xp: 200,
                gold: 120,
                ..melee
            },
            Self::Dragon => Foe {
                name: "Vharnoth the Black Wyrm",
                health: 950.0,
                damage: 24.0,
                speed: 72.0,
                sight: 200.0,
                reach: 38.0,
                interval: 1.7,
                radius: 20.0,
                xp: 800,
                gold: 500,
                tactic: Tactic::Dragon,
            },
        }
    }

    pub fn nature(self) -> Nature {
        match self {
            Self::Wolf
            | Self::Bear
            | Self::Spider
            | Self::Scorpion
            | Self::FrostTroll
            | Self::Dragon => Nature::Beast,
            Self::Bandit
            | Self::BanditArcher
            | Self::BanditChief
            | Self::FenWitch
            | Self::Orc
            | Self::OrcArcher
            | Self::OrcShaman
            | Self::OrcBerserker
            | Self::Warlord
            | Self::TurnedBlade
            | Self::TurnedArcher
            | Self::TurnedMage
            | Self::Citizen
            | Self::Guard => Nature::Person,
            Self::Wight
            | Self::BarrowKing
            | Self::Drowned
            | Self::EmberFiend
            | Self::CinderLord => Nature::Unnatural,
        }
    }

    /// Whether it is somebody from a town. They are only ever knocked out.
    pub fn is_townsfolk(self) -> bool {
        matches!(self, Self::Citizen | Self::Guard)
    }

    /// Named foes exist once and stay dead.
    pub fn is_unique(self) -> bool {
        matches!(
            self,
            Self::FrostTroll
                | Self::BanditChief
                | Self::BarrowKing
                | Self::Dragon
                | Self::FenWitch
                | Self::CinderLord
                | Self::Warlord
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beating_people_from_a_town_teaches_hardly_anything() {
        let least = FoeKind::ALL.into_iter().filter(|foe| !foe.is_townsfolk());
        let least = least.map(|foe| foe.stats().xp).min().unwrap();
        for foe in [FoeKind::Citizen, FoeKind::Guard] {
            let stats = foe.stats();
            assert!((1..least / 2).contains(&stats.xp), "{foe:?}");
            assert_eq!(stats.gold, 0);
        }
    }
}
