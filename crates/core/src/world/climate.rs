//! Which landscape lies where, before places and roads are laid out.

use super::{Ground, SIZE};
use crate::noise::{fbm, hash_unit};

/// Tiles of ocean around the land.
const SHORE: f32 = 26.0;

/// Ground by region alone, without water and mountains.
///
/// Snow covers the north with tundra below it. South of that lie the Gloomwood in the west, the
/// Black Fen in the south-west, the Ashlands in the south-east and meadows with woods between.
pub(super) fn region_ground(seed: u64, x: i32, y: i32) -> Ground {
    let (fx, fy) = (x as f32, y as f32);
    let ragged = hash_unit(seed ^ 0xF1, x, y) - 0.5;
    let warp = |salt: u64| (fbm(seed ^ salt, fx / 34.0, fy / 34.0) - 0.5) * 0.2 + ragged * 0.008;
    let east = fx / SIZE as f32 + warp(0xEA57);
    let north = fy / SIZE as f32 + warp(0xC01D);
    if north > 0.7 {
        Ground::Snow
    } else if north > 0.585 {
        Ground::Tundra
    } else if east < 0.3 && north > 0.3 {
        Ground::Gloom
    } else if east < 0.38 && north <= 0.3 {
        Ground::Mire
    } else if east > 0.66 && north < 0.34 {
        Ground::Ash
    } else if fbm(seed ^ 0x3A1, fx / 26.0, fy / 26.0) > 0.49 {
        Ground::Forest
    } else {
        Ground::Grass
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
