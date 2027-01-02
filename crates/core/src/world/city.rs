//! The inside of cities: walled maps of their own, larger than they look from the road. What each of
//! them looks like is drawn in `city_plans`.

use super::city_plans::plan;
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
const RESIDENTS: usize = 60;
/// How many of them stand around in pairs and talk.
pub(super) const CHATTING: usize = 16;

pub(super) fn generate(seed: u64, city: PlaceId) -> AreaMap {
    let (ox, oy) = city.info().tile;
    let country = region_ground(seed, ox, oy);
    let mut map = AreaMap::blank(seed, AreaId::City(city), SIZE, country);
    let plan = plan(city);
    let sheet = plan.sheet(HALF);
    let at = |(x, y): (i32, i32)| (CENTRE.0 + x, CENTRE.1 + y);
    let offset = |x: i32, y: i32| (x - CENTRE.0, y - CENTRE.1);

    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let tile = offset(x, y);
            let ground = plan.ground_at(&sheet, tile);
            // A city by the sea is open to it, and the sea goes on behind the map.
            let sea = sheet.is_sea(tile).then_some(Ground::Water);
            if let Some(ground) = ground.or(sea) {
                map.set_ground(x, y, ground);
            }
        }
    }
    map.harden();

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
    for (trade, tile) in plan.stalls {
        let tile = at(*tile);
        map.place(PropKind::Stall, tile);
        let mut stall = Stall {
            trade: *trade,
            tile,
            keeper: None,
        };
        let stands_there =
            |person: &PersonId| person.area() == map.id && stall.is_manned_from(person.tile());
        stall.keeper = PersonId::ALL.into_iter().find(stands_there);
        map.stalls.push(stall);
    }
    for tile in plan.nooks {
        map.place(PropKind::Nook, at(*tile));
    }
    for y in -HALF.1..=HALF.1 {
        for x in -HALF.0..=HALF.0 {
            if let Some(kind) = plan.prop(sheet.mark((x, y)), (x, y)) {
                map.place(kind, at((x, y)));
            }
        }
    }
    plant_country(&mut map, country, |x, y| sheet.mark(offset(x, y)) == ' ');
    let (x, y) = at(plan.carters);
    map.horses = vec![(x + 2, y + 2), (x + 2, y), (x + 7, y + 1)];
    map.stables = Some(Stables {
        groom: (x + 5, y + 2),
        post: (x + 5, y),
    });

    // Strangers keep to the streets, where there is something to see.
    let is_street = |map: &AreaMap, tile| {
        matches!(sheet.mark(tile), '.' | ':' | '_')
            && map.is_free(at(tile))
            && map.stall_manned_from(at(tile)).is_none()
    };
    let mut rng = Rng::new(seed ^ ox as u64);
    while map.residents.len() < RESIDENTS {
        let (x, y) = (rng.range(-52.0, 52.0) as i32, rng.range(-40.0, 40.0) as i32);
        if !is_street(&map, (x, y)) {
            continue;
        }
        if map.residents.len() >= CHATTING {
            map.residents.push(at((x, y)));
        } else if is_street(&map, (x + 1, y)) {
            map.residents.extend([at((x, y)), at((x + 1, y))]);
        }
    }
    map
}

/// The number of a nook in the plan of a city.
pub(super) fn nook_at(city: PlaceId, (x, y): (i32, i32)) -> Option<usize> {
    let offset = (x - CENTRE.0, y - CENTRE.1);
    plan(city).nooks.iter().position(|nook| *nook == offset)
}

/// Woods outside the wall.
fn plant_country(map: &mut AreaMap, country: Ground, is_outside: impl Fn(i32, i32) -> bool) {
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
            // No tree leans on the wall.
            let mut around = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)));
            let is_outside = around.all(|(x, y)| is_outside(x, y));
            if is_outside && !map.is_solid(x, y) && hash_unit(map.seed ^ 0xC17, x, y) < density {
                map.place(tree, (x, y));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cities() -> impl Iterator<Item = (PlaceId, AreaMap)> {
        let cities = PlaceId::ALL.into_iter();
        let cities = cities.filter(|place| place.info().kind == PlaceKind::City);
        cities.map(|city| (city, generate(7, city)))
    }

    fn all_tiles() -> impl Iterator<Item = (i32, i32)> {
        (-HALF.1..=HALF.1).flat_map(|y| (-HALF.0..=HALF.0).map(move |x| (x, y)))
    }

    #[test]
    fn a_map_shows_what_the_lists_say_and_nothing_unknown() {
        for (city, _) in cities() {
            let plan = plan(city);
            let sheet = plan.sheet(HALF);
            let mut expected = HashMap::new();
            for (kind, tile) in plan.buildings {
                for tile in footprint(*kind, *tile) {
                    let taken = expected.insert(tile, '@');
                    assert_eq!(taken, None, "{city:?}: {kind:?} at {tile:?}");
                }
            }
            expected.extend(plan.stalls.iter().map(|(_, tile)| (*tile, '$')));
            expected.extend(plan.nooks.iter().map(|tile| (*tile, 'N')));
            for tile in all_tiles() {
                let mark = sheet.mark(tile);
                let listed = expected.get(&tile).copied();
                let is_listed = "@$N".contains(mark);
                assert_eq!(is_listed.then_some(mark), listed, "{city:?}: {tile:?}");
                let means_something =
                    plan.ground(mark).is_some() || plan.prop(mark, tile).is_some();
                let is_known = is_listed || means_something || " +".contains(mark);
                assert!(is_known, "{city:?}: nobody knows what {mark} means");
            }
        }
    }

    #[test]
    fn nothing_in_a_city_stands_in_anything_else() {
        for (city, map) in cities() {
            let mut taken = HashSet::new();
            let props = || map.props.iter().flatten();
            for prop in props() {
                for tile in footprint(prop.kind, prop.tile) {
                    assert!(taken.insert(tile), "{city:?}: {prop:?}");
                }
            }
            for portal in &map.portals {
                assert!(!taken.contains(&portal.tile), "{city:?}: {portal:?}");
            }
        }
    }

    /// Cities look different from what old saves remember. Whoever wakes up between two houses has
    /// to find the way out.
    #[test]
    fn there_is_a_way_to_the_gate_from_everywhere_inside_the_walls() {
        for (city, map) in cities() {
            let plan = plan(city);
            let sheet = plan.sheet(HALF);
            let mut seen = HashSet::new();
            let mut open = vec![GATE];
            while let Some((x, y)) = open.pop() {
                if !map.is_solid(x, y) && seen.insert((x, y)) {
                    open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
                }
            }
            for (x, y) in all_tiles().filter(|tile| sheet.mark(*tile) != ' ') {
                let tile = (CENTRE.0 + x, CENTRE.1 + y);
                let is_open = !map.is_solid(tile.0, tile.1);
                assert_eq!(is_open, seen.contains(&tile), "{city:?}: ({x}, {y})");
            }
            let outside = |(x, y): &(i32, i32)| sheet.mark((x - CENTRE.0, y - CENTRE.1)) == ' ';
            assert!(!seen.iter().any(outside), "{city:?} leaks");
        }
    }

    #[test]
    fn every_city_has_a_shape_of_its_own() {
        let cities: Vec<_> = cities().map(|(city, _)| city).collect();
        for (i, one) in cities.iter().enumerate() {
            for other in &cities[i + 1..] {
                let (a, b) = (plan(*one).sheet(HALF), plan(*other).sheet(HALF));
                let is_way = |mark| matches!(mark, '.' | ':' | '_' | '=' | '/');
                let (mut shared, mut either) = (0, 0);
                for tile in all_tiles() {
                    let (a, b) = (is_way(a.mark(tile)), is_way(b.mark(tile)));
                    shared += (a && b) as u32;
                    either += (a || b) as u32;
                }
                assert!(3 * shared < either, "{one:?} {other:?}: {shared}/{either}");
            }
        }
    }

    #[test]
    fn every_city_has_stables_with_room_for_horses_in_front_of_them() {
        for (city, map) in cities() {
            let building = BuildingId::find(city, PropKind::Stables).expect("stables");
            let Stables { groom, post } = map.stables.expect("somebody who sells horses");
            let (x, y) = building.doorstep();
            assert!((groom.0 - x).abs() <= 1 && groom.1 == y, "{city:?}");
            assert_eq!(map.horses.len(), crate::horse::Breed::ALL.len());
            for (x, y) in map.horses.iter().copied().chain([groom, post]) {
                assert!(!map.is_solid(x, y), "{city:?}: ({x}, {y})");
                assert!(map.path(GATE, (x, y)).is_some(), "{city:?}: ({x}, {y})");
            }
            let all = BuildingId::all_in(city).into_iter();
            let stables = all.filter(|(_, kind, _)| *kind == PropKind::Stables);
            assert_eq!(stables.count(), 1, "{city:?}");
        }
    }

    #[test]
    fn houses_come_in_many_shapes_and_do_not_stand_in_line() {
        for (city, _) in cities() {
            let plan = plan(city);
            let homes = || plan.buildings.iter().filter(|(kind, _)| kind.is_home());
            let shapes: HashSet<_> = homes().map(|(kind, _)| *kind).collect();
            assert!(shapes.len() >= 3, "{city:?}: {shapes:?}");
            for (kind, (x, y)) in homes() {
                let along = |x: i32| homes().find(|(_, tile)| *tile == (x, *y));
                let mut row = vec![*kind];
                let mut next = along(x + kind.footprint().0);
                while let Some((kind, (x, _))) = next {
                    row.push(*kind);
                    next = along(x + kind.footprint().0);
                }
                let is_dull = row.len() > 3 && row.iter().all(|other| other == kind);
                assert!(!is_dull, "{city:?}: {row:?} at ({x}, {y})");
            }
        }
    }

    #[test]
    fn every_stall_has_room_for_a_seller_and_for_customers() {
        for (city, map) in cities() {
            assert!(map.stalls.len() >= 9, "{city:?}");
            let trades = || map.stalls.iter().map(|stall| stall.trade);
            assert!(trades().any(|trade| trade == Trade::Pedlar), "{city:?}");
            let kinds: HashSet<_> = trades().collect();
            assert!(kinds.len() >= 8, "{city:?}: {kinds:?}");
            for stall in &map.stalls {
                let (x, y) = stall.tile;
                for x in [x, x + 1] {
                    assert!(!map.is_solid(x, y + 1), "{city:?}: {stall:?}");
                    assert!(!map.is_solid(x, y - 1), "{city:?}: {stall:?}");
                    assert!(!map.residents.contains(&(x, y + 1)), "{city:?}: {stall:?}");
                }
            }
        }
    }

    #[test]
    fn some_strangers_stand_together_and_talk() {
        for (city, map) in cities() {
            let pairs = (0..map.residents.len()).filter_map(|number| {
                let other = map.partner_of(number)?;
                assert_eq!(map.partner_of(other), Some(number));
                Some((map.residents[number], map.residents[other]))
            });
            let pairs: Vec<_> = pairs.collect();
            assert_eq!(pairs.len(), CHATTING);
            assert!(
                pairs.iter().all(|(a, b)| distance(*a, *b) == 1.0),
                "{city:?}"
            );
        }
    }

    #[test]
    fn whoever_sells_outside_under_their_own_name_has_a_stall() {
        use PersonId::*;
        for (person, trade) in [
            (Bram, Trade::Arms),
            (Elsbeth, Trade::Flowers),
            (Matthis, Trade::Bread),
            (Nerys, Trade::Potions),
            (Odo, Trade::Fish),
            (Halla, Trade::Cloth),
            (Tibbald, Trade::Honey),
            (Tegen, Trade::Peat),
            (Jamshid, Trade::Shoes),
            (Kaveh, Trade::Antiques),
            (Severin, Trade::Lutes),
        ] {
            let map = AreaMap::generate(7, person.area());
            let own = |stall: &&Stall| stall.keeper == Some(person);
            let stall = map.stalls.iter().find(own);
            assert_eq!(stall.map(|stall| stall.trade), Some(trade), "{person:?}");
        }
    }

    /// Saves and quests know houses by their number.
    #[test]
    fn important_buildings_have_kept_their_numbers() {
        use PropKind::*;
        for (city, number, kind) in [
            (PlaceId::Aldermark, 0, GreatHall),
            (PlaceId::Aldermark, 106, GuildHall),
            (PlaceId::Saltmere, 66, GuildHall),
            (PlaceId::Frosthold, 97, GuildHall),
            (PlaceId::Qaresh, 98, GuildHall),
            (PlaceId::Ironmoor, 91, GuildHall),
            (PlaceId::Highspire, 92, Tower),
            (PlaceId::Elarion, 76, Tower),
            (PlaceId::Greywater, 69, Warehouse),
        ] {
            let building = BuildingId {
                place: city,
                number,
            };
            assert_eq!(building.kind(), kind, "{city:?} {number}");
        }
    }
}
