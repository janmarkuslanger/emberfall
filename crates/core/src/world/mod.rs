//! World generation and movement. Positions are in world units with `y` growing northwards.

mod climate;
mod layout;

use std::collections::HashSet;

use climate::{region_ground, wild_ground};

use crate::foe::FoeKind;
use crate::noise::{fbm, hash_unit};
use crate::people::PersonId;
use crate::places::{PlaceId, PlaceKind};

/// Width and height of the world in tiles.
pub const SIZE: i32 = 768;
/// Edge length of a tile in world units.
pub const TILE: f32 = 16.0;
/// Edge length of a chunk in tiles.
pub const CHUNK: i32 = 16;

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
    Rock,
    Road,
    Bridge,
    /// Worn flagstones of barrows and lairs.
    Flagstone,
    /// Paved streets of cities.
    Cobble,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropKind {
    Pine,
    SnowyPine,
    Birch,
    Boulder,
    /// Covers a 4x3 tile footprint whose south-west corner is the prop's tile.
    House,
    /// Like a house, but of stone and slate.
    TownHouse,
    /// A market stall, two tiles wide.
    Stall,
    Well,
    Lamp,
    Wall,
    Column,
    DeadTree,
    CharredTree,
    GlowShroom,
    /// A glowing crack in the burnt ground.
    Vent,
    Tent,
    Campfire,
    Tomb,
    StandingStone,
    FrostBloom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prop {
    pub kind: PropKind,
    pub tile: (i32, i32),
}

impl PropKind {
    /// Tiles covered to the east and north of the prop's own tile.
    pub fn footprint(self) -> (i32, i32) {
        match self {
            Self::House | Self::TownHouse => (4, 3),
            Self::Stall => (2, 1),
            _ => (1, 1),
        }
    }

    fn is_solid(self) -> bool {
        !matches!(self, Self::FrostBloom | Self::GlowShroom | Self::Vent)
    }

    fn is_opaque(self) -> bool {
        self.is_solid() && !matches!(self, Self::Campfire | Self::Lamp | Self::Well)
    }
}

#[derive(Clone, Copy, Default)]
struct Cell {
    /// Cannot be walked on.
    solid: bool,
    /// Stops arrows and spells. Water is solid but not opaque.
    opaque: bool,
}

pub struct WorldMap {
    seed: u64,
    ground: Vec<Ground>,
    cells: Vec<Cell>,
    /// Props grouped by chunk.
    props: Vec<Vec<Prop>>,
}

pub fn tile_centre(tile: (i32, i32)) -> (f32, f32) {
    ((tile.0 as f32 + 0.5) * TILE, (tile.1 as f32 + 0.5) * TILE)
}

pub fn tile_at(x: f32, y: f32) -> (i32, i32) {
    ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
}

fn index(x: i32, y: i32) -> Option<usize> {
    ((0..SIZE).contains(&x) && (0..SIZE).contains(&y)).then(|| (y * SIZE + x) as usize)
}

fn chunk_index(chunk: (i32, i32)) -> Option<usize> {
    let per_side = SIZE / CHUNK;
    ((0..per_side).contains(&chunk.0) && (0..per_side).contains(&chunk.1))
        .then(|| (chunk.1 * per_side + chunk.0) as usize)
}

impl WorldMap {
    pub fn generate(seed: u64) -> Self {
        let mut ground = Vec::with_capacity((SIZE * SIZE) as usize);
        for y in 0..SIZE {
            for x in 0..SIZE {
                ground.push(wild_ground(seed, x, y));
            }
        }
        let mut world = Self {
            seed,
            cells: Vec::new(),
            ground,
            props: vec![Vec::new(); ((SIZE / CHUNK) * (SIZE / CHUNK)) as usize],
        };
        PlaceId::ALL
            .into_iter()
            .for_each(|place| world.clear(place));
        let mut paths = HashSet::new();
        for (i, (from, to)) in PlaceId::ROADS.into_iter().enumerate() {
            world.carve_way(i as u64, from, to, false, &mut paths);
        }
        for (i, (from, to)) in PlaceId::TRAILS.into_iter().enumerate() {
            world.carve_way(1000 + i as u64, from, to, true, &mut paths);
        }
        world.cells = world
            .ground
            .iter()
            .map(|ground| Cell {
                solid: matches!(
                    ground,
                    Ground::Water | Ground::Bog | Ground::Lava | Ground::Rock
                ),
                opaque: *ground == Ground::Rock,
            })
            .collect();
        world.grow_wilds(&paths);
        PlaceId::ALL
            .into_iter()
            .for_each(|place| world.furnish(place, &paths));
        world
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Everything beyond the edge is ocean.
    pub fn ground(&self, x: i32, y: i32) -> Ground {
        index(x, y).map_or(Ground::Water, |i| self.ground[i])
    }

    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        index(x, y).is_none_or(|i| self.cells[i].solid)
    }

    pub fn blocks_shots(&self, x: f32, y: f32) -> bool {
        let (x, y) = tile_at(x, y);
        index(x, y).is_none_or(|i| self.cells[i].opaque)
    }

    pub fn props_in_chunk(&self, chunk: (i32, i32)) -> &[Prop] {
        chunk_index(chunk).map_or(&[], |i| &self.props[i])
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
        let near_people = PlaceId::ALL.into_iter().any(|place| {
            let place = place.info();
            place.kind.is_settled() && distance(place.tile, tile) < place.radius as f32 + 14.0
        });
        if near_people || self.is_solid(tile.0, tile.1) {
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
        if let Some(i) = index(x, y) {
            self.ground[i] = ground;
        }
    }

    fn clear(&mut self, place: PlaceId) {
        let info = place.info();
        let floor = match info.kind {
            PlaceKind::Barrow | PlaceKind::Lair | PlaceKind::Ruin | PlaceKind::Shrine => {
                Ground::Flagstone
            }
            PlaceKind::City => Ground::Cobble,
            _ => region_ground(self.seed, info.tile.0, info.tile.1),
        };
        for y in -info.radius..=info.radius {
            for x in -info.radius..=info.radius {
                if distance((0, 0), (x, y)) <= info.radius as f32 {
                    self.set_ground(info.tile.0 + x, info.tile.1 + y, floor);
                }
            }
        }
    }

    /// Lays a winding, two tiles wide way, bridging water and cutting through rock. A trail leaves
    /// open country as it is, so it only shows where there would be no getting through.
    fn carve_way(
        &mut self,
        salt: u64,
        from: PlaceId,
        to: PlaceId,
        trail: bool,
        paths: &mut HashSet<(i32, i32)>,
    ) {
        let (a, b) = (from.info().tile, to.info().tile);
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let length = dx.hypot(dy);
        let steps = (length * 3.0) as i32;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let sway = (fbm(self.seed ^ (0xD0AD + salt), t * length / 22.0, 0.5) - 0.5)
                * 60.0
                * (t * std::f32::consts::PI).sin();
            let x = (a.0 as f32 + dx * t - dy / length * sway).round() as i32;
            let y = (a.1 as f32 + dy * t + dx / length * sway).round() as i32;
            for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let tile = (x + ox, y + oy);
                paths.insert(tile);
                let surface = match self.ground(tile.0, tile.1) {
                    Ground::Water | Ground::Bog | Ground::Lava | Ground::Bridge => Ground::Bridge,
                    paved @ (Ground::Flagstone | Ground::Cobble) => paved,
                    Ground::Rock => Ground::Road,
                    open if trail => open,
                    _ => Ground::Road,
                };
                self.set_ground(tile.0, tile.1, surface);
            }
        }
    }

    fn grow_wilds(&mut self, paths: &HashSet<(i32, i32)>) {
        for y in 0..SIZE {
            for x in 0..SIZE {
                let in_clearing = PlaceId::ALL.into_iter().any(|place| {
                    let place = place.info();
                    distance(place.tile, (x, y)) <= place.radius as f32 + 1.0
                });
                // Keeping ways clear is what makes every place reachable, and it lets attentive
                // travellers spot a trail as a gap between the trees.
                if in_clearing || paths.contains(&(x, y)) {
                    continue;
                }
                let roll = hash_unit(self.seed ^ 0x7EE5, x, y);
                // Cumulative chances: tree, boulder, and what glows or blooms there.
                use PropKind::*;
                let (tree, chances, light) = match self.ground(x, y) {
                    Ground::Forest => (Pine, [0.15, 0.16, 0.168], FrostBloom),
                    Ground::Grass => (Birch, [0.025, 0.032, 0.034], FrostBloom),
                    Ground::Gloom => (Pine, [0.23, 0.24, 0.262], GlowShroom),
                    Ground::Mire => (DeadTree, [0.06, 0.065, 0.08], GlowShroom),
                    Ground::Ash => (CharredTree, [0.035, 0.06, 0.075], Vent),
                    Ground::Tundra => (Pine, [0.035, 0.05, 0.062], FrostBloom),
                    Ground::Snow => (SnowyPine, [0.06, 0.075, 0.081], FrostBloom),
                    _ => continue,
                };
                let kind = if roll < chances[0] {
                    tree
                } else if roll < chances[1] {
                    Boulder
                } else if roll < chances[2] {
                    light
                } else {
                    continue;
                };
                self.place(kind, (x, y));
            }
        }
    }

    fn furnish(&mut self, place: PlaceId, paths: &HashSet<(i32, i32)>) {
        let info = place.info();
        for (kind, offset) in layout::furniture(info.kind) {
            let tile = (info.tile.0 + offset.0, info.tile.1 + offset.1);
            // Ways decide where they enter a place, so anything in their way is left out. A
            // standing stone is the point of its place and always stands.
            let in_the_way = footprint(*kind, tile).any(|tile| paths.contains(&tile));
            if !in_the_way || *kind == PropKind::StandingStone {
                self.place(*kind, tile);
            }
        }
        if info.kind == PlaceKind::City {
            self.wall_in(info.tile, info.radius as f32 - 1.0, paths);
        }
    }

    /// Rings a city with a wall. Every way that crosses it leaves a gate.
    fn wall_in(&mut self, centre: (i32, i32), radius: f32, paths: &HashSet<(i32, i32)>) {
        let reach = radius as i32 + 1;
        for y in -reach..=reach {
            for x in -reach..=reach {
                let tile = (centre.0 + x, centre.1 + y);
                let on_ring = (distance((0, 0), (x, y)) - radius).abs() < 0.5;
                if on_ring && !paths.contains(&tile) {
                    self.place(PropKind::Wall, tile);
                }
            }
        }
    }

    fn place(&mut self, kind: PropKind, tile: (i32, i32)) {
        let Some(chunk) = chunk_index((tile.0.div_euclid(CHUNK), tile.1.div_euclid(CHUNK))) else {
            return;
        };
        self.props[chunk].push(Prop { kind, tile });
        let cell = Cell {
            solid: kind.is_solid(),
            opaque: kind.is_opaque(),
        };
        for (x, y) in footprint(kind, tile) {
            if let Some(i) = index(x, y) {
                self.cells[i] = cell;
            }
        }
    }
}

fn footprint(kind: PropKind, tile: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let (width, height) = kind.footprint();
    (0..height).flat_map(move |y| (0..width).map(move |x| (tile.0 + x, tile.1 + y)))
}

pub fn distance(a: (i32, i32), b: (i32, i32)) -> f32 {
    ((a.0 - b.0) as f32).hypot((a.1 - b.1) as f32)
}

/// Where a new or defeated hero stands: in the middle of a settlement.
pub fn village_square(village: PlaceId) -> (f32, f32) {
    let (x, y) = village.info().tile;
    tile_centre((x, y - 2))
}

/// The village or city closest to a position.
pub fn nearest_village(position: (f32, f32)) -> PlaceId {
    let tile = tile_at(position.0, position.1);
    PlaceId::ALL
        .into_iter()
        .filter(|place| matches!(place.info().kind, PlaceKind::Village | PlaceKind::City))
        .min_by(|a, b| distance(a.info().tile, tile).total_cmp(&distance(b.info().tile, tile)))
        .unwrap_or(PlaceId::Hearthvale)
}

/// Tiles on which something of interest stands. Each one must be reachable.
pub fn points_of_interest() -> Vec<(i32, i32)> {
    let people = PersonId::ALL.into_iter().map(PersonId::tile);
    let places = PlaceId::ALL.into_iter().flat_map(|place| {
        let centre = place.info().tile;
        let garrison = place
            .garrison()
            .iter()
            .map(move |(_, offset)| (centre.0 + offset.0, centre.1 + offset.1));
        let chest = place.treasure().map(|_| place.chest_tile());
        let altar = place.blessing().map(|_| place.altar_tile());
        garrison.chain(chest).chain(altar).chain([centre])
    });
    people.chain(places).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDS: [u64; 6] = [0, 1, 7, 42, 1234, u64::MAX];

    fn reachable(world: &WorldMap, start: (i32, i32)) -> Vec<bool> {
        let mut seen = vec![false; (SIZE * SIZE) as usize];
        let mut open = vec![start];
        while let Some((x, y)) = open.pop() {
            let Some(i) = index(x, y) else { continue };
            if seen[i] || world.is_solid(x, y) {
                continue;
            }
            seen[i] = true;
            open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        seen
    }

    #[test]
    fn everything_of_interest_can_be_reached_on_foot() {
        for seed in SEEDS.into_iter().chain(100..120) {
            let world = WorldMap::generate(seed);
            let (x, y) = village_square(PlaceId::Hearthvale);
            let seen = reachable(&world, tile_at(x, y));
            for tile in points_of_interest() {
                let i = index(tile.0, tile.1).expect("inside the world");
                assert!(seen[i], "seed {seed}: {tile:?} is cut off");
            }
            let blooms = world
                .props
                .iter()
                .flatten()
                .filter(|prop| prop.kind == PropKind::FrostBloom)
                .filter(|prop| index(prop.tile.0, prop.tile.1).is_some_and(|i| seen[i]));
            assert!(blooms.count() > 50, "seed {seed}: too few frost blooms");
        }
    }

    #[test]
    fn generation_is_deterministic_and_depends_on_the_seed() {
        let (a, b, c) = (
            WorldMap::generate(5),
            WorldMap::generate(5),
            WorldMap::generate(6),
        );
        assert_eq!(a.ground, b.ground);
        assert_eq!(a.props, b.props);
        assert_ne!(a.ground, c.ground);
    }

    #[test]
    fn the_world_offers_every_landscape() {
        for seed in SEEDS {
            let world = WorldMap::generate(seed);
            for ground in [
                Ground::Water,
                Ground::Grass,
                Ground::Forest,
                Ground::Gloom,
                Ground::Mire,
                Ground::Ash,
                Ground::Tundra,
                Ground::Snow,
                Ground::Rock,
                Ground::Road,
            ] {
                let share = world.ground.iter().filter(|g| **g == ground).count() as f32
                    / (SIZE * SIZE) as f32;
                assert!(share > 0.004, "seed {seed}: {ground:?} covers only {share}");
            }
        }
    }

    #[test]
    fn bodies_stop_at_walls_slide_along_them_and_never_tunnel() {
        let mut world = WorldMap::generate(1);
        let (cx, cy) = PlaceId::Hearthvale.info().tile;
        for y in -3..=3 {
            world.place(PropKind::Boulder, (cx + 2, cy + y));
        }
        let start = tile_centre((cx, cy));
        let (x, y) = world.slide(start, (500.0, 10.0), 4.0);
        assert!(x + 4.0 <= (cx + 2) as f32 * TILE, "went through the wall");
        assert!(y > start.1, "did not slide along the wall");
    }

    #[test]
    fn nobody_roams_near_villages_or_on_solid_ground() {
        let world = WorldMap::generate(3);
        assert_eq!(
            world.roaming_foe(PlaceId::Hearthvale.info().tile, 0.1),
            None
        );
        assert_eq!(world.roaming_foe((0, 0), 0.1), None);
    }

    #[test]
    fn the_edge_of_the_world_is_closed() {
        let world = WorldMap::generate(9);
        for i in 0..SIZE {
            for (x, y) in [(i, 0), (i, SIZE - 1), (0, i), (SIZE - 1, i)] {
                assert!(world.is_solid(x, y));
            }
        }
        assert!(world.is_solid(-1, 5) && world.is_solid(5, SIZE));
    }
}
