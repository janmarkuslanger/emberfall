//! The waters that boats sail: harbours, the channels that lead out of them, and islands.

use super::{Ground, distance};
use crate::noise::fbm;
use crate::places::PlaceId;

/// Half the width of a boat, in world units.
pub const HULL: f32 = 6.0;
/// How far from a boat the hero can step onto land, in tiles.
const LEAP: i32 = 2;
/// How many tiles the channel of a harbour runs straight before it turns towards the open water.
const STRAIGHT: i32 = 24;
/// Where the pier begins and ends, in tiles from the centre of the harbour.
const PIER: (i32, i32) = (5, 13);
/// Where the channel begins. The harbour stands between it and the land.
const QUAY: i32 = 8;
/// Half the width of a channel at the quay, and what every tile on the way out adds to it.
const CHANNEL: f32 = 7.0;
const WIDENS: f32 = 0.035;
/// Tiles around an island where the map does not pretend that there is nothing but water.
const HAZE: f32 = 40.0;

/// A harbour with a boat of its own. Wherever the coast is in a world, a channel leads out to sea.
pub struct Harbour {
    pub place: PlaceId,
    /// Which way the pier points: 1 is east, -1 is west.
    side: i32,
    /// Where its channel meets open water, counted like the tiles of places.
    out: (i32, i32),
}

pub const HARBOURS: [Harbour; 4] = [
    Harbour {
        place: PlaceId::SaltmereQuay,
        side: 1,
        out: (1990, 1375),
    },
    Harbour {
        place: PlaceId::GullsLanding,
        side: -1,
        out: (-150, -150),
    },
    Harbour {
        place: PlaceId::DhowHarbour,
        side: 1,
        out: (2710, -150),
    },
    Harbour {
        place: PlaceId::IcebreakLanding,
        side: -1,
        out: (-150, 2710),
    },
];

/// The places that only a boat leads to, and how far their islands reach.
pub const ISLANDS: [(PlaceId, f32); 4] = [
    (PlaceId::HeronIsle, 24.0),
    (PlaceId::DrownedLight, 62.0),
    (PlaceId::ShrineOfTheTides, 52.0),
    (PlaceId::SeaKingsBarrow, 66.0),
];

impl Harbour {
    pub fn of(place: PlaceId) -> Option<&'static Self> {
        HARBOURS.iter().find(|harbour| harbour.place == place)
    }

    /// Where its boat is moored, alongside the end of the pier.
    pub fn mooring(&self) -> (i32, i32) {
        let (x, y) = self.place.info().tile;
        (x + self.side * (PIER.1 - 1), y - 1)
    }

    pub(super) fn pier(&self) -> impl Iterator<Item = (i32, i32)> {
        let (x, y) = self.place.info().tile;
        (PIER.0..=PIER.1).flat_map(move |out| [0, 1].map(|up| (x + self.side * out, y + up)))
    }

    /// Whether a tile belongs to the channel.
    fn has_cut(&self, seed: u64, tile: (i32, i32)) -> bool {
        let (x, y) = self.place.info().tile;
        let quay = (x + self.side * QUAY, y);
        let bend = (x + self.side * STRAIGHT, y);
        let (out_x, out_y) = self.out;
        let out = (out_x + super::SEA, out_y + super::SEA);
        let first = from_line(tile, quay, bend);
        let second = from_line(tile, bend, out);
        let (away, along) = if first.0 < second.0 { first } else { second };
        // Nothing is wider than this, and noise is slow.
        let wide = CHANNEL + WIDENS * along;
        if away > wide * 1.4 || (tile.0 - quay.0) * self.side < 0 {
            return false;
        }
        let ragged = fbm(seed ^ 0xF10D, tile.0 as f32 / 14.0, tile.1 as f32 / 14.0) - 0.5;
        away < wide * (1.0 + 0.7 * ragged)
    }
}

/// How far a tile is from a straight line, and how far along the line that is.
fn from_line(tile: (i32, i32), from: (i32, i32), to: (i32, i32)) -> (f32, f32) {
    let (dx, dy) = ((to.0 - from.0) as f32, (to.1 - from.1) as f32);
    let (px, py) = ((tile.0 - from.0) as f32, (tile.1 - from.1) as f32);
    let length = dx.hypot(dy);
    let along = ((px * dx + py * dy) / length).clamp(0.0, length);
    let (nx, ny) = (
        from.0 as f32 + dx / length * along,
        from.1 as f32 + dy / length * along,
    );
    ((tile.0 as f32 - nx).hypot(tile.1 as f32 - ny), along)
}

/// What islands and channels make of a tile, if anything. `local` is the ground of the region.
pub(super) fn shaped(seed: u64, tile: (i32, i32), local: impl Fn() -> Ground) -> Option<Ground> {
    for (place, reach) in ISLANDS {
        let away = distance(place.info().tile, tile);
        if away > reach * 1.3 {
            continue;
        }
        let ragged = fbm(seed ^ 0x151E, tile.0 as f32 / 18.0, tile.1 as f32 / 18.0) - 0.5;
        let inland = reach * (0.9 + 0.5 * ragged) - away;
        if inland > 0.0 {
            return Some(match local() {
                // The sea has left no snow on the beach, but where it is cold it has left ice.
                Ground::Snow => Ground::Snow,
                _ if inland < 4.0 => Ground::Sand,
                ground => ground,
            });
        }
    }
    let is_channel = HARBOURS.iter().any(|harbour| harbour.has_cut(seed, tile));
    is_channel.then_some(Ground::Water)
}

/// Whether there could be an island in sight of a tile.
pub(super) fn is_near_island(tile: (i32, i32)) -> bool {
    ISLANDS
        .iter()
        .any(|(place, reach)| distance(place.info().tile, tile) < reach + HAZE)
}

/// The steps from a boat to the land around it, the closest first.
pub(super) fn leaps() -> Vec<(i32, i32)> {
    let steps = (-LEAP..=LEAP).flat_map(|y| (-LEAP..=LEAP).map(move |x| (x, y)));
    let mut steps: Vec<_> = steps.collect();
    steps.sort_by_key(|(x, y)| x * x + y * y);
    steps
}
