use serde::{Deserialize, Serialize};

use crate::foe::FoeKind;
use crate::hero::Attribute;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PlaceId {
    Hearthvale,
    Pinehollow,
    Frosthold,
    WolfDen,
    AshhandCamp,
    KingsBarrow,
    TrollPass,
    WyrmsPeak,
    SouthStone,
    EastStone,
    NorthStone,
    Aldermark,
    Saltmere,
    Millbrook,
    CrowsRest,
    FenHut,
    HuntersLodge,
    AshenWatch,
    SpiderHollow,
    HagHollow,
    DrownedChapel,
    CinderMaw,
    RavenKeep,
    ShrineOfEndurance,
    ShrineOfTheMind,
    ShrineOfMight,
    ShrineOfHaste,
    ShrineOfTheSoul,
    GoldenfieldFarm,
    OakhillFarm,
    SaltmeadowFarm,
    MossbackFarm,
    SouthmeadFarm,
    HighcroftFarm,
    GnarledHollow,
    SunkenGraves,
    HighwaymensCamp,
    FrostfangDen,
    EmberPit,
    HollowTower,
    WoodcuttersCabin,
    FerrymansHut,
    TrappersCabin,
    HermitsCabin,
    HollowrootCave,
    TidewaterGrotto,
    OldSilverMine,
    WeepingCave,
    FrostveinCavern,
    BlackrootBurrow,
    HangmansOak,
    MoonlitRing,
    OldBattlefield,
    WreckOfTheGull,
    BurntFarm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    /// Walled, lit and full of trade.
    City,
    Village,
    /// A house or two far from everyone else.
    Hamlet,
    /// Fields, a house and a barn beside a road.
    Farm,
    Den,
    Camp,
    Barrow,
    Ruin,
    Lair,
    /// Strengthens whoever prays there, once.
    Shrine,
    StandingStone,
    /// A lonely hut in the wilds.
    Cabin,
    /// A hole in the rock with a map of its own.
    Cave,
    /// A clearing that people tell stories about.
    Glade,
}

impl PlaceKind {
    /// Whether people live there. Foes keep away.
    pub fn is_settled(self) -> bool {
        matches!(self, Self::City | Self::Village | Self::Hamlet | Self::Farm)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub name: &'static str,
    pub kind: PlaceKind,
    /// Centre tile outdoors; `y` grows northwards.
    pub tile: (i32, i32),
    /// Radius of the clearing in tiles.
    pub radius: i32,
}

/// Contents of a chest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Treasure {
    pub gold: u32,
    pub health_potions: u32,
    pub mana_potions: u32,
    /// Whether it also holds the finder's class heirloom.
    pub heirloom: bool,
}

/// Outdoors, chests stand this many tiles north of a place's centre.
pub const CHEST_OFFSET: (i32, i32) = (0, 4);

impl PlaceId {
    pub const ALL: [Self; 55] = [
        Self::Hearthvale,
        Self::Pinehollow,
        Self::Frosthold,
        Self::WolfDen,
        Self::AshhandCamp,
        Self::KingsBarrow,
        Self::TrollPass,
        Self::WyrmsPeak,
        Self::SouthStone,
        Self::EastStone,
        Self::NorthStone,
        Self::Aldermark,
        Self::Saltmere,
        Self::Millbrook,
        Self::CrowsRest,
        Self::FenHut,
        Self::HuntersLodge,
        Self::AshenWatch,
        Self::SpiderHollow,
        Self::HagHollow,
        Self::DrownedChapel,
        Self::CinderMaw,
        Self::RavenKeep,
        Self::ShrineOfEndurance,
        Self::ShrineOfTheMind,
        Self::ShrineOfMight,
        Self::ShrineOfHaste,
        Self::ShrineOfTheSoul,
        Self::GoldenfieldFarm,
        Self::OakhillFarm,
        Self::SaltmeadowFarm,
        Self::MossbackFarm,
        Self::SouthmeadFarm,
        Self::HighcroftFarm,
        Self::GnarledHollow,
        Self::SunkenGraves,
        Self::HighwaymensCamp,
        Self::FrostfangDen,
        Self::EmberPit,
        Self::HollowTower,
        Self::WoodcuttersCabin,
        Self::FerrymansHut,
        Self::TrappersCabin,
        Self::HermitsCabin,
        Self::HollowrootCave,
        Self::TidewaterGrotto,
        Self::OldSilverMine,
        Self::WeepingCave,
        Self::FrostveinCavern,
        Self::BlackrootBurrow,
        Self::HangmansOak,
        Self::MoonlitRing,
        Self::OldBattlefield,
        Self::WreckOfTheGull,
        Self::BurntFarm,
    ];

    /// Visible roads between the places people travel to.
    pub const ROADS: [(Self, Self); 19] = [
        (Self::Hearthvale, Self::GoldenfieldFarm),
        (Self::GoldenfieldFarm, Self::Aldermark),
        (Self::Hearthvale, Self::MossbackFarm),
        (Self::MossbackFarm, Self::Pinehollow),
        (Self::Hearthvale, Self::SouthmeadFarm),
        (Self::Hearthvale, Self::WolfDen),
        (Self::Hearthvale, Self::FenHut),
        (Self::Aldermark, Self::OakhillFarm),
        (Self::OakhillFarm, Self::Millbrook),
        (Self::Aldermark, Self::SaltmeadowFarm),
        (Self::SaltmeadowFarm, Self::Saltmere),
        (Self::Aldermark, Self::RavenKeep),
        (Self::Aldermark, Self::HighcroftFarm),
        (Self::HighcroftFarm, Self::CrowsRest),
        (Self::CrowsRest, Self::Frosthold),
        (Self::Millbrook, Self::AshenWatch),
        (Self::Millbrook, Self::AshhandCamp),
        (Self::Pinehollow, Self::HuntersLodge),
        (Self::Frosthold, Self::TrollPass),
    ];

    /// Ways to hidden places. They cross water and rock but leave no road to follow.
    pub const TRAILS: [(Self, Self); 36] = [
        (Self::Pinehollow, Self::KingsBarrow),
        (Self::KingsBarrow, Self::NorthStone),
        (Self::Frosthold, Self::WyrmsPeak),
        (Self::Hearthvale, Self::SouthStone),
        (Self::Saltmere, Self::EastStone),
        (Self::HuntersLodge, Self::SpiderHollow),
        (Self::FenHut, Self::HagHollow),
        (Self::SouthStone, Self::DrownedChapel),
        (Self::AshenWatch, Self::CinderMaw),
        (Self::RavenKeep, Self::EastStone),
        (Self::Millbrook, Self::ShrineOfEndurance),
        (Self::KingsBarrow, Self::ShrineOfTheMind),
        (Self::AshenWatch, Self::ShrineOfMight),
        (Self::HuntersLodge, Self::ShrineOfHaste),
        (Self::HagHollow, Self::ShrineOfTheSoul),
        (Self::Pinehollow, Self::GnarledHollow),
        (Self::FenHut, Self::SunkenGraves),
        (Self::OakhillFarm, Self::HighwaymensCamp),
        (Self::CrowsRest, Self::FrostfangDen),
        (Self::AshenWatch, Self::EmberPit),
        (Self::RavenKeep, Self::HollowTower),
        (Self::Aldermark, Self::WoodcuttersCabin),
        (Self::Saltmere, Self::FerrymansHut),
        (Self::Frosthold, Self::TrappersCabin),
        (Self::Pinehollow, Self::HermitsCabin),
        (Self::GoldenfieldFarm, Self::HollowrootCave),
        (Self::Saltmere, Self::TidewaterGrotto),
        (Self::Millbrook, Self::OldSilverMine),
        (Self::RavenKeep, Self::WeepingCave),
        (Self::Frosthold, Self::FrostveinCavern),
        (Self::HuntersLodge, Self::BlackrootBurrow),
        (Self::WoodcuttersCabin, Self::HangmansOak),
        (Self::Pinehollow, Self::MoonlitRing),
        (Self::Aldermark, Self::OldBattlefield),
        (Self::Saltmere, Self::WreckOfTheGull),
        (Self::Millbrook, Self::BurntFarm),
    ];

    pub fn info(self) -> Place {
        use PlaceKind::*;
        let place = |name, kind, tile, radius| Place {
            name,
            kind,
            tile,
            radius,
        };
        match self {
            Self::Hearthvale => place("Hearthvale", Village, (680, 530), 12),
            Self::Pinehollow => place("Pinehollow", Village, (430, 800), 12),
            Self::Frosthold => place("Frosthold", City, (900, 1200), 18),
            Self::WolfDen => place("Wolf Den", Den, (800, 430), 6),
            Self::AshhandCamp => place("Ashhand Camp", Camp, (1160, 610), 9),
            Self::KingsBarrow => place("Barrow of Kings", Barrow, (340, 1120), 9),
            Self::TrollPass => place("Troll Pass", Den, (1240, 1230), 7),
            Self::WyrmsPeak => place("Wyrm's Peak", Lair, (760, 1410), 11),
            Self::SouthStone => place("Emberfall Stone", StandingStone, (690, 220), 4),
            Self::EastStone => place("Sunward Stone", StandingStone, (1400, 1000), 4),
            Self::NorthStone => place("Starfall Stone", StandingStone, (170, 1320), 4),
            Self::Aldermark => place("Aldermark", City, (870, 750), 18),
            Self::Saltmere => place("Saltmere", City, (1330, 800), 18),
            Self::Millbrook => place("Millbrook", Hamlet, (960, 520), 7),
            Self::CrowsRest => place("Crow's Rest", Hamlet, (670, 990), 7),
            Self::FenHut => place("Fen Hut", Hamlet, (370, 380), 7),
            Self::HuntersLodge => place("Hunter's Lodge", Hamlet, (220, 670), 7),
            Self::AshenWatch => place("Ashen Watch", Hamlet, (1120, 330), 7),
            Self::SpiderHollow => place("Spider Hollow", Den, (130, 820), 7),
            Self::HagHollow => place("Hag Hollow", Den, (160, 240), 7),
            Self::DrownedChapel => place("Drowned Chapel", Ruin, (460, 180), 9),
            Self::CinderMaw => place("Cinder Maw", Lair, (1360, 180), 11),
            Self::RavenKeep => place("Raven Keep", Ruin, (1080, 950), 9),
            Self::ShrineOfEndurance => place("Shrine of Endurance", Shrine, (880, 240), 5),
            Self::ShrineOfTheMind => place("Shrine of the Mind", Shrine, (480, 1320), 5),
            Self::ShrineOfMight => place("Shrine of Might", Shrine, (1400, 410), 5),
            Self::ShrineOfHaste => place("Shrine of Haste", Shrine, (100, 530), 5),
            Self::ShrineOfTheSoul => place("Shrine of the Soul", Shrine, (100, 90), 5),
            Self::GoldenfieldFarm => place("Goldenfield Farm", Farm, (765, 635), 15),
            Self::OakhillFarm => place("Oakhill Farm", Farm, (960, 650), 15),
            Self::SaltmeadowFarm => place("Saltmeadow Farm", Farm, (1110, 780), 15),
            Self::MossbackFarm => place("Mossback Farm", Farm, (575, 660), 15),
            Self::SouthmeadFarm => place("Southmead Farm", Farm, (690, 380), 15),
            Self::HighcroftFarm => place("Highcroft Farm", Farm, (775, 860), 15),
            Self::GnarledHollow => place("Gnarled Hollow", Den, (290, 920), 7),
            Self::SunkenGraves => place("Sunken Graves", Barrow, (290, 230), 9),
            Self::HighwaymensCamp => place("Highwaymen's Camp", Camp, (1060, 690), 9),
            Self::FrostfangDen => place("Frostfang Den", Den, (600, 1180), 7),
            Self::EmberPit => place("Ember Pit", Den, (1240, 260), 7),
            Self::HollowTower => place("Hollow Tower", Ruin, (1280, 1100), 9),
            Self::WoodcuttersCabin => place("Woodcutter's Cabin", Cabin, (800, 760), 6),
            Self::FerrymansHut => place("Ferryman's Hut", Cabin, (1250, 860), 6),
            Self::TrappersCabin => place("Trapper's Cabin", Cabin, (830, 1130), 6),
            Self::HermitsCabin => place("Hermit's Cabin", Cabin, (300, 780), 6),
            Self::HollowrootCave => place("Hollowroot Cave", Cave, (860, 560), 6),
            Self::TidewaterGrotto => place("Tidewater Grotto", Cave, (1400, 890), 6),
            Self::OldSilverMine => place("Old Silver Mine", Cave, (1060, 450), 6),
            Self::WeepingCave => place("Weeping Cave", Cave, (960, 1020), 6),
            Self::FrostveinCavern => place("Frostvein Cavern", Cave, (1040, 1300), 6),
            Self::BlackrootBurrow => place("Blackroot Burrow", Cave, (330, 600), 6),
            Self::HangmansOak => place("Hangman's Oak", Glade, (690, 760), 6),
            Self::MoonlitRing => place("Moonlit Ring", Glade, (520, 890), 6),
            Self::OldBattlefield => place("Old Battlefield", Glade, (970, 870), 6),
            Self::WreckOfTheGull => place("Wreck of the Gull", Glade, (1440, 730), 6),
            Self::BurntFarm => place("Burnt Farm", Glade, (1070, 560), 6),
        }
    }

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
            _ => &[],
        }
    }

    pub fn treasure(self) -> Option<Treasure> {
        let chest = |gold, health_potions, mana_potions, heirloom| {
            Some(Treasure {
                gold,
                health_potions,
                mana_potions,
                heirloom,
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
            _ => None,
        }
    }

    pub fn chest_tile(self) -> (i32, i32) {
        let (x, y) = self.info().tile;
        (x + CHEST_OFFSET.0, y + CHEST_OFFSET.1)
    }

    /// The attribute a shrine raises.
    pub fn blessing(self) -> Option<Attribute> {
        match self {
            Self::ShrineOfEndurance => Some(Attribute::Health),
            Self::ShrineOfTheMind => Some(Attribute::Mana),
            Self::ShrineOfMight => Some(Attribute::Strength),
            Self::ShrineOfHaste => Some(Attribute::Speed),
            Self::ShrineOfTheSoul => Some(Attribute::Spirit),
            _ => None,
        }
    }

    /// Where the altar of a shrine stands. It can be walked around and over.
    pub fn altar_tile(self) -> (i32, i32) {
        let (x, y) = self.info().tile;
        (x, y + 2)
    }

    /// The only place a unique foe can be found.
    pub fn lair_of(foe: FoeKind) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|place| place.garrison().iter().any(|(kind, _)| *kind == foe))
    }
}
