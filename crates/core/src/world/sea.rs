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
/// The waters between the old country and the orcs, by how far east they are. No cape of either
/// reaches them.
const STRAIT: i32 = 3560;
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

pub const HARBOURS: [Harbour; 6] = [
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
    Harbour {
        place: PlaceId::Eastwatch,
        side: 1,
        out: (3010, 1110),
    },
    // On the other side, so that nobody who falls there is stuck.
    Harbour {
        place: PlaceId::Landfall,
        side: -1,
        out: (3090, 1330),
    },
];

/// Land that only a boat leads to.
pub struct Island {
    /// The middle, counted like the tiles of places.
    middle: (i32, i32),
    /// How far it is from there to the beach, give or take a cove.
    reach: f32,
    /// The harbour whose boat leads there.
    pub harbour: PlaceId,
}

pub const ISLANDS: [Island; 4] = [
    // In the Sound, where there is less room.
    Island {
        middle: (2054, 1400),
        reach: 52.0,
        harbour: PlaceId::SaltmereQuay,
    },
    Island {
        middle: (-250, -250),
        reach: 100.0,
        harbour: PlaceId::GullsLanding,
    },
    Island {
        middle: (2810, -250),
        reach: 100.0,
        harbour: PlaceId::DhowHarbour,
    },
    Island {
        middle: (-250, 2810),
        reach: 100.0,
        harbour: PlaceId::IcebreakLanding,
    },
];

/// The land that a tile belongs to. Only boats go from one to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shore {
    Mainland,
    /// One of the islands, by its number.
    Island(usize),
    /// Where the orcs come from.
    Orcland,
}

impl Shore {
    pub fn of(tile: (i32, i32)) -> Self {
        if is_past_the_strait(tile.0) {
            return Self::Orcland;
        }
        let island = ISLANDS
            .iter()
            .position(|island| island.is_around(tile, 0.0));
        island.map_or(Self::Mainland, Self::Island)
    }

    /// The harbour on the mainland whose boat leads there.
    pub fn harbour(self) -> Option<&'static Harbour> {
        match self {
            Self::Mainland => None,
            Self::Island(number) => Harbour::of(ISLANDS[number].harbour),
            Self::Orcland => Harbour::of(PlaceId::Eastwatch),
        }
    }
}

/// Whether a tile lies on the side of the orcs, by how far east it is.
pub(super) fn is_past_the_strait(x: i32) -> bool {
    x > STRAIT
}

/// How far capes reach out beyond the reach of an island, as a share of it.
const ISLAND_CAPES: f32 = 1.15;

impl Island {
    pub fn middle(&self) -> (i32, i32) {
        (self.middle.0 + super::SEA, self.middle.1 + super::SEA)
    }

    /// The island that a tile lies on, or in the surf of.
    pub fn at(tile: (i32, i32)) -> Option<&'static Self> {
        ISLANDS.iter().find(|island| island.is_around(tile, 0.0))
    }

    /// Everything to be found there.
    pub fn places(&'static self) -> impl Iterator<Item = PlaceId> {
        let places = PlaceId::ALL.into_iter();
        places.filter(|place| self.is_around(place.info().tile, 0.0))
    }

    fn is_around(&self, tile: (i32, i32), farther: f32) -> bool {
        distance(self.middle(), tile) < self.reach * ISLAND_CAPES + farther
    }

    /// How many tiles inland a tile lies; below zero is the sea.
    fn inland(&self, seed: u64, tile: (i32, i32)) -> f32 {
        // Large islands have wide coves, and small ones narrow ones.
        let coves = self.reach * 0.3;
        let (x, y) = (tile.0 as f32 / coves, tile.1 as f32 / coves);
        let ragged = fbm(seed ^ 0x151E, x, y) - 0.5;
        self.reach * (0.9 + 0.5 * ragged) - distance(self.middle(), tile)
    }
}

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
    if let Some(island) = Island::at(tile) {
        let inland = island.inland(seed, tile);
        if inland > 0.0 {
            return Some(match local() {
                // The sea has left no snow on the beach, but where it is cold it has left ice.
                Ground::Snow if inland < 4.0 => Ground::Snow,
                _ if inland < 4.0 => Ground::Sand,
                // Crags, but no lakes: a boat that has lost its water must not end up in one.
                _ if inland > 9.0 && is_crag(seed, tile) => Ground::Rock,
                ground => ground,
            });
        }
    }
    let is_channel = HARBOURS.iter().any(|harbour| harbour.has_cut(seed, tile));
    is_channel.then_some(Ground::Water)
}

fn is_crag(seed: u64, (x, y): (i32, i32)) -> bool {
    fbm(seed ^ 0xC4A6, x as f32 / 22.0, y as f32 / 22.0) > 0.66
}

/// Whether there could be an island in sight of a tile.
pub(super) fn is_near_island(tile: (i32, i32)) -> bool {
    ISLANDS.iter().any(|island| island.is_around(tile, HAZE))
}

/// The steps from a boat to the land around it, the closest first.
pub(super) fn leaps() -> Vec<(i32, i32)> {
    let steps = (-LEAP..=LEAP).flat_map(|y| (-LEAP..=LEAP).map(move |x| (x, y)));
    let mut steps: Vec<_> = steps.collect();
    steps.sort_by_key(|(x, y)| x * x + y * y);
    steps
}
