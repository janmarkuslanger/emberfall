//! The open country: one map from coast to coast, with every place and the ways between them.

use super::climate::{region_ground, wild_ground};
use super::*;
use crate::noise::{fbm, hash_unit};

/// Half the width and height of the walled block a city forms in the open country.
const CITY_BLOCK: (i32, i32) = (16, 12);

/// One flag per tile.
pub(super) struct Mask(Vec<bool>);

impl Mask {
    fn add(&mut self, (x, y): (i32, i32)) {
        if (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
            self.0[(y * WIDTH + x) as usize] = true;
        }
    }

    pub(super) fn has(&self, (x, y): (i32, i32)) -> bool {
        (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) && self.0[(y * WIDTH + x) as usize]
    }
}

pub(super) fn generate(seed: u64) -> AreaMap {
    let mut map = AreaMap::blank(seed, AreaId::Outdoors, (WIDTH, HEIGHT), Ground::Water);
    // The noise of several million tiles is the slow part, so every core takes some rows.
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let rows = (HEIGHT as usize).div_ceil(workers);
    std::thread::scope(|scope| {
        for (part, ground) in map.ground.chunks_mut(rows * WIDTH as usize).enumerate() {
            scope.spawn(move || {
                for (i, tile) in ground.iter_mut().enumerate() {
                    let i = (i + part * rows * WIDTH as usize) as i32;
                    *tile = wild_ground(seed, i % WIDTH, i / WIDTH);
                }
            });
        }
    });
    PlaceId::ALL
        .into_iter()
        .for_each(|place| clear(&mut map, place));
    let mut ways = Mask(vec![false; (WIDTH * HEIGHT) as usize]);
    for (salt, from, to, trail) in all_ways() {
        carve_way(&mut map, salt, from, to, trail, &mut ways);
    }
    for place in PlaceId::ALL {
        if place.info().kind == PlaceKind::Farm {
            sow(&mut map, place, &ways);
        }
    }
    for (x, y) in HARBOURS.iter().flat_map(Harbour::pier) {
        map.set_ground(x, y, Ground::Bridge);
        ways.add((x, y));
    }
    map.harden();
    grow_wilds(&mut map, &ways);
    for place in PlaceId::ALL {
        match place.info().kind {
            PlaceKind::City => wall_in(&mut map, place),
            _ => furnish(&mut map, place, &ways),
        }
    }
    signpost::put_up(&mut map, &ways);
    map
}

fn clear(map: &mut AreaMap, place: PlaceId) {
    let info = place.info();
    let floor = match info.kind {
        PlaceKind::Barrow
        | PlaceKind::Lair
        | PlaceKind::Ruin
        | PlaceKind::Shrine
        | PlaceKind::Stronghold => Ground::Flagstone,
        PlaceKind::City => Ground::Cobble,
        _ => region_ground(map.seed, info.tile.0, info.tile.1),
    };
    for y in -info.radius..=info.radius {
        for x in -info.radius..=info.radius {
            if distance((0, 0), (x, y)) <= info.radius as f32 {
                map.set_ground(info.tile.0 + x, info.tile.1 + y, floor);
            }
        }
    }
}

/// The tile after a share of a way. Each way winds differently, and differently in each world.
pub(super) fn along(seed: u64, salt: u64, from: PlaceId, to: PlaceId, t: f32) -> (i32, i32) {
    let (a, b) = (from.info().tile, to.info().tile);
    let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    let length = dx.hypot(dy);
    let sway = (fbm(seed ^ (0xD0AD + salt), t * length / 22.0, 0.5) - 0.5)
        * 60.0
        * (t * std::f32::consts::PI).sin();
    let x = (a.0 as f32 + dx * t - dy / length * sway).round() as i32;
    let y = (a.1 as f32 + dy * t + dx / length * sway).round() as i32;
    (x, y)
}

/// Every road and trail with the number that decides how it winds.
pub(super) fn all_ways() -> impl Iterator<Item = (u64, PlaceId, PlaceId, bool)> {
    let roads = PlaceId::ROADS.into_iter().zip(0..);
    let trails = PlaceId::TRAILS.into_iter().zip(1000..);
    roads
        .map(|((from, to), salt)| (salt, from, to, false))
        .chain(trails.map(|((from, to), salt)| (salt, from, to, true)))
}

/// The tile after a share of the way between two places, in percent. Without a way between them it
/// is where the way would begin.
pub fn wayside(seed: u64, from: PlaceId, to: PlaceId, share: u32) -> (i32, i32) {
    let way = all_ways().find(|(_, a, b, _)| (*a, *b) == (from, to));
    way.map_or(from.info().tile, |(salt, ..)| {
        along(seed, salt, from, to, share as f32 / 100.0)
    })
}

/// Somewhere on a road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waypoint {
    pub from: PlaceId,
    pub to: PlaceId,
    /// How much of the way from one to the other lies behind it, from 0 to 1.
    pub share: f32,
}

impl Waypoint {
    /// Every few tiles of all roads that are at least and at most so far from a tile.
    pub fn around(seed: u64, tile: (i32, i32), least: f32, most: f32) -> Vec<Self> {
        const STEP: f32 = 3.0;
        // No road winds farther away from the straight line than that.
        const SWAY: f32 = 32.0;
        let roads = PlaceId::ROADS.into_iter().filter(|(from, to)| {
            let (a, b) = (from.info().tile, to.info().tile);
            distance(a, tile) + distance(tile, b) < distance(a, b) + 2.0 * (most + SWAY)
        });
        let all = roads.flat_map(|(from, to)| {
            let steps = (distance(from.info().tile, to.info().tile) / STEP).ceil();
            (0..=steps as i32).map(move |step| Self {
                from,
                to,
                share: step as f32 / steps,
            })
        });
        all.filter(|point| (least..=most).contains(&distance(point.tile(seed), tile)))
            .collect()
    }

    pub fn tile(self, seed: u64) -> (i32, i32) {
        let way = all_ways().find(|(_, a, b, _)| (*a, *b) == (self.from, self.to));
        way.map_or(self.from.info().tile, |(salt, ..)| {
            along(seed, salt, self.from, self.to, self.share)
        })
    }

    /// Farther along by some tiles, or back if there are fewer than none.
    pub fn onward(self, tiles: f32) -> Self {
        let length = distance(self.from.info().tile, self.to.info().tile);
        Self {
            share: (self.share + tiles / length).clamp(0.0, 1.0),
            ..self
        }
    }
}

/// Lays a winding, two tiles wide way, bridging water and cutting through rock. A trail leaves
/// open country as it is, so it only shows where there would be no getting through.
fn carve_way(
    map: &mut AreaMap,
    salt: u64,
    from: PlaceId,
    to: PlaceId,
    trail: bool,
    ways: &mut Mask,
) {
    let (a, b) = (from.info().tile, to.info().tile);
    let steps = (((b.0 - a.0) as f32).hypot((b.1 - a.1) as f32) * 3.0) as i32;
    for step in 0..=steps {
        let (x, y) = along(map.seed, salt, from, to, step as f32 / steps as f32);
        for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let tile = (x + ox, y + oy);
            ways.add(tile);
            let surface = match map.ground(tile.0, tile.1) {
                Ground::Water | Ground::Bog | Ground::Lava | Ground::Bridge => Ground::Bridge,
                paved @ (Ground::Flagstone | Ground::Cobble) => paved,
                Ground::Rock => Ground::Road,
                open if trail => open,
                _ => Ground::Road,
            };
            map.set_ground(tile.0, tile.1, surface);
        }
    }
}

/// Lays out the fields of a farm around the ways.
fn sow(map: &mut AreaMap, place: PlaceId, ways: &Mask) {
    let (cx, cy) = place.info().tile;
    for (west, south, east, north) in layout::FIELDS {
        for y in south..=north {
            for x in west..=east {
                let tile = (cx + x, cy + y);
                if !ways.has(tile) {
                    map.set_ground(tile.0, tile.1, Ground::Field);
                }
            }
        }
    }
}

fn grow_wilds(map: &mut AreaMap, ways: &Mask) {
    let mut clearings = Mask(vec![false; (WIDTH * HEIGHT) as usize]);
    for place in PlaceId::ALL {
        let info = place.info();
        let reach = info.radius + 1;
        for y in -reach..=reach {
            for x in -reach..=reach {
                if distance((0, 0), (x, y)) <= reach as f32 {
                    clearings.add((info.tile.0 + x, info.tile.1 + y));
                }
            }
        }
    }
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            // Keeping ways clear is what makes every place reachable, and it lets attentive
            // travellers spot a trail as a gap between the trees.
            if clearings.has((x, y)) || ways.has((x, y)) {
                continue;
            }
            let roll = hash_unit(map.seed ^ 0x7EE5, x - SEA, y - SEA);
            // Cumulative chances: tree, boulder, and what glows or blooms there.
            use PropKind::*;
            let (tree, chances, light) = match map.ground(x, y) {
                Ground::Forest => (Pine, [0.17, 0.18, 0.188], FrostBloom),
                Ground::Grass => (Birch, [0.02, 0.026, 0.028], FrostBloom),
                Ground::Gloom => (Pine, [0.23, 0.24, 0.262], GlowShroom),
                Ground::Mire => (DeadTree, [0.06, 0.065, 0.08], GlowShroom),
                Ground::Ash => (CharredTree, [0.035, 0.06, 0.075], Vent),
                Ground::Tundra => (Pine, [0.035, 0.05, 0.062], FrostBloom),
                Ground::Amber => (AmberTree, [0.15, 0.157, 0.172], GlowShroom),
                Ground::Steppe => (Birch, [0.006, 0.012, 0.015], FrostBloom),
                Ground::Dune => (Cactus, [0.012, 0.017, 0.018], Palm),
                Ground::Scree => (SnowyPine, [0.03, 0.075, 0.08], FrostBloom),
                Ground::Clay => (DeadTree, [0.008, 0.024, 0.024], FrostBloom),
                Ground::Felled => (Stump, [0.075, 0.08, 0.083], DeadTree),
                Ground::Snow => (SnowyPine, [0.06, 0.075, 0.081], FrostBloom),
                _ => continue,
            };
            // Oaks stand in the meadows, and here and there among the pines of the Greenwood.
            let oaks = match map.ground(x, y) {
                Ground::Grass => 0.65,
                Ground::Forest => 0.3,
                _ => 0.0,
            };
            let tree = if hash_unit(map.seed ^ 0x0A4, x, y) < oaks {
                Oak
            } else if map.ground(x, y) == Ground::Grass && hash_unit(map.seed ^ 0xA991E, x, y) < 0.2
            {
                // Somebody has thrown away a core here once.
                AppleTree
            } else {
                tree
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
            map.place(kind, (x, y));
        }
    }
}

fn furnish(map: &mut AreaMap, place: PlaceId, ways: &Mask) {
    let info = place.info();
    // People live in the buildings, and the stone of a standing stone is the point of its place.
    // Anything else gives way to a road that happens to enter there.
    let stands = |kind: PropKind| {
        matches!(kind, PropKind::StandingStone | PropKind::CaveMouth) || kind.is_building()
    };
    let mut buildings = BuildingId::all_in(place).into_iter();
    for (kind, offset) in layout::furniture(info.kind) {
        let building = kind.is_building().then(|| buildings.next()).flatten();
        let tile = (info.tile.0 + offset.0, info.tile.1 + offset.1);
        if !stands(*kind) && footprint(*kind, tile).any(|tile| ways.has(tile)) {
            continue;
        }
        map.place(*kind, tile);
        if let Some((building, ..)) = building {
            map.portals.push(building.front_door());
        }
    }
    if info.kind == PlaceKind::Cave {
        map.portals.push(Portal {
            tile: cave::mouth(place),
            to: AreaId::Cave(place),
            arrival: cave::entry(place),
        });
    }
    if info.kind == PlaceKind::Farm {
        map.residents.push((info.tile.0 - 2, info.tile.1 - 2));
        map.residents.push((info.tile.0 + 3, info.tile.1 + 1));
        map.horses.push((info.tile.0 - 7, info.tile.1));
        map.horses.push((info.tile.0 + 8, info.tile.1 + 1));
    }
}

/// From outside, a city is a block of walls and roofs with a gate in the south. Every road ends
/// on the paved ground around it.
fn wall_in(map: &mut AreaMap, place: PlaceId) {
    let (cx, cy) = place.info().tile;
    let (half_width, half_height) = CITY_BLOCK;
    let gate = (cx - 1, cy - half_height);
    for y in -half_height..=half_height {
        for x in -half_width..=half_width {
            let tile = (cx + x, cy + y);
            let on_wall = x.abs() == half_width || y.abs() == half_height;
            let in_gate = footprint(PropKind::Gate, gate).any(|part| part == tile);
            if on_wall && !in_gate {
                map.place(PropKind::Wall, tile);
            }
        }
    }
    use PropKind::*;
    for (kind, (x, y)) in [
        (TownHouse, (-14, 6)),
        (TownHouse, (-8, 7)),
        (GreatHall, (-3, 5)),
        (TownHouse, (9, 7)),
        (Tower, (-13, 0)),
        (TownHouse, (-7, 0)),
        (Temple, (-1, -2)),
        (TownHouse, (8, 0)),
        (TownHouse, (-13, -7)),
        (TownHouse, (-7, -8)),
        (Tower, (5, -8)),
        (TownHouse, (10, -7)),
        (Lamp, (-3, -14)),
        (Lamp, (3, -14)),
        (Lamp, (-18, 0)),
        (Lamp, (18, 0)),
        (Lamp, (0, 15)),
    ] {
        map.place(kind, (cx + x, cy + y));
    }
    map.place(Gate, gate);
    map.portals.push(Portal {
        tile: approach(place),
        to: AreaId::City(place),
        arrival: city::GATE,
    });
}

/// The tile before the gate of a city.
pub(super) fn approach(city: PlaceId) -> (i32, i32) {
    let (x, y) = city.info().tile;
    (x, y - CITY_BLOCK.1 - 1)
}
