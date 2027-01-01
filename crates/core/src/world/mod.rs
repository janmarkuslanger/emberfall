//! World generation and movement. Positions are in world units with `y` growing northwards, and
//! only mean something together with the area they are in.

mod area;
mod city;
mod climate;
mod interior;
mod layout;
mod outdoors;
mod props;

pub use area::{AreaId, BuildingId, Portal};
pub use climate::Region;
pub use interior::entry;
pub use props::{Ground, Prop, PropKind};

use std::collections::HashSet;

use crate::foe::FoeKind;
use crate::people::PersonId;
use crate::places::{PlaceId, PlaceKind};

/// Width and height of the outdoors in tiles.
pub const SIZE: i32 = 1536;
/// Edge length of a tile in world units.
pub const TILE: f32 = 16.0;
/// Edge length of a chunk in tiles.
pub const CHUNK: i32 = 16;

#[derive(Clone, Copy, Default)]
struct Cell {
    /// Cannot be walked on.
    solid: bool,
    /// Stops arrows and spells. Water is solid but not opaque.
    opaque: bool,
}

/// What falls from the sky.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Clear,
    Snow,
    Ash,
}

/// The ground, scenery and doors of one area.
pub struct AreaMap {
    id: AreaId,
    seed: u64,
    width: i32,
    height: i32,
    ground: Vec<Ground>,
    /// What lies past the edge.
    beyond: Ground,
    cells: Vec<Cell>,
    /// Props grouped by chunk.
    props: Vec<Vec<Prop>>,
    portals: Vec<Portal>,
    /// Where ordinary people without a name spend their day.
    residents: Vec<(i32, i32)>,
}

pub fn tile_centre(tile: (i32, i32)) -> (f32, f32) {
    ((tile.0 as f32 + 0.5) * TILE, (tile.1 as f32 + 0.5) * TILE)
}

pub fn tile_at(x: f32, y: f32) -> (i32, i32) {
    ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
}

pub fn distance(a: (i32, i32), b: (i32, i32)) -> f32 {
    ((a.0 - b.0) as f32).hypot((a.1 - b.1) as f32)
}

fn footprint(kind: PropKind, tile: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let (width, height) = kind.footprint();
    (0..height).flat_map(move |y| (0..width).map(move |x| (tile.0 + x, tile.1 + y)))
}

impl AreaMap {
    /// The same seed always produces the same area.
    pub fn generate(seed: u64, id: AreaId) -> Self {
        match id {
            AreaId::Outdoors => outdoors::generate(seed),
            AreaId::City(place) => city::generate(seed, place),
            AreaId::Interior(building) => interior::generate(seed, building),
        }
    }

    fn blank(seed: u64, id: AreaId, (width, height): (i32, i32), fill: Ground) -> Self {
        let chunks = (width + CHUNK - 1) / CHUNK * ((height + CHUNK - 1) / CHUNK);
        Self {
            id,
            seed,
            width,
            height,
            ground: vec![fill; (width * height) as usize],
            beyond: fill,
            cells: vec![],
            props: vec![vec![]; chunks as usize],
            portals: vec![],
            residents: vec![],
        }
    }

    pub fn id(&self) -> AreaId {
        self.id
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Width and height in tiles.
    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    pub fn portals(&self) -> &[Portal] {
        &self.portals
    }

    pub fn residents(&self) -> &[(i32, i32)] {
        &self.residents
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        ((0..self.width).contains(&x) && (0..self.height).contains(&y))
            .then(|| (y * self.width + x) as usize)
    }

    fn chunk_index(&self, chunk: (i32, i32)) -> Option<usize> {
        let (across, up) = (
            (self.width + CHUNK - 1) / CHUNK,
            (self.height + CHUNK - 1) / CHUNK,
        );
        ((0..across).contains(&chunk.0) && (0..up).contains(&chunk.1))
            .then(|| (chunk.1 * across + chunk.0) as usize)
    }

    pub fn ground(&self, x: i32, y: i32) -> Ground {
        self.index(x, y).map_or(self.beyond, |i| self.ground[i])
    }

    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_none_or(|i| self.cells[i].solid)
    }

    pub fn blocks_shots(&self, x: f32, y: f32) -> bool {
        let (x, y) = tile_at(x, y);
        self.index(x, y).is_none_or(|i| self.cells[i].opaque)
    }

    pub fn props_in_chunk(&self, chunk: (i32, i32)) -> &[Prop] {
        self.chunk_index(chunk).map_or(&[], |i| &self.props[i])
    }

    /// The part of the country a tile belongs to. Under a roof there is none.
    pub fn region(&self, tile: (i32, i32)) -> Option<Region> {
        match self.id {
            AreaId::Outdoors => Some(climate::region(self.seed, tile.0, tile.1)),
            AreaId::City(place) => {
                let (x, y) = place.info().tile;
                Some(climate::region(self.seed, x, y))
            }
            AreaId::Interior(_) => None,
        }
    }

    pub fn weather(&self, tile: (i32, i32)) -> Weather {
        match self.region(tile) {
            Some(Region::FrozenNorth) => Weather::Snow,
            Some(Region::Ashlands) => Weather::Ash,
            _ => Weather::Clear,
        }
    }

    /// Moves a square body of half-width `half` as far as the terrain allows, sliding along walls.
    pub fn slide(&self, from: (f32, f32), by: (f32, f32), half: f32) -> (f32, f32) {
        let steps = (by.0.abs().max(by.1.abs()) / (TILE / 2.0)).ceil().max(1.0);
        let (dx, dy) = (by.0 / steps, by.1 / steps);
        let (mut x, mut y) = from;
        for _ in 0..steps as u32 {
            if self.fits(x + dx, y, half) {
                x += dx;
            }
            if self.fits(x, y + dy, half) {
                y += dy;
            }
        }
        (x, y)
    }

    /// Whether a square body can stand at a position.
    pub fn fits(&self, x: f32, y: f32, half: f32) -> bool {
        let (left, bottom) = tile_at(x - half, y - half);
        let (right, top) = tile_at(x + half, y + half);
        (bottom..=top).all(|ty| (left..=right).all(|tx| !self.is_solid(tx, ty)))
    }

    /// The common foe that roams the given tile, if any. `roll` is uniform in `0.0..1.0`.
    pub fn roaming_foe(&self, tile: (i32, i32), roll: f32) -> Option<FoeKind> {
        if self.id != AreaId::Outdoors || self.is_solid(tile.0, tile.1) {
            return None;
        }
        let near_people = PlaceId::ALL.into_iter().any(|place| {
            let place = place.info();
            place.kind.is_settled() && distance(place.tile, tile) < place.radius as f32 + 14.0
        });
        if near_people {
            return None;
        }
        let pick = |common, second, rare| match roll {
            ..0.55 => common,
            ..0.85 => second,
            _ => rare,
        };
        use FoeKind::*;
        Some(match self.ground(tile.0, tile.1) {
            Ground::Forest | Ground::Grass | Ground::Road => pick(Wolf, Bandit, BanditArcher),
            Ground::Gloom => pick(Spider, Wolf, Wight),
            Ground::Mire => pick(Drowned, Spider, Wight),
            Ground::Ash => pick(EmberFiend, Wight, EmberFiend),
            Ground::Tundra | Ground::Snow => pick(Wolf, Wight, Wight),
            _ => return None,
        })
    }

    fn set_ground(&mut self, x: i32, y: i32, ground: Ground) {
        if let Some(i) = self.index(x, y) {
            self.ground[i] = ground;
        }
    }

    /// Derives what can be walked on from the finished ground. Props come after this.
    fn harden(&mut self) {
        self.cells = self
            .ground
            .iter()
            .map(|ground| Cell {
                solid: ground.is_solid(),
                opaque: ground.is_opaque(),
            })
            .collect();
    }

    fn place(&mut self, kind: PropKind, tile: (i32, i32)) {
        let chunk = (tile.0.div_euclid(CHUNK), tile.1.div_euclid(CHUNK));
        let Some(chunk) = self.chunk_index(chunk) else {
            return;
        };
        self.props[chunk].push(Prop { kind, tile });
        if !kind.is_solid() {
            return;
        }
        let cell = Cell {
            solid: true,
            opaque: kind.is_opaque(),
        };
        for (x, y) in footprint(kind, tile) {
            if let Some(i) = self.index(x, y) {
                self.cells[i] = cell;
            }
        }
    }

    /// Whether nothing stands on a tile or needs it to stay clear.
    fn is_free(&self, tile: (i32, i32)) -> bool {
        !self.is_solid(tile.0, tile.1) && self.portals.iter().all(|portal| portal.tile != tile)
    }
}

/// The centre of a settlement in the area where its people live.
pub fn settlement_centre(settlement: PlaceId) -> (i32, i32) {
    match settlement.info().kind {
        PlaceKind::City => city::CENTRE,
        _ => settlement.info().tile,
    }
}

/// Where the hero finds refuge in a settlement: the area and the position.
pub fn refuge(settlement: PlaceId) -> (AreaId, (f32, f32)) {
    let area = match settlement.info().kind {
        PlaceKind::City => AreaId::City(settlement),
        _ => AreaId::Outdoors,
    };
    let (x, y) = settlement_centre(settlement);
    (area, tile_centre((x, y - 2)))
}

/// Where an area lies on the map of the outdoors, seen from a position in it.
pub fn outdoors_position(area: AreaId, position: (f32, f32)) -> (f32, f32) {
    match area {
        AreaId::Outdoors => position,
        AreaId::City(place) => tile_centre(place.info().tile),
        AreaId::Interior(building) => match building.surroundings() {
            AreaId::Outdoors => tile_centre(building.doorstep()),
            _ => tile_centre(building.place.info().tile),
        },
    }
}

/// The village or city closest to a position outdoors.
pub fn nearest_village(position: (f32, f32)) -> PlaceId {
    let tile = tile_at(position.0, position.1);
    PlaceId::ALL
        .into_iter()
        .filter(|place| matches!(place.info().kind, PlaceKind::Village | PlaceKind::City))
        .min_by(|a, b| distance(a.info().tile, tile).total_cmp(&distance(b.info().tile, tile)))
        .unwrap_or(PlaceId::Hearthvale)
}

/// Tiles of an area on which something of interest stands. Each one must be reachable.
pub fn points_of_interest(area: AreaId) -> Vec<(i32, i32)> {
    let mut points: Vec<_> = PersonId::ALL
        .into_iter()
        .filter(|person| person.area() == area)
        .map(PersonId::tile)
        .collect();
    if area == AreaId::Outdoors {
        for place in PlaceId::ALL {
            let info = place.info();
            if info.kind != PlaceKind::City {
                points.push(info.tile);
            }
            let garrison = place.garrison().iter();
            points.extend(garrison.map(|(_, by)| (info.tile.0 + by.0, info.tile.1 + by.1)));
            points.extend(place.treasure().map(|_| place.chest_tile()));
            points.extend(place.blessing().map(|_| place.altar_tile()));
        }
    }
    points
}

/// Every area that can be reached from the outdoors of a seed.
pub fn all_areas(seed: u64) -> Vec<AreaId> {
    let mut found = vec![AreaId::Outdoors];
    let mut known: HashSet<_> = found.iter().copied().collect();
    let mut next = 0;
    while let Some(area) = found.get(next).copied() {
        next += 1;
        for portal in AreaMap::generate(seed, area).portals {
            if known.insert(portal.to) {
                found.push(portal.to);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests;
