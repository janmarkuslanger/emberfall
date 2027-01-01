//! The open country: one map from coast to coast, with every place and the ways between them.

use super::climate::{region_ground, wild_ground};
use super::*;
use crate::noise::{fbm, hash_unit};

/// Half the width and height of the walled block a city forms in the open country.
const CITY_BLOCK: (i32, i32) = (10, 8);

/// One flag per tile.
struct Mask(Vec<bool>);

impl Mask {
    fn add(&mut self, (x, y): (i32, i32)) {
        if (0..SIZE).contains(&x) && (0..SIZE).contains(&y) {
            self.0[(y * SIZE + x) as usize] = true;
        }
    }

    fn has(&self, (x, y): (i32, i32)) -> bool {
        (0..SIZE).contains(&x) && (0..SIZE).contains(&y) && self.0[(y * SIZE + x) as usize]
    }
}

pub(super) fn generate(seed: u64) -> AreaMap {
    let mut map = AreaMap::blank(seed, AreaId::Outdoors, (SIZE, SIZE), Ground::Water);
    for y in 0..SIZE {
        for x in 0..SIZE {
            map.ground[(y * SIZE + x) as usize] = wild_ground(seed, x, y);
        }
    }
    PlaceId::ALL
        .into_iter()
        .for_each(|place| clear(&mut map, place));
    let mut ways = Mask(vec![false; (SIZE * SIZE) as usize]);
    for (i, (from, to)) in PlaceId::ROADS.into_iter().enumerate() {
        carve_way(&mut map, i as u64, from, to, false, &mut ways);
    }
    for (i, (from, to)) in PlaceId::TRAILS.into_iter().enumerate() {
        carve_way(&mut map, 1000 + i as u64, from, to, true, &mut ways);
    }
    for place in PlaceId::ALL {
        if place.info().kind == PlaceKind::Farm {
            sow(&mut map, place, &ways);
        }
    }
    map.harden();
    grow_wilds(&mut map, &ways);
    for place in PlaceId::ALL {
        match place.info().kind {
            PlaceKind::City => wall_in(&mut map, place),
            _ => furnish(&mut map, place, &ways),
        }
    }
    map
}

fn clear(map: &mut AreaMap, place: PlaceId) {
    let info = place.info();
    let floor = match info.kind {
        PlaceKind::Barrow | PlaceKind::Lair | PlaceKind::Ruin | PlaceKind::Shrine => {
            Ground::Flagstone
        }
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
    let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    let length = dx.hypot(dy);
    let steps = (length * 3.0) as i32;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let sway = (fbm(map.seed ^ (0xD0AD + salt), t * length / 22.0, 0.5) - 0.5)
            * 60.0
            * (t * std::f32::consts::PI).sin();
        let x = (a.0 as f32 + dx * t - dy / length * sway).round() as i32;
        let y = (a.1 as f32 + dy * t + dx / length * sway).round() as i32;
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
    let mut clearings = Mask(vec![false; (SIZE * SIZE) as usize]);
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
    for y in 0..SIZE {
        for x in 0..SIZE {
            // Keeping ways clear is what makes every place reachable, and it lets attentive
            // travellers spot a trail as a gap between the trees.
            if clearings.has((x, y)) || ways.has((x, y)) {
                continue;
            }
            let roll = hash_unit(map.seed ^ 0x7EE5, x, y);
            // Cumulative chances: tree, boulder, and what glows or blooms there.
            use PropKind::*;
            let (tree, chances, light) = match map.ground(x, y) {
                Ground::Forest => (Pine, [0.17, 0.18, 0.188], FrostBloom),
                Ground::Grass => (Birch, [0.02, 0.026, 0.028], FrostBloom),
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
            map.place(kind, (x, y));
        }
    }
}

fn furnish(map: &mut AreaMap, place: PlaceId, ways: &Mask) {
    let info = place.info();
    // The buildings of a farm and the stone of a standing stone are the point of their places.
    // Anything else gives way to a road that happens to enter there.
    let stands = |kind: PropKind| {
        matches!(kind, PropKind::StandingStone | PropKind::CaveMouth)
            || (matches!(info.kind, PlaceKind::Farm | PlaceKind::Cabin) && kind.is_building())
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
        (TownHouse, (-8, 3)),
        (TownHouse, (-2, 3)),
        (TownHouse, (4, 3)),
        (TownHouse, (-8, -3)),
        (Tower, (-1, -3)),
        (TownHouse, (4, -3)),
        (Lamp, (-3, -10)),
        (Lamp, (3, -10)),
        (Lamp, (-12, 0)),
        (Lamp, (12, 0)),
        (Lamp, (0, 11)),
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
