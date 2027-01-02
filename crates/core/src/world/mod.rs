//! World generation and movement. Positions are in world units with `y` growing northwards, and
//! only mean something together with the area they are in.

mod area;
mod cave;
mod city;
mod city_plans;
mod climate;
mod interior;
mod layout;
mod outdoors;
mod props;
mod sea;
mod signpost;

pub use area::{AreaId, BuildingId, Portal};
pub use cave::chamber;
pub use climate::{HEARTH, Region, is_open_sea};
pub use interior::{beds, cell_door, entry, floor_space};
pub use outdoors::{Waypoint, wayside};
pub use props::{Ground, Prop, PropKind};
pub use sea::{HARBOURS, HULL, Harbour, ISLANDS, Island, Shore};
pub use signpost::{Board, Heading, Signpost};

use std::collections::{HashMap, HashSet, VecDeque};

use crate::daytime::{Daytime, is_between};
use crate::foe::FoeKind;
use crate::guild::GuildId;
use crate::people::PersonId;
use crate::places::{PlaceId, PlaceKind};
use crate::trade::Trade;

/// Width and height of the outdoors in tiles. The old country lies in the western square of it,
/// and the land of the orcs in what is left in the east.
pub const WIDTH: i32 = 5376;
pub const HEIGHT: i32 = 3584;
/// Tiles between the edge of the map and where the land used to begin. New countries can be raised
/// out of this sea without moving anything.
pub const SEA: i32 = 512;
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
    horses: Vec<(i32, i32)>,
    /// By the tile that they stand on.
    signposts: HashMap<(i32, i32), Signpost>,
    stalls: Vec<Stall>,
    stables: Option<Stables>,
}

/// What belongs to the stables of a city.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stables {
    /// Where whoever sells the horses stands.
    pub groom: (i32, i32),
    /// Where a horse waits for its new owner.
    pub post: (i32, i32),
}

/// A stall and what is sold there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stall {
    pub trade: Trade,
    pub tile: (i32, i32),
    /// Whoever has a name and sells their things here.
    pub keeper: Option<PersonId>,
}

impl Stall {
    /// Where the seller stands: behind the counter, and facing the customers in the south.
    pub fn seat(self) -> (i32, i32) {
        (self.tile.0, self.tile.1 + 1)
    }

    /// Whether somebody is there to sell things. `number` is that of the stall in its city.
    pub fn is_open(self, number: usize, hour: f32) -> bool {
        match self.keeper {
            Some(keeper) => !keeper.is_asleep(hour),
            None => is_between(hour, self.trade.hours(number)),
        }
    }

    /// Whether somebody on a tile stands behind this stall.
    fn is_manned_from(self, tile: (i32, i32)) -> bool {
        let (x, y) = self.seat();
        [(x, y), (x + 1, y)].contains(&tile)
    }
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

/// Goes as far as every step is allowed, sliding along whatever is in the way.
fn glide(from: (f32, f32), by: (f32, f32), is_allowed: impl Fn(f32, f32) -> bool) -> (f32, f32) {
    let steps = (by.0.abs().max(by.1.abs()) / (TILE / 2.0)).ceil().max(1.0);
    let (dx, dy) = (by.0 / steps, by.1 / steps);
    let (mut x, mut y) = from;
    for _ in 0..steps as u32 {
        if is_allowed(x + dx, y) {
            x += dx;
        }
        if is_allowed(x, y + dy) {
            y += dy;
        }
    }
    (x, y)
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
            AreaId::Cave(place) => cave::generate(seed, place),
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
            horses: vec![],
            signposts: HashMap::new(),
            stalls: vec![],
            stables: None,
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

    /// Where horses graze.
    pub fn horses(&self) -> &[(i32, i32)] {
        &self.horses
    }

    pub fn signpost(&self, tile: (i32, i32)) -> Option<&Signpost> {
        self.signposts.get(&tile)
    }

    pub fn stalls(&self) -> &[Stall] {
        &self.stalls
    }

    pub fn stables(&self) -> Option<Stables> {
        self.stables
    }

    /// What is sold at a stall of this area.
    pub fn trade_at(&self, prop: &Prop) -> Option<Trade> {
        let stall = self.stalls.iter().find(|stall| stall.tile == prop.tile);
        stall.map(|stall| stall.trade)
    }

    /// The stall that somebody on a tile stands behind.
    pub fn stall_manned_from(&self, tile: (i32, i32)) -> Option<Stall> {
        let mut stalls = self.stalls.iter().copied();
        stalls.find(|stall| stall.is_manned_from(tile))
    }

    /// The number of a nook of this city, see `crate::nook`.
    pub fn nook_at(&self, prop: &Prop) -> Option<usize> {
        match self.id {
            AreaId::City(city) => city::nook_at(city, prop.tile),
            _ => None,
        }
    }

    /// The stranger whom another one talks with all day, by their numbers.
    pub fn partner_of(&self, resident: usize) -> Option<usize> {
        let is_city = matches!(self.id, AreaId::City(_));
        (is_city && resident < city::CHATTING).then_some(resident ^ 1)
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

    /// The guild that meets in a building of this area. No place has more than one hall.
    pub fn guild_at(&self, prop: &Prop) -> Option<GuildId> {
        let place = self
            .id
            .place()
            .filter(|_| prop.kind == PropKind::GuildHall)?;
        GuildId::in_hall(BuildingId::find(place, prop.kind)?)
    }

    /// The part of the country a tile belongs to. Under a roof there is none.
    pub fn region(&self, tile: (i32, i32)) -> Option<Region> {
        match self.id {
            AreaId::Outdoors => Some(climate::region(self.seed, tile.0, tile.1)),
            AreaId::City(place) => {
                let (x, y) = place.info().tile;
                Some(climate::region(self.seed, x, y))
            }
            AreaId::Interior(_) | AreaId::Cave(_) => None,
        }
    }

    pub fn weather(&self, tile: (i32, i32)) -> Weather {
        match self.region(tile) {
            Some(
                Region::FrozenNorth
                | Region::PaleWaste
                | Region::ShatteredPeaks
                | Region::HowlingRidge,
            ) => Weather::Snow,
            Some(Region::Ashlands | Region::Forgelands) => Weather::Ash,
            _ => Weather::Clear,
        }
    }

    /// Moves a square body of half-width `half` as far as the terrain allows, sliding along walls.
    pub fn slide(&self, from: (f32, f32), by: (f32, f32), half: f32) -> (f32, f32) {
        glide(from, by, |x, y| self.fits(x, y, half))
    }

    /// Moves a boat as far as there is water.
    pub fn sail(&self, from: (f32, f32), by: (f32, f32)) -> (f32, f32) {
        glide(from, by, |x, y| self.floats(x, y))
    }

    /// Whether a boat can lie at a position.
    pub fn floats(&self, x: f32, y: f32) -> bool {
        let (left, bottom) = tile_at(x - HULL, y - HULL);
        let (right, top) = tile_at(x + HULL, y + HULL);
        let is_water = |x, y| {
            self.index(x, y)
                .is_some_and(|i| self.ground[i] == Ground::Water)
        };
        (bottom..=top).all(|ty| (left..=right).all(|tx| is_water(tx, ty)))
    }

    /// Where somebody in a boat can step onto land, if it is close enough.
    pub fn shore_near(&self, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        let (x, y) = tile_at(x, y);
        let mut around = sea::leaps().into_iter().map(|(dx, dy)| (x + dx, y + dy));
        around.find(|tile| self.is_free(*tile)).map(tile_centre)
    }

    /// The closest tile to another where a boat can lie.
    pub fn water_near(&self, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        // No island is wider than that.
        const FARTHEST: i32 = 130;
        let ring = |reach: i32| {
            let side = (-reach..=reach)
                .flat_map(move |i| [(i, -reach), (i, reach), (-reach, i), (reach, i)]);
            side.map(move |(dx, dy)| (x + dx, y + dy))
        };
        (0..=FARTHEST).flat_map(ring).find(|tile| {
            let (x, y) = tile_centre(*tile);
            self.floats(x, y)
        })
    }

    /// Whether a square body can stand at a position.
    pub fn fits(&self, x: f32, y: f32, half: f32) -> bool {
        let (left, bottom) = tile_at(x - half, y - half);
        let (right, top) = tile_at(x + half, y + half);
        (bottom..=top).all(|ty| (left..=right).all(|tx| !self.is_solid(tx, ty)))
    }

    /// The common foe that roams the given tile, if any. `roll` is uniform in `0.0..1.0`. People
    /// sleep by night, and what is dead does not.
    pub fn roaming_foe(&self, tile: (i32, i32), roll: f32, daytime: Daytime) -> Option<FoeKind> {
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
        let ground = self.ground(tile.0, tile.1);
        // Overseas, it is the orcs who own the day, and they do not sleep much either.
        if Shore::of(tile) == Shore::Orcland {
            return match ground {
                Ground::Rock | Ground::Bridge | Ground::Flagstone => None,
                Ground::Scree => Some(pick(Wolf, Orc, OrcBerserker)),
                _ if daytime == Daytime::Night => Some(pick(Orc, Wolf, OrcBerserker)),
                _ => Some(pick(Orc, OrcArcher, OrcShaman)),
            };
        }
        if daytime == Daytime::Night {
            return Some(match ground {
                Ground::Forest | Ground::Grass | Ground::Road => pick(Wolf, Wolf, Wight),
                Ground::Gloom => pick(Spider, Wight, Wolf),
                Ground::Amber => pick(Wolf, Bear, Wight),
                Ground::Steppe => pick(Wolf, Wight, Bear),
                Ground::Dune => pick(Scorpion, Scorpion, Wight),
                Ground::Scree => pick(Wolf, Wight, Wight),
                Ground::Mire => pick(Drowned, Drowned, Wight),
                Ground::Ash => pick(EmberFiend, Wight, EmberFiend),
                Ground::Tundra | Ground::Snow => pick(Wight, Wolf, Wight),
                _ => return None,
            });
        }
        Some(match ground {
            Ground::Forest | Ground::Grass | Ground::Road => pick(Wolf, Bandit, BanditArcher),
            Ground::Gloom => pick(Spider, Wolf, Wight),
            Ground::Amber => pick(Wolf, Spider, Bear),
            Ground::Steppe => pick(Bandit, BanditArcher, Bear),
            Ground::Dune => pick(Scorpion, Scorpion, Bandit),
            Ground::Scree => pick(Wolf, Wight, Bear),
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

    /// The shortest way on foot between two tiles that are not far apart, without the first one.
    pub fn path(&self, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        // Further than that, nobody goes for a bed.
        const DETOUR: i32 = 24;
        let (left, right) = (from.0.min(to.0) - DETOUR, from.0.max(to.0) + DETOUR);
        let (bottom, top) = (from.1.min(to.1) - DETOUR, from.1.max(to.1) + DETOUR);
        // Searching from the goal leaves the way already in the right order.
        let mut next = HashMap::from([(to, to)]);
        let mut open = VecDeque::from([to]);
        while let Some((x, y)) = open.pop_front() {
            if (x, y) == from {
                let onward = |tile: &(i32, i32)| (*tile != to).then(|| next[tile]);
                return Some(std::iter::successors(Some(from), onward).skip(1).collect());
            }
            for tile in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let is_near = (left..=right).contains(&tile.0) && (bottom..=top).contains(&tile.1);
                let is_open = tile == from || !self.is_solid(tile.0, tile.1);
                if is_near && is_open && !next.contains_key(&tile) {
                    next.insert(tile, (x, y));
                    open.push_back(tile);
                }
            }
        }
        None
    }

    /// The closest tile to a wished one where something can be put without blocking a door.
    pub fn free_near(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let around = |reach: i32| {
            (-reach..=reach).flat_map(move |dy| (-reach..=reach).map(move |dx| (x + dx, y + dy)))
        };
        (0..6)
            .flat_map(around)
            .find(|tile| self.is_free(*tile))
            .unwrap_or((x, y))
    }

    /// Whether nothing stands on a tile or needs it to stay clear.
    fn is_free(&self, tile: (i32, i32)) -> bool {
        !self.is_solid(tile.0, tile.1) && self.portals.iter().all(|portal| portal.tile != tile)
    }
}

/// The centre of a place in the area where its people live, or where one enters a cave.
pub fn settlement_centre(place: PlaceId) -> (i32, i32) {
    match place.info().kind {
        PlaceKind::City => city::CENTRE,
        PlaceKind::Cave => chamber(place, 0),
        _ => place.info().tile,
    }
}

/// The area a place has its life in.
pub fn settlement_area(place: PlaceId) -> AreaId {
    match place.info().kind {
        PlaceKind::City => AreaId::City(place),
        PlaceKind::Cave => AreaId::Cave(place),
        _ => AreaId::Outdoors,
    }
}

/// Where the hero finds refuge in a settlement: the area and the position.
pub fn refuge(settlement: PlaceId) -> (AreaId, (f32, f32)) {
    let (x, y) = settlement_centre(settlement);
    (settlement_area(settlement), tile_centre((x, y - 2)))
}

/// Where the chest of a place stands.
pub fn chest(place: PlaceId) -> (AreaId, (i32, i32)) {
    let tile = match place.info().kind {
        PlaceKind::Cave => {
            let (x, y) = chamber(place, 5);
            (x, y + 3)
        }
        _ => place.chest_tile(),
    };
    (settlement_area(place), tile)
}

/// Where the foes that guard a place stand. In caves, a post is a chamber and a step to the side.
pub fn garrison(place: PlaceId) -> impl Iterator<Item = (FoeKind, (i32, i32))> {
    let (cx, cy) = settlement_centre(place);
    let is_cave = place.info().kind == PlaceKind::Cave;
    place.garrison().iter().map(move |(foe, (x, y))| {
        let tile = if is_cave {
            let (cx, cy) = chamber(place, *x as usize);
            (cx + y, cy)
        } else {
            (cx + x, cy + y)
        };
        (*foe, tile)
    })
}

/// How much stronger foes are around a position. Caves and rooms are as bad as the land above.
pub fn peril(seed: u64, area: AreaId, position: (f32, f32)) -> f32 {
    let (x, y) = outdoors_position(area, position);
    let (x, y) = tile_at(x, y);
    climate::region(seed, x, y).peril()
}

/// Where an area lies on the map of the outdoors, seen from a position in it.
pub fn outdoors_position(area: AreaId, position: (f32, f32)) -> (f32, f32) {
    match area {
        AreaId::Outdoors => position,
        AreaId::City(place) | AreaId::Cave(place) => tile_centre(place.info().tile),
        AreaId::Interior(building) => match building.surroundings() {
            AreaId::Outdoors => tile_centre(building.doorstep()),
            _ => tile_centre(building.place.info().tile),
        },
    }
}

/// The tile of `from` to head for in order to get to a tile of another area inside of it.
/// `None` when the way leads out of `from` first.
pub fn way_in(from: AreaId, goal: AreaId, tile: (i32, i32)) -> Option<(i32, i32)> {
    let (mut area, mut tile) = (goal, tile);
    while area != from {
        tile = area.doorstep();
        area = area.parent()?;
    }
    Some(tile)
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
    let people = PersonId::ALL.into_iter();
    let mut points: Vec<_> = people
        .filter(|person| person.area() == area)
        .map(PersonId::tile)
        .collect();
    for place in PlaceId::ALL {
        let info = place.info();
        if area == AreaId::Outdoors {
            points.extend((info.kind != PlaceKind::City).then_some(info.tile));
            points.extend(place.blessing().map(|_| place.altar_tile()));
        }
        if area == settlement_area(place) {
            points.extend(garrison(place).map(|(_, tile)| tile));
            points.extend(place.treasure().map(|_| chest(place).1));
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
