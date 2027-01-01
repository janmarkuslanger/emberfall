//! Caves: six chambers in the rock, joined by winding tunnels.

use super::*;
use crate::noise::{fbm, hash_unit};

const SIZE: (i32, i32) = (70, 62);
/// Centres of the chambers, from the entrance to the deepest.
const CHAMBERS: [(i32, i32); 6] = [(34, 14), (34, 25), (17, 30), (53, 29), (21, 47), (48, 47)];
const RADII: [f32; 6] = [4.5, 5.0, 5.5, 5.5, 5.5, 6.5];
const TUNNELS: [(usize, usize); 6] = [(0, 1), (1, 2), (1, 3), (2, 4), (3, 5), (4, 5)];

/// The centre of a chamber. Every other cave is mirrored.
pub fn chamber(cave: PlaceId, number: usize) -> (i32, i32) {
    let (x, y) = CHAMBERS[number.min(CHAMBERS.len() - 1)];
    if (cave as usize).is_multiple_of(2) {
        (x, y)
    } else {
        (SIZE.0 - 1 - x, y)
    }
}

/// The tile just inside.
pub(super) fn entry(cave: PlaceId) -> (i32, i32) {
    let (x, y) = chamber(cave, 0);
    (x, y - 3)
}

/// The tile before the mouth of the cave, outdoors.
pub(super) fn mouth(cave: PlaceId) -> (i32, i32) {
    let (x, y) = cave.info().tile;
    (x, y + 1)
}

pub(super) fn generate(seed: u64, cave: PlaceId) -> AreaMap {
    let seed = seed ^ (cave as u64) << 32;
    let mut map = AreaMap::blank(seed, AreaId::Cave(cave), SIZE, Ground::Rock);
    for (number, radius) in RADII.into_iter().enumerate() {
        carve(&mut map, chamber(cave, number), radius);
    }
    let mut ways = vec![entry(cave)];
    for (from, to) in TUNNELS {
        let (a, b) = (chamber(cave, from), chamber(cave, to));
        let steps = distance(a, b) as i32 * 2;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let sway = (fbm(seed ^ (from * 7 + to) as u64, t * 4.0, 0.5) - 0.5)
                * 9.0
                * (t * std::f32::consts::PI).sin();
            let x = a.0 as f32 + (b.0 - a.0) as f32 * t;
            let y = a.1 as f32 + (b.1 - a.1) as f32 * t;
            let way = ((x + sway) as i32, (y + sway) as i32);
            carve(&mut map, way, 1.6);
            ways.push(way);
        }
    }
    map.harden();
    // The entrance and the tunnels stay clear, so nothing can block the way.
    let in_the_way = |tile| ways.iter().any(|way| distance(*way, tile) < 3.0);
    for (number, radius) in RADII.into_iter().enumerate() {
        let (cx, cy) = chamber(cave, number);
        let reach = radius as i32;
        for y in -reach..=reach {
            for x in -reach..=reach {
                let away = distance((0, 0), (x, y));
                let roll = hash_unit(seed ^ 0xCA7E, cx + x, cy + y);
                if away < radius - 1.6
                    || away > radius
                    || in_the_way((cx + x, cy + y))
                    || map.is_solid(cx + x, cy + y)
                {
                    continue;
                }
                if roll < 0.14 {
                    map.place(PropKind::GlowShroom, (cx + x, cy + y));
                } else if roll < 0.2 {
                    map.place(PropKind::Stalagmite, (cx + x, cy + y));
                }
            }
        }
    }
    map.portals.push(Portal {
        tile: entry(cave),
        to: AreaId::Outdoors,
        arrival: mouth(cave),
    });
    map
}

fn carve(map: &mut AreaMap, (cx, cy): (i32, i32), radius: f32) {
    let reach = radius.ceil() as i32;
    for y in -reach..=reach {
        for x in -reach..=reach {
            let ragged = hash_unit(map.seed ^ 0xCA5E, cx + x, cy + y) * 0.8;
            if distance((0, 0), (x, y)) <= radius - ragged * (radius > 2.0) as i32 as f32 {
                map.set_ground(cx + x, cy + y, Ground::CaveFloor);
            }
        }
    }
}
