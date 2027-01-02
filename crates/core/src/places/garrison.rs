//! What waits at a place: foes and treasure.

use super::{PlaceId, PlaceKind, Treasure};
use crate::foe::FoeKind;
use crate::weapon::Tier;

impl PlaceId {
    /// Foes that guard this place, with their tile offsets from its centre.
    pub fn garrison(self) -> &'static [(FoeKind, (i32, i32))] {
        use FoeKind::*;
        match self {
            Self::WolfDen => &[
                (Wolf, (-3, 1)),
                (Wolf, (3, 1)),
                (Wolf, (0, -3)),
                (Wolf, (2, 3)),
                (Wolf, (-2, -2)),
            ],
            Self::AshhandCamp => &[
                (BanditChief, (0, 2)),
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, -6)),
                (BanditArcher, (-4, 5)),
                (BanditArcher, (4, 5)),
            ],
            Self::KingsBarrow => &[
                (BarrowKing, (0, 2)),
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (-3, -5)),
                (Wight, (3, -5)),
            ],
            Self::TrollPass => &[(FrostTroll, (0, 1)), (Wolf, (-4, -3)), (Wolf, (4, -3))],
            Self::WyrmsPeak => &[(Dragon, (0, 1))],
            Self::SpiderHollow => &[
                (Spider, (-3, 1)),
                (Spider, (3, 1)),
                (Spider, (0, -3)),
                (Spider, (2, 3)),
                (Spider, (-2, -2)),
                (Spider, (0, 2)),
            ],
            Self::HagHollow => &[(FenWitch, (0, 2)), (Drowned, (-3, -2)), (Drowned, (3, -2))],
            Self::DrownedChapel => &[
                (Drowned, (-5, -2)),
                (Drowned, (5, -2)),
                (Drowned, (-2, 3)),
                (Drowned, (2, 3)),
                (Drowned, (0, -5)),
            ],
            Self::CinderMaw => &[
                (CinderLord, (0, 1)),
                (EmberFiend, (-6, 0)),
                (EmberFiend, (6, 0)),
                (EmberFiend, (0, -7)),
            ],
            Self::RavenKeep => &[
                (Wight, (-4, -2)),
                (Wight, (4, -2)),
                (BanditArcher, (-3, 4)),
                (BanditArcher, (3, 4)),
                (Wight, (0, 1)),
            ],
            Self::GnarledHollow => &[
                (Spider, (-3, 1)),
                (Spider, (3, 1)),
                (Spider, (0, -3)),
                (Wight, (0, 2)),
            ],
            Self::SunkenGraves => &[
                (Drowned, (-5, -1)),
                (Drowned, (5, -1)),
                (Drowned, (0, -5)),
                (Wight, (-3, 2)),
                (Wight, (3, 2)),
            ],
            Self::HighwaymensCamp => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, 2)),
                (BanditArcher, (-3, 5)),
                (BanditArcher, (3, 5)),
            ],
            Self::FrostfangDen => &[
                (Wight, (0, 2)),
                (Wolf, (-3, 1)),
                (Wolf, (3, 1)),
                (Wolf, (0, -3)),
            ],
            Self::EmberPit => &[
                (EmberFiend, (-3, 1)),
                (EmberFiend, (3, 1)),
                (EmberFiend, (0, -3)),
                (EmberFiend, (0, 2)),
            ],
            Self::HollowTower => &[
                (Wight, (-4, -2)),
                (Wight, (4, -2)),
                (Wight, (0, -4)),
                (Wight, (0, 2)),
                (BanditArcher, (0, 5)),
            ],
            // In caves, a post is the number of a chamber and a step to the side.
            Self::HollowrootCave => &[
                (Wolf, (1, 0)),
                (Spider, (2, 0)),
                (Spider, (3, 1)),
                (Spider, (4, 0)),
                (Spider, (5, -2)),
                (Spider, (5, 2)),
            ],
            Self::TidewaterGrotto => &[
                (Drowned, (1, 0)),
                (Drowned, (2, 0)),
                (Drowned, (3, 0)),
                (Drowned, (4, -1)),
                (Drowned, (5, 2)),
            ],
            Self::OldSilverMine => &[
                (Wight, (1, 0)),
                (Spider, (2, 0)),
                (Wight, (3, 0)),
                (Spider, (4, 0)),
                (Wight, (5, 2)),
            ],
            Self::WeepingCave => &[
                (Spider, (1, 0)),
                (Wight, (2, 0)),
                (Wight, (3, 0)),
                (Wight, (4, 0)),
                (Wight, (5, -2)),
            ],
            Self::FrostveinCavern => &[
                (Wolf, (1, 0)),
                (Wolf, (2, 1)),
                (Wolf, (2, -1)),
                (Wight, (3, 0)),
                (Wight, (4, 0)),
                (Wight, (5, 2)),
            ],
            Self::BlackrootBurrow => &[
                (Spider, (1, 0)),
                (Wolf, (2, 0)),
                (Spider, (3, 0)),
                (Spider, (4, 1)),
                (Wight, (5, 2)),
            ],
            Self::WhisperrootCave => &[
                (Spider, (1, 0)),
                (Spider, (2, 1)),
                (Bear, (3, 0)),
                (Spider, (4, 0)),
                (Spider, (5, -2)),
                (Wight, (5, 2)),
            ],
            Self::FallenSanctum => &[
                (Wight, (-4, -2)),
                (Wight, (4, -2)),
                (Spider, (-3, 4)),
                (Spider, (3, 4)),
                (Wight, (0, 1)),
            ],
            Self::BearclawDen => &[(Bear, (-3, 1)), (Bear, (3, 1)), (Bear, (0, -3))],
            Self::AmberBarrow => &[
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (0, -5)),
                (Wight, (0, 2)),
            ],
            Self::PoachersCamp => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (BanditArcher, (-3, 5)),
                (BanditArcher, (3, 5)),
                (BanditArcher, (0, 2)),
            ],
            Self::SmugglersHole => &[
                (Bandit, (1, 0)),
                (BanditArcher, (2, 0)),
                (Bandit, (3, 0)),
                (Bandit, (4, 1)),
                (BanditArcher, (5, -2)),
                (Bandit, (5, 2)),
            ],
            Self::SunkenAbbey => &[
                (Drowned, (-5, -2)),
                (Drowned, (5, -2)),
                (Drowned, (-2, 4)),
                (Wight, (2, 4)),
                (Drowned, (0, -5)),
            ],
            Self::LeechHollow => &[
                (Drowned, (-3, 1)),
                (Drowned, (3, 1)),
                (Spider, (0, -3)),
                (Drowned, (0, 2)),
            ],
            Self::WreckersCamp => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, 2)),
                (BanditArcher, (-4, 5)),
                (BanditArcher, (4, 5)),
            ],
            Self::BogGraves => &[
                (Drowned, (-5, -1)),
                (Drowned, (5, -1)),
                (Wight, (-3, 2)),
                (Wight, (3, 2)),
            ],
            Self::SingingCaves => &[
                (Scorpion, (1, 0)),
                (Scorpion, (2, 0)),
                (Wight, (3, 0)),
                (Scorpion, (4, 1)),
                (Wight, (5, -2)),
                (Scorpion, (5, 2)),
            ],
            Self::TempleOfTheBuriedSun => &[
                (Wight, (-4, -2)),
                (Wight, (4, -2)),
                (EmberFiend, (-3, 4)),
                (EmberFiend, (3, 4)),
                (Wight, (0, 1)),
            ],
            Self::ScorpionNest => &[
                (Scorpion, (-3, 1)),
                (Scorpion, (3, 1)),
                (Scorpion, (0, -3)),
                (Scorpion, (2, 3)),
                (Scorpion, (-2, -2)),
            ],
            Self::DuneRaidersCamp => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, 2)),
                (Bandit, (0, -6)),
                (BanditArcher, (-4, 5)),
                (BanditArcher, (4, 5)),
            ],
            Self::TombsOfTheNine => &[
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (-3, -5)),
                (Wight, (3, -5)),
                (Scorpion, (0, 2)),
            ],
            Self::DeepSeam => &[
                (Bear, (1, 0)),
                (Spider, (2, 0)),
                (Wight, (3, 0)),
                (Wight, (4, 0)),
                (Wight, (5, -2)),
                (Wight, (5, 2)),
            ],
            Self::BrokenFort => &[
                (Bandit, (-4, -2)),
                (Bandit, (4, -2)),
                (BanditArcher, (-3, 4)),
                (BanditArcher, (3, 4)),
                (Bandit, (0, 1)),
            ],
            Self::GrizzlyHollow => &[
                (Bear, (-3, 1)),
                (Bear, (3, 1)),
                (Bear, (0, -3)),
                (Wolf, (2, 3)),
            ],
            Self::DesertersCamp => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, 2)),
                (BanditArcher, (-4, 5)),
                (BanditArcher, (4, 5)),
            ],
            Self::KhansMound => &[
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (-3, -5)),
                (Wight, (3, -5)),
                (Wight, (0, 2)),
            ],
            Self::EchoCaverns => &[
                (Wolf, (1, 0)),
                (Spider, (2, 0)),
                (Wight, (3, 0)),
                (Wight, (4, 1)),
                (Wight, (5, -2)),
                (Spider, (5, 2)),
            ],
            Self::OldObservatory => &[
                (Wight, (-4, -2)),
                (Wight, (4, -2)),
                (EmberFiend, (0, -4)),
                (Wight, (0, 1)),
            ],
            Self::HowlingDen => &[
                (Wolf, (-3, 1)),
                (Wolf, (3, 1)),
                (Wolf, (0, -3)),
                (Wolf, (2, 3)),
                (Bear, (0, 2)),
            ],
            Self::TollTakersCamp => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, 2)),
                (BanditArcher, (-3, 5)),
                (BanditArcher, (3, 5)),
            ],
            Self::MonksOssuary => &[
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (0, -5)),
                (Wight, (0, 2)),
            ],
            Self::BlueDepths => &[
                (Wolf, (1, 0)),
                (Wight, (2, 0)),
                (Wight, (3, 1)),
                (Wight, (3, -1)),
                (Wight, (4, 0)),
                (Wight, (5, -2)),
                (Wight, (5, 2)),
            ],
            Self::GravesOfTheFirst => &[
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (-3, -5)),
                (Wight, (3, -5)),
                (Wight, (0, 2)),
            ],
            Self::WhiteMaw => &[
                (Bear, (-3, 1)),
                (Bear, (3, 1)),
                (Wolf, (0, -3)),
                (Wolf, (2, 3)),
                (Wolf, (-2, -2)),
            ],
            Self::DrownedLight => &[
                (Drowned, (-5, -2)),
                (Drowned, (5, -2)),
                (Drowned, (-2, 3)),
                (Drowned, (2, 3)),
                (Wight, (0, -5)),
                (Wight, (0, 1)),
            ],
            Self::SeaKingsBarrow => &[
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (-3, -5)),
                (Wight, (3, -5)),
                (Drowned, (-3, 2)),
                (Drowned, (3, 2)),
                (Wight, (0, 2)),
            ],
            Self::ListeningCave => &[
                (Spider, (1, 0)),
                (Drowned, (2, 0)),
                (Spider, (3, 0)),
                (Drowned, (5, 2)),
            ],
            Self::Undertow => &[
                (Drowned, (1, 0)),
                (Drowned, (2, 1)),
                (Drowned, (3, 0)),
                (Wight, (4, 0)),
                (Drowned, (5, -2)),
                (Drowned, (5, 2)),
            ],
            Self::SunkenCistern => &[
                (Scorpion, (1, 0)),
                (Drowned, (2, 0)),
                (Drowned, (3, 1)),
                (Wight, (4, 0)),
                (Wight, (5, -2)),
                (Drowned, (5, 2)),
            ],
            Self::GlassReef => &[
                (Scorpion, (-3, 1)),
                (Scorpion, (3, 1)),
                (Scorpion, (0, -3)),
                (Scorpion, (2, 3)),
                (Scorpion, (-2, -2)),
            ],
            Self::CorsairsCove => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, 2)),
                (Bandit, (0, -6)),
                (BanditArcher, (-4, 5)),
                (BanditArcher, (4, 5)),
            ],
            Self::HallOfTheSeaKings => &[
                (Wight, (1, 0)),
                (Wight, (2, 0)),
                (Drowned, (3, 1)),
                (Wight, (3, -1)),
                (Wight, (4, 1)),
                (Wight, (5, -2)),
                (Wight, (5, 2)),
            ],
            Self::GraveRobbersCamp => &[
                (Bandit, (-5, 0)),
                (Bandit, (5, 0)),
                (Bandit, (0, 2)),
                (BanditArcher, (-3, 5)),
                (BanditArcher, (3, 5)),
            ],
            // The closest camp to where a hero sets out is a small one.
            Self::BonefireCamp => &[(Orc, (-5, 0)), (Orc, (5, 0)), (OrcArcher, (0, 2))],
            Self::KeelhaulCamp | Self::GrimhookCamp => &[
                (Orc, (-5, 0)),
                (Orc, (5, 0)),
                (Orc, (0, 2)),
                (OrcArcher, (-3, 5)),
                (OrcShaman, (3, 5)),
            ],
            Self::SplitkeelCamp | Self::BlacksailCamp => &[
                (Orc, (-5, 0)),
                (OrcBerserker, (5, 0)),
                (Orc, (0, 2)),
                (OrcArcher, (-3, 5)),
                (OrcArcher, (3, 5)),
            ],
            Self::BrokenOars | Self::BloodwaterCamp | Self::Stumpfield | Self::Skullwatch => &[
                (Orc, (-5, 0)),
                (OrcBerserker, (5, 0)),
                (Orc, (0, 2)),
                (Orc, (0, -6)),
                (OrcArcher, (-3, 5)),
                (OrcShaman, (3, 5)),
            ],
            Self::Slipways => &[
                (Orc, (-3, 0)),
                (Orc, (3, 0)),
                (OrcBerserker, (0, 2)),
                (OrcArcher, (-2, -6)),
                (OrcArcher, (2, -6)),
                (OrcShaman, (0, 5)),
            ],
            Self::ThrallPits => &[
                (OrcBerserker, (-5, 0)),
                (OrcBerserker, (5, 0)),
                (Orc, (0, 2)),
                (OrcArcher, (-3, 5)),
                (OrcArcher, (3, 5)),
            ],
            Self::NineHammers => &[
                (OrcShaman, (-5, 0)),
                (OrcShaman, (5, 0)),
                (OrcBerserker, (0, 2)),
                (Orc, (-2, -6)),
                (Orc, (2, -6)),
                (OrcArcher, (3, 5)),
            ],
            Self::OarbreakHold => &[
                (Warlord, (0, 5)),
                (OrcBerserker, (-4, 1)),
                (OrcBerserker, (4, 1)),
                (Orc, (-6, -7)),
                (Orc, (6, -7)),
                (OrcArcher, (-8, 2)),
                (OrcArcher, (8, 2)),
                (OrcShaman, (-3, 6)),
            ],
            Self::DirewolfRun => &[
                (Wolf, (-3, 1)),
                (Wolf, (3, 1)),
                (Wolf, (0, -3)),
                (Wolf, (2, 3)),
                (Wolf, (-2, -2)),
                (OrcBerserker, (0, 2)),
            ],
            Self::FortFarewell => &[
                (Wight, (-4, -2)),
                (Wight, (4, -2)),
                (Wight, (-3, 4)),
                (Wight, (3, 4)),
                (Wight, (0, 1)),
            ],
            Self::TheUnburied | Self::ChiefsCairn => &[
                (Wight, (-5, -1)),
                (Wight, (5, -1)),
                (Wight, (-3, -5)),
                (Wight, (3, -5)),
                (Wight, (0, 2)),
            ],
            Self::Grubdeep => &[
                (Spider, (1, 0)),
                (Spider, (2, 1)),
                (Spider, (2, -1)),
                (Bear, (3, 0)),
                (Spider, (4, 0)),
                (Bear, (5, 2)),
            ],
            Self::OldThroat => &[
                (Wolf, (1, 0)),
                (Wight, (2, 0)),
                (Wight, (3, 1)),
                (OrcShaman, (4, 0)),
                (Wight, (5, -2)),
                (OrcShaman, (5, 2)),
            ],
            _ => &[],
        }
    }

    pub fn treasure(self) -> Option<Treasure> {
        use PlaceKind::Glade;
        use Tier::*;
        let weapon = match self {
            Self::AshhandCamp
            | Self::SpiderHollow
            | Self::HighwaymensCamp
            | Self::SunkenGraves
            | Self::HollowrootCave
            | Self::BlackrootBurrow
            | Self::GnarledHollow
            | Self::BonefireCamp => Some(Common),
            Self::TrollPass
            | Self::DrownedChapel
            | Self::RavenKeep
            | Self::HollowTower
            | Self::OldSilverMine
            | Self::FrostveinCavern
            | Self::AmberBarrow
            | Self::FallenSanctum
            | Self::SunkenAbbey
            | Self::SmugglersHole
            | Self::SingingCaves
            | Self::TombsOfTheNine
            | Self::DeepSeam
            | Self::KhansMound
            | Self::EchoCaverns
            | Self::DrownedLight
            | Self::ListeningCave
            | Self::GlassReef
            | Self::CorsairsCove
            | Self::GraveRobbersCamp
            | Self::KeelhaulCamp
            | Self::SplitkeelCamp
            | Self::BlacksailCamp
            | Self::GrimhookCamp
            | Self::BrokenOars
            | Self::BloodwaterCamp
            | Self::Stumpfield
            | Self::Grubdeep
            | Self::TheUnburied => Some(Fine),
            Self::WyrmsPeak
            | Self::CinderMaw
            | Self::TempleOfTheBuriedSun
            | Self::OldObservatory
            | Self::GravesOfTheFirst
            | Self::BlueDepths
            | Self::WhiteMaw
            | Self::SeaKingsBarrow
            | Self::Undertow
            | Self::SunkenCistern
            | Self::HallOfTheSeaKings
            | Self::Slipways
            | Self::NineHammers
            | Self::OarbreakHold
            | Self::FortFarewell
            | Self::OldThroat
            | Self::ChiefsCairn => Some(Legendary),
            _ => None,
        };
        let ore = match weapon {
            Some(Legendary) => 4,
            Some(Fine) => 3,
            _ => 2,
        };
        let chest = |gold, health_potions, mana_potions, heirloom| {
            Some(Treasure {
                gold,
                health_potions,
                mana_potions,
                heirloom,
                ore,
                weapon,
            })
        };
        match self {
            Self::AshhandCamp => chest(120, 2, 1, false),
            Self::KingsBarrow => chest(80, 1, 1, true),
            Self::TrollPass => chest(150, 2, 2, false),
            Self::WyrmsPeak => chest(1000, 3, 3, false),
            Self::SpiderHollow => chest(90, 2, 1, false),
            Self::HagHollow => chest(140, 1, 3, false),
            Self::DrownedChapel => chest(110, 2, 2, false),
            Self::CinderMaw => chest(300, 3, 3, false),
            Self::RavenKeep => chest(160, 2, 1, false),
            Self::GnarledHollow => chest(95, 2, 1, false),
            Self::SunkenGraves => chest(120, 2, 2, false),
            Self::HighwaymensCamp => chest(130, 2, 0, false),
            Self::FrostfangDen => chest(150, 2, 1, false),
            Self::EmberPit => chest(170, 2, 2, false),
            Self::HollowTower => chest(220, 3, 2, false),
            Self::HollowrootCave => chest(80, 1, 1, false),
            Self::TidewaterGrotto => chest(130, 2, 1, false),
            Self::OldSilverMine => chest(140, 1, 2, false),
            Self::WeepingCave => chest(150, 2, 2, false),
            Self::FrostveinCavern => chest(180, 2, 2, false),
            Self::BlackrootBurrow => chest(100, 1, 2, false),
            Self::WhisperrootCave => chest(178, 3, 2, false),
            Self::FallenSanctum => chest(160, 2, 2, false),
            Self::BearclawDen => chest(124, 2, 2, false),
            Self::AmberBarrow => chest(142, 2, 2, false),
            Self::PoachersCamp => chest(160, 2, 1, false),
            Self::SmugglersHole => chest(178, 3, 1, false),
            Self::SunkenAbbey => chest(160, 2, 2, false),
            Self::LeechHollow => chest(142, 2, 2, false),
            Self::WreckersCamp => chest(160, 2, 1, false),
            Self::BogGraves => chest(142, 2, 2, false),
            Self::SingingCaves => chest(178, 3, 2, false),
            Self::TempleOfTheBuriedSun => chest(220, 2, 2, false),
            Self::ScorpionNest => chest(160, 2, 2, false),
            Self::DuneRaidersCamp => chest(178, 3, 1, false),
            Self::TombsOfTheNine => chest(160, 2, 2, false),
            Self::DeepSeam => chest(178, 3, 2, false),
            Self::BrokenFort => chest(160, 2, 1, false),
            Self::GrizzlyHollow => chest(142, 2, 2, false),
            Self::DesertersCamp => chest(160, 2, 1, false),
            Self::KhansMound => chest(160, 2, 2, false),
            Self::EchoCaverns => chest(178, 3, 2, false),
            Self::OldObservatory => chest(220, 2, 2, false),
            Self::HowlingDen => chest(160, 2, 2, false),
            Self::TollTakersCamp => chest(160, 2, 1, false),
            Self::MonksOssuary => chest(142, 2, 2, false),
            Self::BlueDepths => chest(260, 3, 2, false),
            Self::GravesOfTheFirst => chest(240, 2, 2, false),
            Self::WhiteMaw => chest(220, 2, 2, false),
            Self::DrownedLight => chest(240, 3, 2, false),
            Self::SeaKingsBarrow => chest(320, 3, 3, false),
            Self::ListeningCave => chest(150, 2, 2, false),
            Self::Undertow => chest(280, 3, 3, false),
            Self::SunkenCistern => chest(300, 3, 3, false),
            Self::GlassReef => chest(190, 2, 2, false),
            Self::CorsairsCove => chest(240, 3, 1, false),
            Self::HallOfTheSeaKings => chest(360, 3, 3, false),
            Self::GraveRobbersCamp => chest(230, 2, 1, false),
            Self::BonefireCamp => chest(90, 2, 0, false),
            Self::KeelhaulCamp => chest(180, 2, 1, false),
            Self::SplitkeelCamp => chest(180, 2, 1, false),
            Self::BlacksailCamp => chest(190, 3, 1, false),
            Self::GrimhookCamp => chest(190, 2, 2, false),
            Self::BrokenOars => chest(240, 3, 1, false),
            Self::BloodwaterCamp => chest(240, 3, 1, false),
            Self::Slipways => chest(300, 3, 2, false),
            Self::Stumpfield => chest(250, 3, 1, false),
            Self::Grubdeep => chest(270, 3, 2, false),
            Self::TheUnburied => chest(260, 2, 2, false),
            Self::ThrallPits => chest(280, 3, 2, false),
            Self::NineHammers => chest(320, 3, 3, false),
            Self::OarbreakHold => chest(1000, 4, 4, false),
            Self::Skullwatch => chest(260, 3, 1, false),
            Self::DirewolfRun => chest(220, 2, 1, false),
            Self::FortFarewell => chest(300, 3, 2, false),
            Self::OldThroat => chest(360, 3, 3, false),
            Self::ChiefsCairn => chest(340, 3, 3, false),
            // Something for those who look around.
            _ if self.info().kind == Glade => chest(40, 1, 0, false),
            _ => None,
        }
    }
}
