//! The inside of cities: walled maps of their own, larger than they look from the road.

use super::climate::region_ground;
use super::*;
use crate::noise::{Rng, hash_unit};

/// Tiles from the centre to the city wall.
const HALF: (i32, i32) = (56, 44);
/// Country seen over the wall. Wide enough that the edge of the map never comes into view.
const MARGIN: i32 = 16;
const SIZE: (i32, i32) = (2 * (HALF.0 + MARGIN) + 1, 2 * (HALF.1 + MARGIN) + 1);
/// The market square.
pub(super) const CENTRE: (i32, i32) = (HALF.0 + MARGIN, HALF.1 + MARGIN);
/// Just inside the city gate.
pub(super) const GATE: (i32, i32) = (CENTRE.0, CENTRE.1 - HALF.1 + 1);
const RESIDENTS: usize = 44;

type Spot = (PropKind, (i32, i32));
/// Ground other than cobbles: west, south, east and north edge.
type Patch = (Ground, (i32, i32, i32, i32));

/// Offsets count from the market square.
pub(super) struct Plan {
    pub buildings: &'static [Spot],
    pub props: &'static [Spot],
    pub patches: &'static [Patch],
}

pub(super) fn plan(city: PlaceId) -> Plan {
    match city {
        PlaceId::Saltmere => city_plans::SALTMERE,
        PlaceId::Frosthold => city_plans::FROSTHOLD,
        PlaceId::Elarion => city_plans::ELARION,
        PlaceId::Greywater => city_plans::GREYWATER,
        PlaceId::Qaresh => city_plans::QARESH,
        PlaceId::Ironmoor => city_plans::IRONMOOR,
        PlaceId::Highspire => city_plans::HIGHSPIRE,
        _ => city_plans::ALDERMARK,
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
        let (x, y) = (rng.range(-52.0, 52.0) as i32, rng.range(-40.0, 40.0) as i32);
        // Not on the quay or a boardwalk, where there is no room to stroll.
        if map.is_free(at((x, y))) && map.ground(at((x, y)).0, at((x, y)).1) != Ground::Bridge {
            map.residents.push(at((x, y)));
        }
    }
    map
}

/// Lamps stand at regular distances wherever there is room.
fn light_streets(map: &mut AreaMap) {
    for y in (-40..=40).step_by(8) {
        for x in (-50..=50).step_by(10) {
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
    let (tree, density) = match country {
        Ground::Snow => (PropKind::SnowyPine, 0.16),
        Ground::Scree => (PropKind::SnowyPine, 0.08),
        Ground::Amber => (PropKind::AmberTree, 0.16),
        Ground::Mire => (PropKind::DeadTree, 0.1),
        Ground::Dune => (PropKind::Cactus, 0.03),
        Ground::Steppe => (PropKind::Birch, 0.02),
        _ => (PropKind::Pine, 0.16),
    };
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let outside = (x - CENTRE.0).abs() > HALF.0 + 1 || (y - CENTRE.1).abs() > HALF.1 + 1;
            if outside && !map.is_solid(x, y) && hash_unit(map.seed ^ 0xC17, x, y) < density {
                map.place(tree, (x, y));
            }
        }
    }
}
