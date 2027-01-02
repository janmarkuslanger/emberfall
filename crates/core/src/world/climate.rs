//! Which landscape lies where, before places and roads are laid out.

use super::sea::{is_near_island, is_past_the_strait, shaped};
use super::{Ground, HEIGHT, SEA};
use crate::noise::{fbm, hash_unit};

/// Tiles over which the land sinks into the sea.
const SHORE: f32 = 30.0;
/// How far the coast is from the middle of the map, and how far capes and bays stray from that.
const COAST: f32 = 1450.0;
const CAPES: f32 = 430.0;
/// The old lands in the middle: their south-western corner and their edge length in tiles.
pub const HEARTH: (i32, i32) = (480 + SEA, 560 + SEA);
const HEARTH_SIZE: f32 = 1536.0;
/// The middle of the old country. The map has grown to the east since, and the country has not.
const MIDDLE: (i32, i32) = (HEIGHT / 2, HEIGHT / 2);
/// The land of the orcs: its middle, how far its western and eastern coast are from there, and its
/// northern and southern one.
const ORCLAND: (i32, i32) = (4460, HEIGHT / 2);
const ORC_COAST: (f32, f32) = (680.0, 1420.0);
const ORC_CAPES: f32 = 260.0;
/// How far from the coast of the orcs the map admits that there could be something, in tiles.
const RUMOUR: f32 = 60.0;

/// A part of the country with its own landscape and dangers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Meadows,
    Greenwood,
    Gloomwood,
    BlackFen,
    Ashlands,
    Tundra,
    FrozenNorth,
    PaleWaste,
    Amberwood,
    DrownedCoast,
    Sunscar,
    Windplains,
    ShatteredPeaks,
    // Overseas, where the orcs come from.
    RedShore,
    Stumplands,
    Forgelands,
    HowlingRidge,
}

impl Region {
    pub const ALL: [Self; 17] = [
        Self::Meadows,
        Self::Greenwood,
        Self::Gloomwood,
        Self::BlackFen,
        Self::Ashlands,
        Self::Tundra,
        Self::FrozenNorth,
        Self::PaleWaste,
        Self::Amberwood,
        Self::DrownedCoast,
        Self::Sunscar,
        Self::Windplains,
        Self::ShatteredPeaks,
        Self::RedShore,
        Self::Stumplands,
        Self::Forgelands,
        Self::HowlingRidge,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Meadows => "The Heartlands",
            Self::Greenwood => "Greenwood",
            Self::Gloomwood => "Gloomwood",
            Self::BlackFen => "The Black Fen",
            Self::Ashlands => "The Ashlands",
            Self::Tundra => "The Barrow Moors",
            Self::FrozenNorth => "The Frozen North",
            Self::PaleWaste => "The Pale Waste",
            Self::Amberwood => "The Amberwood",
            Self::DrownedCoast => "The Drowned Coast",
            Self::Sunscar => "The Sunscar",
            Self::Windplains => "The Windplains",
            Self::ShatteredPeaks => "The Shattered Peaks",
            Self::RedShore => "The Red Shore",
            Self::Stumplands => "The Stumplands",
            Self::Forgelands => "The Forgelands",
            Self::HowlingRidge => "The Howling Ridge",
        }
    }

    pub fn is_dangerous(self) -> bool {
        !matches!(self, Self::Meadows | Self::Greenwood)
    }

    /// Whether it belongs to the orcs.
    pub fn is_overseas(self) -> bool {
        matches!(
            self,
            Self::RedShore | Self::Stumplands | Self::Forgelands | Self::HowlingRidge
        )
    }

    /// How much stronger foes are than in the lands where one sets out.
    pub fn peril(self) -> f32 {
        match self {
            Self::Meadows | Self::Greenwood => 1.0,
            Self::Gloomwood | Self::BlackFen => 1.15,
            Self::Tundra | Self::Ashlands => 1.3,
            Self::FrozenNorth | Self::Amberwood | Self::DrownedCoast => 1.4,
            Self::Windplains => 1.5,
            Self::Sunscar => 1.65,
            Self::ShatteredPeaks | Self::PaleWaste => 1.8,
            Self::RedShore => 1.9,
            Self::Stumplands => 2.0,
            Self::HowlingRidge => 2.1,
            Self::Forgelands => 2.2,
        }
    }

    fn ground(self) -> Ground {
        match self {
            Self::Meadows => Ground::Grass,
            Self::Greenwood => Ground::Forest,
            Self::Gloomwood => Ground::Gloom,
            Self::BlackFen | Self::DrownedCoast => Ground::Mire,
            Self::Ashlands | Self::Forgelands => Ground::Ash,
            Self::Tundra => Ground::Tundra,
            Self::FrozenNorth | Self::PaleWaste => Ground::Snow,
            Self::Amberwood => Ground::Amber,
            Self::Sunscar => Ground::Dune,
            Self::Windplains => Ground::Steppe,
            Self::ShatteredPeaks | Self::HowlingRidge => Ground::Scree,
            Self::RedShore => Ground::Clay,
            Self::Stumplands => Ground::Felled,
        }
    }
}

/// Ground by region alone, without water and mountains.
pub(super) fn region_ground(seed: u64, x: i32, y: i32) -> Ground {
    region(seed, x, y).ground()
}

/// A tile counted from the corner of the old lands.
fn from_hearth(x: i32, y: i32) -> (f32, f32) {
    ((x - HEARTH.0) as f32, (y - HEARTH.1) as f32)
}

/// In the old lands, snow covers the north with tundra below it. South of that lie the Gloomwood in
/// the west, the Black Fen in the south-west, the Ashlands in the south-east and meadows with woods
/// between. Around them are the far countries, one on each side.
pub(super) fn region(seed: u64, x: i32, y: i32) -> Region {
    if is_past_the_strait(x) {
        return orc_region(seed, x, y);
    }
    let (fx, fy) = from_hearth(x, y);
    let ragged = hash_unit(seed ^ 0xF1, x - SEA, y - SEA) - 0.5;
    let warp = |salt: u64| (fbm(seed ^ salt, fx / 68.0, fy / 68.0) - 0.5) * 0.2 + ragged * 0.004;
    let east = fx / HEARTH_SIZE + warp(0xEA57);
    let north = fy / HEARTH_SIZE + warp(0xC01D);
    // The far countries reach into the old lands in wide curves.
    let sweep = |salt: u64| (fbm(seed ^ salt, fx / 230.0, fy / 230.0) - 0.5) * 0.24;
    let (far_east, far_north) = (east + sweep(0x5EA), north + sweep(0x5EB));
    if far_north > 1.02 && far_east < 0.98 {
        Region::PaleWaste
    } else if far_east > 1.02 && far_north > 0.6 {
        Region::ShatteredPeaks
    } else if far_east > 1.02 && far_north > 0.0 {
        Region::Windplains
    } else if far_north < 0.0 && far_east > 0.42 {
        Region::Sunscar
    } else if far_north < 0.0 {
        Region::DrownedCoast
    } else if far_east < 0.02 && far_north < 0.78 {
        Region::Amberwood
    } else if north > 0.7 {
        Region::FrozenNorth
    } else if north > 0.585 {
        Region::Tundra
    } else if east < 0.3 && north > 0.3 {
        Region::Gloomwood
    } else if east < 0.38 && north <= 0.3 {
        Region::BlackFen
    } else if east > 0.66 && north < 0.34 {
        Region::Ashlands
    } else if fbm(seed ^ 0x3A1, fx / 64.0, fy / 64.0) + ragged * 0.02 > 0.5 {
        // Wide enough that a wood is a place to get lost in, not a patch of trees.
        Region::Greenwood
    } else {
        Region::Meadows
    }
}

/// The orcs have a shore in the west, mountains in the north, and the forges of their warlord in the
/// middle. In the south there was a forest once.
fn orc_region(seed: u64, x: i32, y: i32) -> Region {
    let (fx, fy) = from_hearth(x, y);
    let ragged = (hash_unit(seed ^ 0xF1, x - SEA, y - SEA) - 0.5) * 0.008;
    let warp = |salt: u64| (fbm(seed ^ salt, fx / 120.0, fy / 120.0) - 0.5) * 0.3 + ragged;
    let east = (x - ORCLAND.0) as f32 / ORC_COAST.0 + warp(0x0AC);
    let north = (y - ORCLAND.1) as f32 / ORC_COAST.1 + warp(0x0AD);
    if north > 0.4 {
        Region::HowlingRidge
    } else if east < -0.38 {
        Region::RedShore
    } else if north < -0.28 {
        Region::Stumplands
    } else {
        Region::Forgelands
    }
}

/// How deep a tile lies in the Sound, the bay that the ships of Saltmere sail. 0 is the shore.
fn sound(x: i32, y: i32) -> f32 {
    let (dx, dy) = (
        (x - SEA - 2045) as f32 / 130.0,
        (y - SEA - 1390) as f32 / 190.0,
    );
    (1.0 - dx.hypot(dy)).max(0.0)
}

/// Distance from the middle of the old country, measured so that equal distances form a square with round
/// corners.
fn from_middle(x: i32, y: i32) -> f32 {
    let (dx, dy) = ((x - MIDDLE.0) as f32, (y - MIDDLE.1) as f32);
    (dx.powi(4) + dy.powi(4)).powf(0.25)
}

/// How many tiles inland a tile would lie if the land of the orcs had neither capes nor bays. Its
/// coast runs straight from north to south and bends at both ends.
fn from_orc_coast(x: i32, y: i32) -> f32 {
    let dx = (x - ORCLAND.0) as f32;
    let dy = ((y - ORCLAND.1).abs() as f32 - (ORC_COAST.1 - ORC_COAST.0)).max(0.0);
    ORC_COAST.0 - (dx.powi(4) + dy.powi(4)).powf(0.25)
}

/// Whether a tile lies so far out that there is no land in any world. Everybody knows about that.
/// Nobody is sure about the waters around an island, or those that the orcs come from.
pub fn is_open_sea((x, y): (i32, i32)) -> bool {
    from_middle(x, y) > COAST + CAPES / 2.0
        && from_orc_coast(x, y) < -ORC_CAPES / 2.0 - RUMOUR
        && !is_near_island((x, y))
}

/// How many tiles inland a tile lies; below zero is the sea. The coast of the island wanders.
fn inland(seed: u64, x: i32, y: i32) -> f32 {
    let (from_coast, capes) = if is_past_the_strait(x) {
        (from_orc_coast(x, y), ORC_CAPES)
    } else {
        (COAST - from_middle(x, y), CAPES)
    };
    // Far from the coast, no cape and no bay makes a difference.
    if from_coast.abs() > capes / 2.0 + SHORE {
        return from_coast;
    }
    let cape = fbm(seed ^ 0xC0A57, x as f32 / 260.0, y as f32 / 260.0) - 0.5;
    from_coast + cape * capes
}

pub(super) fn wild_ground(seed: u64, x: i32, y: i32) -> Ground {
    if let Some(ground) = shaped(seed, (x, y), || region_ground(seed, x, y)) {
        return ground;
    }
    let (fx, fy) = from_hearth(x, y);
    let to_coast = inland(seed, x, y);
    if to_coast <= 0.0 {
        return Ground::Water;
    }
    // Steep enough that everything is below the waterline at the coast, whatever the noise says.
    let sinking = (1.0 - to_coast / SHORE).max(0.0) * 0.7 + sound(x, y) * 1.2;
    let height = fbm(seed ^ 0xE1E7, fx / 32.0, fy / 32.0) - sinking;
    let region = region_ground(seed, x, y);
    // Mountains gather in the north, and most of all in the Shattered Peaks.
    let peak = match region {
        Ground::Scree => 0.58,
        Ground::Dune | Ground::Steppe => 0.72,
        _ => 0.68 - 0.07 * (fy / HEARTH_SIZE).clamp(0.0, 1.0),
    };
    let waterline = match region {
        // Hardly a drop in the desert.
        Ground::Dune if to_coast > SHORE => 0.2,
        _ => 0.32,
    };
    if height < waterline {
        return Ground::Water;
    }
    if height > peak {
        return Ground::Rock;
    }
    let pools = fbm(seed ^ 0xB06, fx / 9.0, fy / 9.0);
    match region {
        Ground::Mire if pools > 0.6 => Ground::Bog,
        Ground::Ash if pools > 0.66 => Ground::Lava,
        Ground::Grass | Ground::Forest | Ground::Amber | Ground::Steppe if height < 0.35 => {
            Ground::Sand
        }
        _ => region,
    }
}
