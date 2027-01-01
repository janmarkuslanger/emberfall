//! Which landscape lies where, before places and roads are laid out.

use super::{Ground, SIZE};
use crate::noise::{fbm, hash_unit};

/// Tiles of ocean around the land.
const SHORE: f32 = 26.0;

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
}

impl Region {
    pub fn name(self) -> &'static str {
        match self {
            Self::Meadows => "The Heartlands",
            Self::Greenwood => "Greenwood",
            Self::Gloomwood => "Gloomwood",
            Self::BlackFen => "The Black Fen",
            Self::Ashlands => "The Ashlands",
            Self::Tundra => "The Barrow Moors",
            Self::FrozenNorth => "The Frozen North",
        }
    }

    pub fn is_dangerous(self) -> bool {
        !matches!(self, Self::Meadows | Self::Greenwood)
    }

    fn ground(self) -> Ground {
        match self {
            Self::Meadows => Ground::Grass,
            Self::Greenwood => Ground::Forest,
            Self::Gloomwood => Ground::Gloom,
            Self::BlackFen => Ground::Mire,
            Self::Ashlands => Ground::Ash,
            Self::Tundra => Ground::Tundra,
            Self::FrozenNorth => Ground::Snow,
        }
    }
}

/// Ground by region alone, without water and mountains.
pub(super) fn region_ground(seed: u64, x: i32, y: i32) -> Ground {
    region(seed, x, y).ground()
}

/// Snow covers the north with tundra below it. South of that lie the Gloomwood in the west, the
/// Black Fen in the south-west, the Ashlands in the south-east and meadows with woods between.
pub(super) fn region(seed: u64, x: i32, y: i32) -> Region {
    let (fx, fy) = (x as f32, y as f32);
    let ragged = hash_unit(seed ^ 0xF1, x, y) - 0.5;
    let warp = |salt: u64| (fbm(seed ^ salt, fx / 68.0, fy / 68.0) - 0.5) * 0.2 + ragged * 0.004;
    let east = fx / SIZE as f32 + warp(0xEA57);
    let north = fy / SIZE as f32 + warp(0xC01D);
    if north > 0.7 {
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

pub(super) fn wild_ground(seed: u64, x: i32, y: i32) -> Ground {
    let (fx, fy) = (x as f32, y as f32);
    let to_edge = x.min(y).min(SIZE - 1 - x).min(SIZE - 1 - y) as f32;
    // Steep enough that the outermost tiles are below the waterline whatever the noise says.
    let sinking = (1.0 - to_edge / SHORE).max(0.0) * 0.7;
    let height = fbm(seed ^ 0xE1E7, fx / 32.0, fy / 32.0) - sinking;
    // Mountains gather in the north.
    let north = fy / SIZE as f32;
    let peak = 0.68 - 0.07 * north;
    if height < 0.32 {
        return Ground::Water;
    }
    if height > peak {
        return Ground::Rock;
    }
    let region = region_ground(seed, x, y);
    let pools = fbm(seed ^ 0xB06, fx / 9.0, fy / 9.0);
    match region {
        Ground::Mire if pools > 0.6 => Ground::Bog,
        Ground::Ash if pools > 0.66 => Ground::Lava,
        Ground::Grass | Ground::Forest if height < 0.35 => Ground::Sand,
        _ => region,
    }
}
