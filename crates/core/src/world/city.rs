//! The inside of cities: walled maps of their own, larger than they look from the road.

use super::climate::region_ground;
use super::*;
use crate::noise::{Rng, hash_unit};

/// Tiles from the centre to the city wall.
const HALF: (i32, i32) = (35, 27);
/// Country seen over the wall. Wide enough that the edge of the map never comes into view.
const MARGIN: i32 = 16;
const SIZE: (i32, i32) = (2 * (HALF.0 + MARGIN) + 1, 2 * (HALF.1 + MARGIN) + 1);
/// The market square.
pub(super) const CENTRE: (i32, i32) = (HALF.0 + MARGIN, HALF.1 + MARGIN);
/// Just inside the city gate.
pub(super) const GATE: (i32, i32) = (CENTRE.0, CENTRE.1 - HALF.1 + 1);
const RESIDENTS: usize = 16;

type Spot = (PropKind, (i32, i32));
/// Ground other than cobbles: west, south, east and north edge.
type Patch = (Ground, (i32, i32, i32, i32));

/// Offsets count from the market square.
pub(super) struct Plan {
    pub buildings: &'static [Spot],
    props: &'static [Spot],
    patches: &'static [Patch],
}

pub(super) fn plan(city: PlaceId) -> Plan {
    use PropKind::*;
    match city {
        // A river harbour in the east, with warehouses along the quay.
        PlaceId::Saltmere => Plan {
            buildings: &[
                (GreatHall, (-20, 18)),
                (TownHouse, (-31, 18)),
                (TownHouse, (-8, 18)),
                (TownHouse, (-1, 18)),
                (TownHouse, (6, 18)),
                (Tower, (15, 18)),
                (Temple, (-31, 8)),
                (TownHouse, (-22, 9)),
                (TownHouse, (-15, 9)),
                (Shop, (6, 9)),
                (Warehouse, (13, 9)),
                (Tavern, (12, 0)),
                (Smithy, (-18, 0)),
                (Shop, (-26, 0)),
                (TownHouse, (-33, 0)),
                (Warehouse, (13, -10)),
                (TownHouse, (5, -10)),
                (Barracks, (-16, -10)),
                (TownHouse, (-24, -10)),
                (TownHouse, (-32, -10)),
                (Warehouse, (13, -20)),
                (TownHouse, (5, -20)),
                (TownHouse, (-9, -20)),
                (TownHouse, (-16, -20)),
                (TownHouse, (-24, -20)),
                (TownHouse, (-32, -20)),
            ],
            props: &[
                (Stall, (-6, 2)),
                (Stall, (4, 2)),
                (Stall, (-6, -3)),
                (Stall, (4, -3)),
                (Well, (-1, 5)),
                (Crate, (20, 5)),
                (Crate, (21, 5)),
                (Barrel, (20, 6)),
                (Crate, (20, -5)),
                (Barrel, (21, -5)),
                (Barrel, (21, -6)),
                (Crate, (20, -15)),
                (Barrel, (20, 14)),
                (Birch, (-4, 13)),
                (Birch, (2, 13)),
            ],
            patches: &[
                (Ground::Flagstone, (-2, -26, 2, -7)),
                (Ground::Flagstone, (-9, -6, 9, 7)),
                (Ground::Water, (24, -26, 34, 26)),
                (Ground::Bridge, (24, 2, 31, 3)),
                (Ground::Bridge, (24, -13, 31, -12)),
                (Ground::Bridge, (24, 16, 29, 17)),
            ],
        },
        // The thane's hall looks down on a fortress town.
        PlaceId::Frosthold => Plan {
            buildings: &[
                (GreatHall, (-4, 17)),
                (Barracks, (-16, 17)),
                (Barracks, (9, 17)),
                (TownHouse, (-24, 18)),
                (TownHouse, (-32, 18)),
                (TownHouse, (20, 18)),
                (TownHouse, (28, 18)),
                (Temple, (-31, 7)),
                (TownHouse, (-22, 8)),
                (Smithy, (-16, 1)),
                (Tavern, (13, 7)),
                (TownHouse, (22, 8)),
                (TownHouse, (29, 8)),
                (Shop, (13, -2)),
                (TownHouse, (21, -2)),
                (TownHouse, (29, -2)),
                (TownHouse, (-24, -2)),
                (TownHouse, (-32, -2)),
                (Warehouse, (-15, -11)),
                (TownHouse, (-24, -11)),
                (TownHouse, (-32, -11)),
                (TownHouse, (6, -11)),
                (TownHouse, (14, -11)),
                (Tower, (22, -11)),
                (TownHouse, (28, -11)),
                (TownHouse, (-31, -21)),
                (TownHouse, (-22, -21)),
                (TownHouse, (-13, -21)),
                (TownHouse, (8, -21)),
                (TownHouse, (17, -21)),
                (TownHouse, (26, -21)),
            ],
            props: &[
                (Stall, (-7, 3)),
                (Stall, (5, 3)),
                (Stall, (-7, -3)),
                (Well, (5, -3)),
                (Campfire, (0, 0)),
                (Column, (-6, 14)),
                (Column, (6, 14)),
                (Column, (-6, 10)),
                (Column, (6, 10)),
                (SnowyPine, (-33, 13)),
                (SnowyPine, (-29, 14)),
                (SnowyPine, (33, 13)),
                (SnowyPine, (28, 14)),
                (Crate, (-8, -12)),
                (Barrel, (-8, -11)),
            ],
            patches: &[
                (Ground::Flagstone, (-2, -26, 2, 16)),
                (Ground::Flagstone, (-9, -6, 9, 7)),
                (Ground::Snow, (-34, 12, -18, 15)),
                (Ground::Snow, (18, 12, 34, 15)),
            ],
        },
        // The capital: a market, a noble quarter in the north and narrow rows in the south.
        _ => Plan {
            buildings: &[
                (GreatHall, (-4, 18)),
                (TownHouse, (-12, 18)),
                (TownHouse, (-19, 18)),
                (TownHouse, (-27, 18)),
                (TownHouse, (9, 18)),
                (TownHouse, (17, 18)),
                (TownHouse, (27, 18)),
                (Temple, (-18, 8)),
                (TownHouse, (-26, 9)),
                (TownHouse, (-33, 9)),
                (Tower, (13, 9)),
                (TownHouse, (20, 9)),
                (TownHouse, (28, 9)),
                (Tavern, (12, 0)),
                (Shop, (21, 0)),
                (TownHouse, (29, 0)),
                (Smithy, (-17, 0)),
                (Shop, (-25, 0)),
                (TownHouse, (-33, 0)),
                (Barracks, (-17, -10)),
                (TownHouse, (-25, -10)),
                (TownHouse, (-33, -10)),
                (TownHouse, (-8, -11)),
                (TownHouse, (5, -11)),
                (TownHouse, (12, -11)),
                (TownHouse, (20, -11)),
                (TownHouse, (28, -11)),
                (TownHouse, (-31, -20)),
                (TownHouse, (-24, -20)),
                (TownHouse, (-17, -20)),
                (TownHouse, (-9, -20)),
                (TownHouse, (6, -20)),
                (TownHouse, (13, -20)),
                (Warehouse, (20, -20)),
                (TownHouse, (29, -20)),
            ],
            props: &[
                (Stall, (-7, 3)),
                (Stall, (5, 3)),
                (Stall, (-7, -3)),
                (Stall, (5, -3)),
                (Well, (0, 4)),
                (Birch, (-32, 15)),
                (Birch, (-27, 14)),
                (Birch, (-22, 15)),
                (Birch, (21, 15)),
                (Birch, (26, 14)),
                (Birch, (32, 15)),
                (Column, (-6, 14)),
                (Column, (6, 14)),
                (Crate, (27, -20)),
                (Barrel, (27, -19)),
                (Barrel, (19, 0)),
                (Crate, (-11, 0)),
            ],
            patches: &[
                (Ground::Flagstone, (-2, -26, 2, 17)),
                (Ground::Flagstone, (-9, -6, 9, 7)),
                (Ground::Grass, (-34, 14, -18, 16)),
                (Ground::Grass, (18, 14, 34, 16)),
            ],
        },
    }
}

pub(super) fn generate(seed: u64, city: PlaceId) -> AreaMap {
    let (ox, oy) = city.info().tile;
    let country = region_ground(seed, ox, oy);
    let mut map = AreaMap::blank(seed, AreaId::City(city), SIZE, country);
    let plan = plan(city);
    let at = |(x, y): (i32, i32)| (CENTRE.0 + x, CENTRE.1 + y);

    let cobbles = (Ground::Cobble, (-HALF.0, -HALF.1, HALF.0, HALF.1));
    for (ground, (west, south, east, north)) in [cobbles].iter().chain(plan.patches) {
        for y in *south..=*north {
            for x in *west..=*east {
                let (x, y) = at((x, y));
                map.set_ground(x, y, *ground);
            }
        }
    }
    map.harden();

    for y in -HALF.1..=HALF.1 {
        for x in -HALF.0..=HALF.0 {
            let on_wall = x.abs() == HALF.0 || y.abs() == HALF.1;
            let in_gate = y == -HALF.1 && x.abs() <= 1;
            if on_wall && !in_gate {
                map.place(PropKind::Wall, at((x, y)));
            }
        }
    }
    map.place(PropKind::Gate, at((-1, -HALF.1)));
    map.portals.push(Portal {
        tile: GATE,
        to: AreaId::Outdoors,
        arrival: outdoors::approach(city),
    });
    for (building, kind, tile) in BuildingId::all_in(city) {
        map.place(kind, tile);
        map.portals.push(building.front_door());
    }
    for (kind, tile) in plan.props {
        map.place(*kind, at(*tile));
    }
    light_streets(&mut map);
    plant_country(&mut map, country);

    let mut rng = Rng::new(seed ^ ox as u64);
    while map.residents.len() < RESIDENTS {
        let (x, y) = (rng.range(-30.0, 22.0) as i32, rng.range(-24.0, 24.0) as i32);
        if map.is_free(at((x, y))) {
            map.residents.push(at((x, y)));
        }
    }
    map
}

/// Lamps stand at regular distances wherever there is room.
fn light_streets(map: &mut AreaMap) {
    for y in (-24..=24).step_by(8) {
        for x in (-32..=32).step_by(9) {
            let tile = (CENTRE.0 + x, CENTRE.1 + y);
            let alone = (-1..=1).all(|dx| map.is_free((tile.0 + dx, tile.1)))
                && map.is_free((tile.0, tile.1 - 1))
                && map.is_free((tile.0, tile.1 + 1));
            if alone {
                map.place(PropKind::Lamp, tile);
            }
        }
    }
}

/// Woods outside the wall.
fn plant_country(map: &mut AreaMap, country: Ground) {
    let tree = if country == Ground::Snow {
        PropKind::SnowyPine
    } else {
        PropKind::Pine
    };
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let outside = (x - CENTRE.0).abs() > HALF.0 + 1 || (y - CENTRE.1).abs() > HALF.1 + 1;
            if outside && hash_unit(map.seed ^ 0xC17, x, y) < 0.16 {
                map.place(tree, (x, y));
            }
        }
    }
}
