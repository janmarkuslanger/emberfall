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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    /// Walled, lit and full of trade.
    City,
    Village,
    /// A house or two far from everyone else.
    Hamlet,
    Den,
    Camp,
    Barrow,
    Ruin,
    Lair,
    /// Strengthens whoever prays there, once.
    Shrine,
    StandingStone,
}

impl PlaceKind {
    /// Whether people live there. Foes keep away.
    pub fn is_settled(self) -> bool {
        matches!(self, Self::City | Self::Village | Self::Hamlet)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub name: &'static str,
    pub kind: PlaceKind,
    /// Centre tile; `y` grows northwards.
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

/// Chests stand this many tiles north of a place's centre.
pub const CHEST_OFFSET: (i32, i32) = (0, 4);

impl PlaceId {
    pub const ALL: [Self; 28] = [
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
    ];

    /// Visible roads between the places people travel to.
    pub const ROADS: [(Self, Self); 13] = [
        (Self::Hearthvale, Self::Aldermark),
        (Self::Hearthvale, Self::Pinehollow),
        (Self::Hearthvale, Self::WolfDen),
        (Self::Hearthvale, Self::FenHut),
        (Self::Aldermark, Self::Millbrook),
        (Self::Aldermark, Self::Saltmere),
        (Self::Aldermark, Self::RavenKeep),
        (Self::Aldermark, Self::CrowsRest),
        (Self::CrowsRest, Self::Frosthold),
        (Self::Millbrook, Self::AshenWatch),
        (Self::Millbrook, Self::AshhandCamp),
        (Self::Pinehollow, Self::HuntersLodge),
        (Self::Frosthold, Self::TrollPass),
    ];

    /// Ways to hidden places. They cross water and rock but leave no road to follow.
    pub const TRAILS: [(Self, Self); 15] = [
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
            Self::Hearthvale => place("Hearthvale", Village, (340, 265), 12),
            Self::Pinehollow => place("Pinehollow", Village, (215, 400), 12),
            Self::Frosthold => place("Frosthold", City, (450, 600), 22),
            Self::WolfDen => place("Wolf Den", Den, (400, 215), 6),
            Self::AshhandCamp => place("Ashhand Camp", Camp, (580, 305), 9),
            Self::KingsBarrow => place("Barrow of Kings", Barrow, (170, 560), 9),
            Self::TrollPass => place("Troll Pass", Den, (620, 615), 7),
            Self::WyrmsPeak => place("Wyrm's Peak", Lair, (380, 705), 11),
            Self::SouthStone => place("Emberfall Stone", StandingStone, (345, 110), 4),
            Self::EastStone => place("Sunward Stone", StandingStone, (700, 500), 4),
            Self::NorthStone => place("Starfall Stone", StandingStone, (85, 660), 4),
            Self::Aldermark => place("Aldermark", City, (435, 375), 22),
            Self::Saltmere => place("Saltmere", City, (665, 400), 22),
            Self::Millbrook => place("Millbrook", Hamlet, (480, 260), 7),
            Self::CrowsRest => place("Crow's Rest", Hamlet, (335, 495), 7),
            Self::FenHut => place("Fen Hut", Hamlet, (185, 190), 7),
            Self::HuntersLodge => place("Hunter's Lodge", Hamlet, (110, 335), 7),
            Self::AshenWatch => place("Ashen Watch", Hamlet, (560, 165), 7),
            Self::SpiderHollow => place("Spider Hollow", Den, (65, 410), 7),
            Self::HagHollow => place("Hag Hollow", Den, (80, 120), 7),
            Self::DrownedChapel => place("Drowned Chapel", Ruin, (230, 90), 9),
            Self::CinderMaw => place("Cinder Maw", Lair, (680, 90), 11),
            Self::RavenKeep => place("Raven Keep", Ruin, (540, 475), 9),
            Self::ShrineOfEndurance => place("Shrine of Endurance", Shrine, (440, 120), 5),
            Self::ShrineOfTheMind => place("Shrine of the Mind", Shrine, (240, 660), 5),
            Self::ShrineOfMight => place("Shrine of Might", Shrine, (700, 205), 5),
            Self::ShrineOfHaste => place("Shrine of Haste", Shrine, (50, 265), 5),
            Self::ShrineOfTheSoul => place("Shrine of the Soul", Shrine, (50, 45), 5),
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
