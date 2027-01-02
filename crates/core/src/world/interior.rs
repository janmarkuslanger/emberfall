//! Rooms behind doors, drawn as plans with north at the top.
//!
//! `#` wall, `.` floor, `D` door, `i` the door of a cell. Furniture that covers several tiles is
//! marked at its south-west corner.

use super::*;
use crate::guild::GuildId;

/// Darkness around the room. Wide enough that the edge of the map never comes into view.
const MARGIN: i32 = 2;

type Plan = &'static [&'static str];

const HOMES: [Plan; 3] = [
    &[
        "##########",
        "#H..S.b..#",
        "#........#",
        "#B.....B.#",
        "#.R......#",
        "#......S.#",
        "#.t.T.t..#",
        "#x......b#",
        "####D#####",
    ],
    &[
        "############",
        "#..S..H..S.#",
        "#B.........#",
        "#....R....B#",
        "#..........#",
        "#.tT.t..C.x#",
        "#b......C.b#",
        "######D#####",
    ],
    &[
        "#########",
        "#S.H..S.#",
        "#.......#",
        "#B.....B#",
        "#..R....#",
        "#.tT.t..#",
        "#b......#",
        "####D####",
    ],
];

fn plan(building: BuildingId) -> Plan {
    match building.kind() {
        PropKind::Barn => &[
            "##############",
            "#hh..hh..hhhh#",
            "#h..........h#",
            "#............#",
            "#h..x....b..h#",
            "#hh.xx...bb.h#",
            "#............#",
            "#h..........h#",
            "######D#######",
        ],
        PropKind::Stables => &[
            "################",
            "#hh.#hh.#hh.#xx#",
            "#h..#h..#h..#.x#",
            "#...#...#...#..#",
            "#..............#",
            "#..............#",
            "#b...........hh#",
            "#bx..........hh#",
            "#######D########",
        ],
        PropKind::Shop => &[
            "##############",
            "#S.S.S..S.S.S#",
            "#............#",
            "#............#",
            "#..CCCCCCCC..#",
            "#............#",
            "#x..........S#",
            "#xx.b....R..S#",
            "#x.bb........#",
            "######D#######",
        ],
        PropKind::Smithy => &[
            "#############",
            "#W.F..F..W.W#",
            "#...........#",
            "#..A...A....#",
            "#..........b#",
            "#.CCCC.....b#",
            "#...........#",
            "#x.......W.W#",
            "#xx.........#",
            "######D######",
        ],
        PropKind::Tavern => &[
            "##################",
            "#b.b.S.S.b.H..S.b#",
            "#................#",
            "#CCCCCC..........#",
            "#..........tT.t..#",
            "#................#",
            "#.tT.t...........#",
            "#..........tT.t..#",
            "#................#",
            "#.tT.t...........#",
            "#..........tT.t..#",
            "#L..............L#",
            "########D#########",
        ],
        PropKind::Barracks => &[
            "######################",
            "#W.W.W..H..W.W.#######",
            "#..............##...b#",
            "#B.B.B....B.B.B##k...#",
            "#..............##....#",
            "#..............##IiII#",
            "#B.B.B....B.B.B#.....#",
            "#....................#",
            "#.....tT.t.....#.....#",
            "#x............b#x...x#",
            "#######D##############",
        ],
        PropKind::Temple => &[
            "###############",
            "#L.P...A...P.L#",
            "#.............#",
            "#......R......#",
            "#..P.......P..#",
            "#.............#",
            "#..ttt...ttt..#",
            "#.............#",
            "#..ttt...ttt..#",
            "#.............#",
            "#..ttt...ttt..#",
            "#L...........L#",
            "#######D#######",
        ],
        PropKind::Tower => &[
            "###########",
            "#S.S.L.S.S#",
            "#S.......S#",
            "#.........#",
            "#...R.....#",
            "#S.......S#",
            "#..T......#",
            "#L.......L#",
            "#####D#####",
        ],
        PropKind::Warehouse => &[
            "################",
            "#xxx.xxx..xx.bb#",
            "#xx..xx...xx.bb#",
            "#..............#",
            "#xx..bb...xxx..#",
            "#xx..bb...xxx..#",
            "#..............#",
            "#bb........CC..#",
            "#bb..........x.#",
            "#######D########",
        ],
        PropKind::GreatHall => &[
            "#####################",
            "#L.P..W...O...W..P.L#",
            "#...................#",
            "#........R..........#",
            "#..P.............P..#",
            "#...................#",
            "#...tT.T.t.tT.T.t...#",
            "#...................#",
            "#H.P.............PH.#",
            "#...................#",
            "#...tT.T.t.tT.T.t...#",
            "#...................#",
            "#L.P.............P.L#",
            "#...................#",
            "##########D##########",
        ],
        PropKind::GuildHall => match GuildId::in_hall(building) {
            Some(GuildId::Mages) | None => &[
                "###################",
                "#S.S.S.L.O.L.S.S.S#",
                "#.................#",
                "#.................#",
                "#B......R........B#",
                "#.................#",
                "#B.P...........P.B#",
                "#.................#",
                "#....tT.T.T.t.....#",
                "#.................#",
                "#L...............L#",
                "#S.............S.S#",
                "#########D#########",
            ],
            Some(GuildId::Hunters) => &[
                "###################",
                "#W.W.H...O...H.W.W#",
                "#.................#",
                "#.................#",
                "#B......R........B#",
                "#.................#",
                "#B.P...........P.B#",
                "#.................#",
                "#....tT.T.T.t.....#",
                "#.................#",
                "#b...............x#",
                "#bb.............xx#",
                "#########D#########",
            ],
            Some(GuildId::Thieves) => &[
                "###################",
                "#xx.S.L..O..L.S.xx#",
                "#x...............x#",
                "#.................#",
                "#B......R........B#",
                "#.................#",
                "#B.P...........P.B#",
                "#.................#",
                "#....tT.T.T.t.....#",
                "#.................#",
                "#x..............bb#",
                "#xx...CC.......bbb#",
                "#########D#########",
            ],
            Some(GuildId::Mercenaries) => &[
                "###################",
                "#W.W.W.L.O.L.W.W.W#",
                "#.................#",
                "#.................#",
                "#B......R........B#",
                "#.................#",
                "#B.P...........P.B#",
                "#.................#",
                "#....tT.T.T.t.....#",
                "#.................#",
                "#W...............b#",
                "#W..............bb#",
                "#########D#########",
            ],
            Some(GuildId::Wayfinders) => &[
                "###################",
                "#S.S.S.L.O.L.S.S.S#",
                "#.................#",
                "#.................#",
                "#B......R........B#",
                "#.................#",
                "#B.P...........P.B#",
                "#.................#",
                "#....tT.T.T.t.....#",
                "#.................#",
                "#x...............S#",
                "#xx..............S#",
                "#########D#########",
            ],
        },
        _ => HOMES[building.number % HOMES.len()],
    }
}

fn furniture(mark: char) -> Option<PropKind> {
    Some(match mark {
        'H' => PropKind::Hearth,
        'S' => PropKind::Shelf,
        'B' => PropKind::Bed,
        'T' => PropKind::Table,
        't' => PropKind::Stool,
        'C' => PropKind::Counter,
        'A' => PropKind::Anvil,
        'F' => PropKind::Forge,
        'W' => PropKind::WeaponRack,
        'L' => PropKind::Candles,
        'R' => PropKind::Rug,
        'O' => PropKind::Throne,
        'P' => PropKind::Column,
        'b' => PropKind::Barrel,
        'x' => PropKind::Crate,
        'h' => PropKind::Haystack,
        'I' | 'i' => PropKind::Bars,
        // The bed of a prisoner, where nobody else wants to sleep.
        'k' => PropKind::Bed,
        _ => return None,
    })
}

/// Marks of a plan with their tiles on the map.
fn marks(plan: Plan) -> impl Iterator<Item = (char, (i32, i32))> {
    plan.iter().rev().enumerate().flat_map(|(y, row)| {
        row.chars()
            .enumerate()
            .map(move |(x, mark)| (mark, (MARGIN + x as i32, MARGIN + y as i32)))
    })
}

/// The tile just inside the door.
pub fn entry(building: BuildingId) -> (i32, i32) {
    marks(plan(building))
        .find(|(mark, _)| *mark == 'D')
        .map_or((MARGIN + 1, MARGIN + 1), |(_, (x, y))| (x, y + 1))
}

/// The barred door of the cell in a building, if it has one. The cell is to the north of it.
pub fn cell_door(building: BuildingId) -> Option<(i32, i32)> {
    let mut marks = marks(plan(building));
    marks.find(|(mark, _)| *mark == 'i').map(|(_, tile)| tile)
}

/// The tiles of the beds in a building.
pub fn beds(building: BuildingId) -> Vec<(i32, i32)> {
    let beds = marks(plan(building)).filter(|(mark, _)| *mark == 'B');
    beds.map(|(_, tile)| tile).collect()
}

/// Where people can sleep on the floor of a building. Everybody takes two tiles there.
pub fn floor_space(building: BuildingId) -> Vec<(i32, i32)> {
    let plan = plan(building);
    let (_, door) = entry(building);
    let taken: HashSet<_> = marks(plan)
        .filter_map(|(mark, tile)| Some(footprint(furniture(mark)?, tile)))
        .flatten()
        .collect();
    marks(plan)
        .filter(|(mark, (x, y))| *mark == '.' && y % 2 == 0 && x % 3 == 0)
        .map(|(_, tile)| tile)
        // Nobody lies in front of the door, or behind something.
        .filter(|(_, y)| *y > door + 1)
        .filter(|(x, y)| {
            let mut around = [(0, 0), (1, 0), (0, -1), (1, -1)].into_iter();
            around.all(|(dx, dy)| !taken.contains(&(x + dx, y + dy)))
        })
        .collect()
}

pub(super) fn generate(seed: u64, building: BuildingId) -> AreaMap {
    let plan = plan(building);
    let size = (
        plan[0].len() as i32 + 2 * MARGIN,
        plan.len() as i32 + 2 * MARGIN,
    );
    let mut map = AreaMap::blank(seed, AreaId::Interior(building), size, Ground::Void);
    let floor = match building.kind() {
        PropKind::Temple | PropKind::Tower | PropKind::GreatHall | PropKind::Smithy => {
            Ground::Flagstone
        }
        _ => Ground::Planks,
    };
    for (mark, (x, y)) in marks(plan) {
        let wall = matches!(mark, '#' | 'D');
        map.set_ground(x, y, if wall { Ground::InnerWall } else { floor });
    }
    map.harden();
    for (mark, tile) in marks(plan) {
        // The altar of a temple uses the mark of an anvil.
        let kind = match (mark, building.kind()) {
            ('A', PropKind::Temple) => Some(PropKind::StandingStone),
            _ => furniture(mark),
        };
        if let Some(kind) = kind {
            map.place(kind, tile);
        }
    }
    let way_out = building.way_out();
    map.place(PropKind::Doormat, way_out.tile);
    map.portals.push(way_out);
    // Some homes are empty during the day; halls and taverns never are.
    let guests: &[(i32, i32)] = match building.kind() {
        PropKind::Tavern => &[(-3, 2), (2, 4), (-1, 6)],
        PropKind::GreatHall => &[(-2, 6), (3, 2)],
        PropKind::Barracks | PropKind::Temple => &[(-3, 2), (3, 3)],
        PropKind::GuildHall => &[(-3, 1), (4, 1)],
        PropKind::Shop | PropKind::Smithy | PropKind::Warehouse => &[(2, 1)],
        home if home.is_home() && building.number % 3 != 1 => &[(1, 1)],
        _ => &[],
    };
    for (x, y) in guests {
        let tile = (way_out.tile.0 + x, way_out.tile.1 + y);
        if map.is_free(tile) {
            map.residents.push(tile);
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_are_closed_rectangles_with_one_door() {
        for place in PlaceId::ALL {
            for (building, kind, _) in BuildingId::all_in(place) {
                let plan = plan(building);
                let width = plan[0].len();
                assert!(plan.iter().all(|row| row.len() == width), "{kind:?}");
                let doors = marks(plan).filter(|(mark, _)| *mark == 'D').count();
                assert_eq!(doors, 1, "{kind:?}");
                let closed = |row: &str| row.starts_with('#') && row.ends_with('#');
                assert!(plan.iter().all(|row| closed(row)), "{kind:?}");
                let (top, bottom) = (plan[0], plan[plan.len() - 1]);
                assert!(top.chars().all(|c| c == '#'), "{kind:?}");
                assert!(bottom.chars().all(|c| matches!(c, '#' | 'D')), "{kind:?}");
            }
        }
    }

    #[test]
    fn furniture_stays_inside_the_room_and_apart() {
        for place in PlaceId::ALL {
            for (building, kind, _) in BuildingId::all_in(place) {
                let map = AreaMap::generate(1, AreaId::Interior(building));
                let mut taken = HashSet::new();
                for prop in map.props.iter().flatten().filter(|p| p.kind.is_solid()) {
                    for tile in footprint(prop.kind, prop.tile) {
                        assert!(!map.ground(tile.0, tile.1).is_solid(), "{kind:?} {prop:?}");
                        assert!(taken.insert(tile), "{kind:?} {prop:?} overlaps");
                    }
                }
            }
        }
    }
}
