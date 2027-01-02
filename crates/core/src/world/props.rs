//! What the ground is made of and what stands on it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Water,
    Sand,
    Grass,
    Forest,
    /// Floor of the Gloomwood, where hardly any light falls.
    Gloom,
    /// Sodden but walkable ground of the Black Fen.
    Mire,
    /// Murky pools in the fen.
    Bog,
    /// Burnt ground of the Ashlands.
    Ash,
    Lava,
    Tundra,
    Snow,
    /// Fallen leaves of the Amberwood.
    Amber,
    /// Dry grass of the Windplains.
    Steppe,
    /// Sand of the Sunscar.
    Dune,
    /// Gravel of the Shattered Peaks.
    Scree,
    /// Red earth of the shore that the orcs sail from.
    Clay,
    /// What is left of a forest after a fleet has been built from it.
    Felled,
    Rock,
    Road,
    Bridge,
    /// Worn flagstones of barrows, lairs and avenues.
    Flagstone,
    /// Paved streets of cities.
    Cobble,
    /// Rows of grain around farms.
    Field,
    /// Bare stone under the earth.
    CaveFloor,
    /// Floorboards.
    Planks,
    /// The walls of a room.
    InnerWall,
    /// The nothing around a room.
    Void,
}

impl Ground {
    pub(super) fn is_solid(self) -> bool {
        matches!(
            self,
            Self::Water | Self::Bog | Self::Lava | Self::Rock | Self::InnerWall | Self::Void
        )
    }

    pub(super) fn is_opaque(self) -> bool {
        matches!(self, Self::Rock | Self::InnerWall | Self::Void)
    }
}

/// Props that cover several tiles extend to the east and north of their own tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropKind {
    Pine,
    SnowyPine,
    Birch,
    Oak,
    AppleTree,
    AmberTree,
    Palm,
    Cactus,
    Boulder,
    DeadTree,
    CharredTree,
    GlowShroom,
    /// A glowing crack in the burnt ground.
    Vent,
    FrostBloom,
    Tent,
    Campfire,
    Tomb,
    StandingStone,
    Column,
    /// The way into a cave.
    CaveMouth,
    Stalagmite,
    /// What the orcs leave of a tree.
    Stump,
    /// A hut of hides and ribs.
    OrcHut,
    /// A red cloth on a pole, with a broken oar painted on it.
    WarBanner,
    /// Sharpened trunks, rammed into the ground.
    Palisade,
    /// A ship that is being built, and never looks as if it were to come back.
    Hull,
    /// Says which way leads where.
    Signpost,
    // Buildings. Each has a door and a room behind it.
    /// A log house.
    House,
    /// Like a house, but of stone and slate.
    TownHouse,
    /// A small log house.
    Cottage,
    /// A log house for a large family.
    Longhouse,
    /// A town house that had to grow upwards.
    NarrowHouse,
    /// Three small homes under one roof.
    RowHouse,
    /// The town house of somebody who wants it to be noticed.
    Manor,
    /// A town house with a turret.
    CornerHouse,
    Barn,
    Shop,
    Smithy,
    Tavern,
    Barracks,
    Temple,
    Tower,
    Warehouse,
    GreatHall,
    GuildHall,
    /// Where horses are sold.
    Stables,
    // Streets and yards.
    Stall,
    Fountain,
    Statue,
    Well,
    Lamp,
    Wall,
    Gate,
    Fence,
    Haystack,
    Barrel,
    Crate,
    Hedge,
    Bench,
    /// A tub with flowers in it.
    Planter,
    FlowerBed,
    Woodpile,
    Cart,
    Brazier,
    /// Fishing nets, hung up to dry.
    Nets,
    /// A line with clothes on it, high enough to walk under.
    Washing,
    /// A boat that is tied up and goes nowhere.
    MooredBoat,
    /// A hidden niche that somebody has put something in.
    Nook,
    // Furniture.
    Hearth,
    Shelf,
    Bed,
    Table,
    Stool,
    Counter,
    Anvil,
    Forge,
    WeaponRack,
    Candles,
    Rug,
    Throne,
    Doormat,
    /// The front of a cell.
    Bars,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prop {
    pub kind: PropKind,
    pub tile: (i32, i32),
}

impl PropKind {
    pub const ALL: [Self; 82] = [
        Self::Pine,
        Self::SnowyPine,
        Self::Birch,
        Self::Oak,
        Self::AppleTree,
        Self::AmberTree,
        Self::Palm,
        Self::Cactus,
        Self::Boulder,
        Self::DeadTree,
        Self::CharredTree,
        Self::GlowShroom,
        Self::Vent,
        Self::FrostBloom,
        Self::Tent,
        Self::Campfire,
        Self::Tomb,
        Self::StandingStone,
        Self::Column,
        Self::CaveMouth,
        Self::Stalagmite,
        Self::Stump,
        Self::OrcHut,
        Self::WarBanner,
        Self::Palisade,
        Self::Hull,
        Self::Signpost,
        Self::House,
        Self::TownHouse,
        Self::Cottage,
        Self::Longhouse,
        Self::NarrowHouse,
        Self::RowHouse,
        Self::Manor,
        Self::CornerHouse,
        Self::Barn,
        Self::Shop,
        Self::Smithy,
        Self::Tavern,
        Self::Barracks,
        Self::Temple,
        Self::Tower,
        Self::Warehouse,
        Self::GreatHall,
        Self::GuildHall,
        Self::Stables,
        Self::Stall,
        Self::Fountain,
        Self::Statue,
        Self::Well,
        Self::Lamp,
        Self::Wall,
        Self::Gate,
        Self::Fence,
        Self::Haystack,
        Self::Barrel,
        Self::Crate,
        Self::Hedge,
        Self::Bench,
        Self::Planter,
        Self::FlowerBed,
        Self::Woodpile,
        Self::Cart,
        Self::Brazier,
        Self::Nets,
        Self::Washing,
        Self::MooredBoat,
        Self::Nook,
        Self::Hearth,
        Self::Shelf,
        Self::Bed,
        Self::Table,
        Self::Stool,
        Self::Counter,
        Self::Anvil,
        Self::Forge,
        Self::WeaponRack,
        Self::Candles,
        Self::Rug,
        Self::Throne,
        Self::Doormat,
        Self::Bars,
    ];

    /// Width and height in tiles.
    pub fn footprint(self) -> (i32, i32) {
        match self {
            Self::House | Self::TownHouse => (4, 3),
            Self::Shop | Self::Smithy => (5, 3),
            Self::Tower | Self::Cottage | Self::NarrowHouse => (3, 3),
            Self::Longhouse | Self::RowHouse => (6, 3),
            Self::Manor => (6, 4),
            Self::CornerHouse => (5, 4),
            Self::Barn | Self::Tavern | Self::Warehouse => (6, 4),
            Self::Barracks | Self::GuildHall | Self::Stables => (7, 4),
            Self::Temple => (6, 5),
            Self::GreatHall => (9, 5),
            Self::Gate | Self::Washing | Self::MooredBoat => (3, 1),
            Self::CaveMouth | Self::OrcHut => (3, 2),
            Self::Hull => (5, 2),
            Self::Stall | Self::Hearth | Self::Table | Self::Forge => (2, 1),
            Self::Bed => (1, 2),
            Self::Rug | Self::Fountain => (2, 2),
            _ => (1, 1),
        }
    }

    pub fn is_building(self) -> bool {
        self.is_home()
            || matches!(
                self,
                Self::Barn
                    | Self::Shop
                    | Self::Smithy
                    | Self::Tavern
                    | Self::Barracks
                    | Self::Temple
                    | Self::Tower
                    | Self::Warehouse
                    | Self::GreatHall
                    | Self::GuildHall
                    | Self::Stables
            )
    }

    /// Whether people live there, and not just work.
    pub fn is_home(self) -> bool {
        matches!(self.family(), Self::House | Self::TownHouse)
    }

    /// What a building counts as. Houses come in many shapes and are either of logs or of stone.
    pub fn family(self) -> Self {
        match self {
            Self::Cottage | Self::Longhouse => Self::House,
            Self::NarrowHouse | Self::RowHouse | Self::Manor | Self::CornerHouse => Self::TownHouse,
            other => other,
        }
    }

    /// Lies on the floor and is walked over.
    pub fn is_flat(self) -> bool {
        matches!(self, Self::Rug | Self::Doormat | Self::FlowerBed)
    }

    /// What people call a building.
    pub fn label(self) -> &'static str {
        match self {
            Self::Barn => "Barn",
            Self::Shop => "Shop",
            Self::Smithy => "Smithy",
            Self::Tavern => "Tavern",
            Self::Barracks => "Barracks",
            Self::Temple => "Temple",
            Self::Tower => "Lantern Tower",
            Self::Warehouse => "Warehouse",
            Self::GreatHall => "Great Hall",
            Self::GuildHall => "Guild Hall",
            Self::Stables => "Stables",
            _ => "House",
        }
    }

    pub(super) fn is_solid(self) -> bool {
        !self.is_flat()
            && !matches!(
                self,
                Self::FrostBloom | Self::GlowShroom | Self::Vent | Self::Washing
            )
    }

    /// Stops arrows and spells. Low things do not.
    pub(super) fn is_opaque(self) -> bool {
        self.is_solid()
            && !matches!(
                self,
                Self::Campfire
                    | Self::Stump
                    | Self::WarBanner
                    | Self::Signpost
                    | Self::Lamp
                    | Self::Well
                    | Self::Fountain
                    | Self::Cactus
                    | Self::Fence
                    | Self::Barrel
                    | Self::Crate
                    | Self::Hedge
                    | Self::Bench
                    | Self::Planter
                    | Self::Woodpile
                    | Self::Cart
                    | Self::Brazier
                    | Self::Nets
                    | Self::MooredBoat
                    | Self::Nook
                    | Self::Bed
                    | Self::Table
                    | Self::Stool
                    | Self::Counter
                    | Self::Anvil
                    | Self::Candles
                    | Self::Bars
            )
    }
}
