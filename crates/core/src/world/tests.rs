use super::*;

const SEEDS: [u64; 6] = [0, 1, 7, 42, 1234, u64::MAX];

fn outdoors(seed: u64) -> AreaMap {
    AreaMap::generate(seed, AreaId::Outdoors)
}

fn reachable(map: &AreaMap, start: (i32, i32)) -> Vec<bool> {
    let mut seen = vec![false; map.ground.len()];
    spread(map, start, &mut seen);
    seen
}

/// Adds everything that can be reached on foot from a tile.
fn spread(map: &AreaMap, start: (i32, i32), seen: &mut [bool]) {
    let mut open = vec![start];
    while let Some((x, y)) = open.pop() {
        let Some(i) = map.index(x, y) else { continue };
        if seen[i] || map.is_solid(x, y) {
            continue;
        }
        seen[i] = true;
        open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
}

/// Everything that can be reached on foot, and by stepping ashore from the boats moored there.
fn reachable_by_boat(map: &AreaMap, start: (i32, i32)) -> Vec<bool> {
    let mut seen = reachable(map, start);
    // Most harbours lie by the same sea.
    let mut afloat = vec![false; map.ground.len()];
    for harbour in &HARBOURS {
        let (x, y) = harbour.mooring();
        let id = (map.seed, harbour.place);
        let centre = tile_centre((x, y));
        assert!(
            map.floats(centre.0, centre.1),
            "{id:?}: the boat is aground"
        );
        let (px, py) = (x, y + 1);
        assert!(
            seen[map.index(px, py).unwrap()],
            "{id:?}: the pier is cut off"
        );
        let mut open = vec![(x, y)];
        while let Some((x, y)) = open.pop() {
            let (cx, cy) = tile_centre((x, y));
            let Some(i) = map.index(x, y) else { continue };
            if afloat[i] || !map.floats(cx, cy) {
                continue;
            }
            afloat[i] = true;
            open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            let Some(shore) = map.shore_near((cx, cy)) else {
                continue;
            };
            let (x, y) = tile_at(shore.0, shore.1);
            if !seen[map.index(x, y).unwrap()] {
                spread(map, (x, y), &mut seen);
            }
        }
    }
    seen
}

fn is_overseas(tile: (i32, i32)) -> bool {
    Shore::of(tile) != Shore::Mainland
}

fn assert_connected(map: &AreaMap, start: (i32, i32)) {
    let seen = reachable(map, start);
    let has = |tile: (i32, i32)| map.index(tile.0, tile.1).is_some_and(|i| seen[i]);
    let (seed, id) = (map.seed, map.id);
    let is_outdoors = id == AreaId::Outdoors;
    for tile in points_of_interest(id) {
        if is_outdoors && is_overseas(tile) {
            continue;
        }
        assert!(has(tile), "seed {seed}, {id:?}: {tile:?} is cut off");
    }
    for portal in &map.portals {
        if is_outdoors && is_overseas(portal.tile) {
            continue;
        }
        assert!(
            has(portal.tile),
            "seed {seed}, {id:?}: {portal:?} is cut off"
        );
    }
    for tile in map.residents.iter().chain(&map.horses) {
        assert!(!map.is_solid(tile.0, tile.1), "{id:?}: {tile:?} is taken");
    }
}

#[test]
fn everything_outdoors_can_be_reached_on_foot() {
    for seed in SEEDS.into_iter().chain(100..110) {
        let map = outdoors(seed);
        let start = PlaceId::Hearthvale.info().tile;
        assert_connected(&map, start);
        let seen = reachable(&map, start);
        let blooms = map.props.iter().flatten().filter(|prop| {
            prop.kind == PropKind::FrostBloom
                && map.index(prop.tile.0, prop.tile.1).is_some_and(|i| seen[i])
        });
        assert!(blooms.count() > 200, "seed {seed}: too few frost blooms");
        let all = || map.props.iter().flatten();
        let apples = all().filter(|prop| prop.kind == PropKind::AppleTree);
        let farms = PlaceId::ALL.map(PlaceId::info).into_iter();
        let farms = farms.filter(|place| place.kind == PlaceKind::Farm).count();
        assert!(apples.count() > 3 * farms, "seed {seed}: too few apples");
        assert_eq!(map.horses.len(), 2 * farms, "seed {seed}");
        // People have to go home somewhere, so no house may be missing.
        for (building, ..) in PlaceId::ALL.into_iter().flat_map(BuildingId::all_in) {
            let id = AreaId::Interior(building);
            let is_there = map.portals.iter().any(|portal| portal.to == id);
            let is_in_a_city = building.surroundings() != AreaId::Outdoors;
            assert!(is_there || is_in_a_city, "seed {seed}: no {building:?}");
        }
    }
}

#[test]
fn what_lies_overseas_can_be_reached_by_boat_and_only_by_boat() {
    for seed in SEEDS {
        let map = outdoors(seed);
        let start = PlaceId::Hearthvale.info().tile;
        let (walked, sailed) = (reachable(&map, start), reachable_by_boat(&map, start));
        let points = points_of_interest(AreaId::Outdoors);
        let doors = map.portals.iter().map(|portal| portal.tile);
        let overseas = points.into_iter().chain(doors).filter(|t| is_overseas(*t));
        let mut count = 0;
        for (x, y) in overseas {
            let i = map.index(x, y).unwrap();
            assert!(!walked[i], "seed {seed}: one can walk to {x}, {y}");
            assert!(sailed[i], "seed {seed}: no boat gets to {x}, {y}");
            count += 1;
        }
        assert!(count > 160, "seed {seed}: only {count}");
    }
}

#[test]
fn every_island_is_worth_the_journey() {
    for island in &ISLANDS {
        let places: Vec<_> = island.places().collect();
        assert!(Harbour::of(island.harbour).is_some());
        let caves = places.iter().filter(|p| p.info().kind == PlaceKind::Cave);
        assert_eq!(caves.count(), 1, "{places:?}");
        let chests = places.iter().filter(|p| p.treasure().is_some());
        assert!(chests.count() >= 2, "{places:?}");
    }
    let places = ISLANDS.iter().flat_map(Island::places);
    assert_eq!(places.count(), 17);
    for seed in SEEDS {
        let map = outdoors(seed);
        let tiles = |island: &Island| {
            let (cx, cy) = island.middle();
            let around = (-130..=130).flat_map(|y| (-130..=130).map(move |x| (x, y)));
            let around = around.map(|(x, y)| (cx + x, cy + y));
            around
                .filter(|tile| Island::at(*tile).is_some())
                .filter(|(x, y)| map.ground(*x, *y) != Ground::Water)
                .count()
        };
        for island in &ISLANDS {
            let wanted = if island.harbour == PlaceId::SaltmereQuay {
                5_000
            } else {
                18_000
            };
            let size = tiles(island);
            assert!(size > wanted, "seed {seed}: only {size} tiles of land");
        }
    }
}

#[test]
fn the_map_gives_no_land_away_as_open_sea() {
    for place in PlaceId::ALL {
        assert!(!is_open_sea(place.info().tile), "{place:?}");
    }
    assert!(is_open_sea((HEIGHT / 2, 20)) && is_open_sea((20, 20)));
    assert!(is_open_sea((3520, 1700)), "the strait");
}

#[test]
fn the_orcs_have_a_country_of_their_own_half_as_large_as_the_old_one() {
    let orcish = [
        Region::RedShore,
        Region::Stumplands,
        Region::Forgelands,
        Region::HowlingRidge,
    ];
    for seed in SEEDS {
        let map = outdoors(seed);
        let (mut old, mut overseas) = (0, 0);
        let mut narrowest = (0, WIDTH);
        for (x, y) in (0..HEIGHT).flat_map(|y| (0..WIDTH).map(move |x| (x, y))) {
            if map.ground(x, y) == Ground::Water {
                continue;
            }
            if Shore::of((x, y)) == Shore::Orcland {
                overseas += 1;
                narrowest.1 = narrowest.1.min(x);
            } else {
                old += 1;
                narrowest.0 = narrowest.0.max(x);
            }
        }
        let share = overseas as f32 / old as f32;
        assert!((0.4..0.6).contains(&share), "seed {seed}: {share}");
        let strait = narrowest.1 - narrowest.0;
        assert!(strait > 150, "seed {seed}: {strait} tiles of sea");
        for place in PlaceId::ALL {
            let tile = place.info().tile;
            let is_orcish = orcish.contains(&climate::region(seed, tile.0, tile.1));
            assert_eq!(is_orcish, Shore::of(tile) == Shore::Orcland, "{place:?}");
        }
        for region in orcish {
            let is_home = |place: &PlaceId| {
                let (x, y) = place.info().tile;
                climate::region(seed, x, y) == region && place.treasure().is_some()
            };
            let places = PlaceId::ALL.into_iter().filter(is_home).count();
            assert!(places >= 2, "seed {seed}: {places} places in {region:?}");
        }
    }
}

#[test]
fn orcs_roam_their_own_country_and_no_other() {
    let map = outdoors(3);
    let orcs = [
        FoeKind::Orc,
        FoeKind::OrcArcher,
        FoeKind::OrcShaman,
        FoeKind::OrcBerserker,
    ];
    for daytime in Daytime::ALL {
        let mut count = 0;
        for (x, y) in (0..HEIGHT)
            .step_by(9)
            .flat_map(|y| (0..WIDTH).step_by(9).map(move |x| (x, y)))
        {
            let roll = ((x + y) % 20) as f32 / 20.0;
            let Some(foe) = map.roaming_foe((x, y), roll, daytime) else {
                continue;
            };
            if orcs.contains(&foe) {
                assert_eq!(Shore::of((x, y)), Shore::Orcland);
                count += 1;
            }
            assert!(Shore::of((x, y)) != Shore::Orcland || foe != FoeKind::Bandit);
        }
        assert!(count > 1000, "{daytime:?}: {count}");
    }
}

#[test]
fn everything_in_cities_and_buildings_can_be_reached_on_foot() {
    for seed in [1, 42] {
        let areas = all_areas(seed);
        assert!(areas.len() > 100, "only {} areas", areas.len());
        for area in areas.into_iter().filter(|area| *area != AreaId::Outdoors) {
            let map = AreaMap::generate(seed, area);
            assert_connected(&map, map.portals[0].tile);
        }
    }
}

#[test]
fn every_door_leads_back_to_where_one_came_from() {
    let seed = 7;
    let home = outdoors(seed);
    let mut areas = vec![home];
    for place in PlaceId::ALL {
        if place.info().kind == PlaceKind::City {
            areas.push(AreaMap::generate(seed, AreaId::City(place)));
        }
    }
    for area in &areas {
        for portal in area.portals.iter().filter(|p| p.to != AreaId::Outdoors) {
            let other = AreaMap::generate(seed, portal.to);
            let (x, y) = portal.arrival;
            assert!(!other.is_solid(x, y), "{portal:?}");
            let back = other.portals.iter().find(|back| back.to == area.id);
            let back = back.expect("a way back");
            assert_eq!((back.tile, back.arrival), (portal.arrival, portal.tile));
        }
    }
}

#[test]
fn everyone_stays_in_an_area_that_exists() {
    for person in PersonId::ALL {
        assert!(person.area().is_valid());
        let indoors = person.info().indoors.is_some();
        assert_eq!(person.building().is_some(), indoors, "{person:?}");
    }
}

#[test]
fn places_keep_their_distance() {
    for (i, a) in PlaceId::ALL.into_iter().enumerate() {
        for b in PlaceId::ALL.into_iter().skip(i + 1) {
            let (one, other) = (a.info(), b.info());
            let gap = distance(one.tile, other.tile) - (one.radius + other.radius) as f32;
            assert!(gap > 40.0, "{a:?} and {b:?}");
        }
    }
}

#[test]
fn generation_is_deterministic_and_depends_on_the_seed() {
    let (a, b, c) = (outdoors(5), outdoors(5), outdoors(6));
    assert!(a.ground == b.ground && a.props == b.props);
    assert!(a.ground != c.ground);
}

#[test]
fn the_world_offers_every_landscape() {
    for seed in SEEDS {
        let map = outdoors(seed);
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
            Ground::Amber,
            Ground::Steppe,
            Ground::Dune,
            Ground::Scree,
            Ground::Clay,
            Ground::Felled,
        ] {
            let count = map.ground.iter().filter(|g| **g == ground).count();
            // Measured by the old country and the waters in it, without the sea around it.
            let share = count as f32 / ((HEIGHT - 2 * SEA) * (HEIGHT - 2 * SEA)) as f32;
            assert!(share > 0.008, "seed {seed}: {ground:?} covers only {share}");
        }
    }
}

#[test]
fn bodies_stop_at_walls_slide_along_them_and_never_tunnel() {
    let mut map = outdoors(1);
    let (cx, cy) = PlaceId::Hearthvale.info().tile;
    for y in -3..=3 {
        map.place(PropKind::Boulder, (cx + 2, cy + y));
    }
    let start = tile_centre((cx, cy));
    for woods in [Woods::Dense, Woods::Open] {
        let (x, y) = map.slide(start, (500.0, 10.0), 4.0, woods);
        assert!(x + 4.0 <= (cx + 2) as f32 * TILE, "went through the wall");
        assert!(y > start.1, "did not slide along the wall");
    }
}

#[test]
fn only_trees_make_way_and_only_in_open_woods() {
    let mut map = outdoors(1);
    let (x, y) = PlaceId::Hearthvale.info().tile;
    let start = tile_centre((x, y));
    let beyond = tile_centre((x + 4, y)).0;
    let is_held_up = |map: &AreaMap, woods| {
        let (x, _) = map.slide(start, (4.0 * TILE, 0.0), 4.0, woods);
        x < beyond
    };
    let fence = |map: &mut AreaMap, kind| {
        for dy in -1..=1 {
            map.place(kind, (x + 2, y + dy));
        }
    };
    let single = |kind: &PropKind| kind.footprint() == (1, 1) && kind.is_solid();
    for kind in PropKind::ALL.into_iter().filter(single) {
        // Whatever stood there before makes room.
        for dy in -1..=1 {
            let i = map.index(x + 2, y + dy).unwrap();
            map.cells[i] = Cell::default();
        }
        fence(&mut map, kind);
        assert!(is_held_up(&map, Woods::Dense), "{kind:?}");
        assert_eq!(is_held_up(&map, Woods::Open), !kind.is_tree(), "{kind:?}");
    }
    // A tree in front of a wall does not open it.
    fence(&mut map, PropKind::Wall);
    fence(&mut map, PropKind::Pine);
    assert!(is_held_up(&map, Woods::Open));
}

#[test]
fn whoever_stands_among_trees_gets_out_of_dense_woods_but_not_back_in() {
    let mut map = outdoors(1);
    let (x, y) = PlaceId::Hearthvale.info().tile;
    map.place(PropKind::Oak, (x, y));
    let amid = tile_centre((x, y));
    assert!(!map.fits(amid.0, amid.1, 4.0) && map.fits_among_trees(amid.0, amid.1, 4.0));
    let mut at = amid;
    for _ in 0..40 {
        at = map.slide(at, (1.0, 0.0), 4.0, Woods::Dense);
    }
    assert!(map.fits(at.0, at.1, 4.0) && at.0 > amid.0 + 30.0);
    for _ in 0..40 {
        at = map.slide(at, (-1.0, 0.0), 4.0, Woods::Dense);
    }
    assert!(map.fits(at.0, at.1, 4.0), "went back into the tree");
}

#[test]
fn a_forest_can_be_crossed_in_a_straight_line() {
    for seed in [1, 2] {
        let map = outdoors(seed);
        // Stretches of woods without rock or water, with so many trees that nobody gets through.
        const LENGTH: i32 = 60;
        let is_passable = |x, y| !map.is_solid(x, y) || map.is_wooded(x, y);
        let stretches: Vec<_> = (SEA..HEIGHT - SEA)
            .step_by(7)
            .flat_map(|y| (SEA..HEIGHT - SEA).step_by(64).map(move |x| (x, y)))
            .filter(|(x, y)| !map.is_solid(*x, *y))
            .filter(|(x, y)| (*x..=x + LENGTH).all(|x| is_passable(x, *y)))
            .filter(|(x, y)| (*x..x + LENGTH).filter(|x| map.is_wooded(*x, *y)).count() > 8)
            .collect();
        assert!(stretches.len() > 50, "{}", stretches.len());
        for (x, y) in stretches {
            let (start, goal) = (tile_centre((x, y)), tile_centre((x + LENGTH, y)));
            let by = (goal.0 - start.0, 0.0);
            assert_eq!(map.slide(start, by, 4.0, Woods::Open).1, goal.1);
            assert!((map.slide(start, by, 4.0, Woods::Open).0 - goal.0).abs() < 0.5);
            assert!(map.slide(start, by, 4.0, Woods::Dense).0 < goal.0 - TILE);
        }
    }
}

#[test]
fn ways_on_foot_lead_around_walls_step_by_step() {
    let mut map = outdoors(1);
    let (x, y) = PlaceId::Hearthvale.info().tile;
    for dy in -3..=3 {
        map.place(PropKind::Boulder, (x + 2, y + dy));
    }
    let (from, to) = ((x, y), (x + 4, y));
    let way = map.path(from, to).expect("a way around");
    assert!(way.len() > 4 && way.last() == Some(&to));
    let mut at = from;
    for tile in way {
        assert_eq!((tile.0 - at.0).abs() + (tile.1 - at.1).abs(), 1);
        assert!(!map.is_solid(tile.0, tile.1));
        at = tile;
    }
    assert_eq!(map.path(from, from), Some(vec![]));
    assert_eq!(map.path((0, 0), from), None, "nobody crosses the sea");
}

#[test]
fn nobody_roams_near_people_on_solid_ground_or_indoors() {
    let map = outdoors(3);
    for daytime in Daytime::ALL {
        let village = PlaceId::Hearthvale.info().tile;
        assert_eq!(map.roaming_foe(village, 0.1, daytime), None);
        assert_eq!(map.roaming_foe((0, 0), 0.1, daytime), None);
    }
    let city = AreaMap::generate(3, AreaId::City(PlaceId::Aldermark));
    let (width, height) = city.size();
    for tile in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
        assert_eq!(city.roaming_foe(tile, 0.1, Daytime::Night), None);
    }
}

#[test]
fn bandits_sleep_by_night_and_the_dead_do_not() {
    let map = outdoors(3);
    let tiles = (0..HEIGHT).step_by(9);
    let tiles: Vec<_> = tiles
        .flat_map(|y| (0..WIDTH).step_by(9).map(move |x| (x, y)))
        .collect();
    let count = |daytime, wanted: &[FoeKind]| {
        let roaming = tiles.iter().enumerate().filter_map(|(i, tile)| {
            let roll = (i % 20) as f32 / 20.0;
            map.roaming_foe(*tile, roll, daytime)
        });
        roaming.filter(|foe| wanted.contains(foe)).count()
    };
    let bandits = [FoeKind::Bandit, FoeKind::BanditArcher];
    assert!(count(Daytime::Day, &bandits) > 100);
    assert_eq!(count(Daytime::Night, &bandits), 0);
    let prowlers = [FoeKind::Wolf, FoeKind::Wight];
    assert!(count(Daytime::Night, &prowlers) > count(Daytime::Day, &prowlers));
    let dead = [FoeKind::Wight];
    assert!(count(Daytime::Night, &dead) > count(Daytime::Day, &dead));
    assert!(count(Daytime::Day, &prowlers) > 100);
}

#[test]
fn the_edge_of_the_world_is_closed() {
    let map = outdoors(9);
    let sides = (0..HEIGHT).flat_map(|y| [(0, y), (WIDTH - 1, y)]);
    let ends = (0..WIDTH).flat_map(|x| [(x, 0), (x, HEIGHT - 1)]);
    for (x, y) in sides.chain(ends) {
        assert!(map.is_solid(x, y));
    }
    assert!(map.is_solid(-1, 5) && map.is_solid(5, HEIGHT));
}

#[test]
fn the_land_is_an_island_with_room_for_more_around_it() {
    for seed in SEEDS {
        let map = outdoors(seed);
        let tiles = (0..HEIGHT).flat_map(|y| (0..WIDTH).map(move |x| (x, y)));
        let to_edge = |(x, y): (i32, i32)| x.min(y).min(WIDTH - 1 - x).min(HEIGHT - 1 - y);
        let coast = tiles
            .filter(|(x, y)| map.ground(*x, *y) != Ground::Water)
            .map(to_edge)
            .min();
        assert!(coast.unwrap() > 100, "seed {seed}: {coast:?}");
        let mut sea = (0..HEIGHT).flat_map(|y| (0..WIDTH).map(move |x| (x, y)));
        assert!(sea.all(|(x, y)| !is_open_sea((x, y)) || map.ground(x, y) == Ground::Water));
    }
}

#[test]
fn everything_quests_need_can_be_reached() {
    use crate::quest::{QuestId, Source, Spot, Task};
    use std::collections::HashMap;

    let mut spots: HashMap<AreaId, Vec<Spot>> = HashMap::new();
    for quest in QuestId::ALL {
        let info = quest.info();
        let tasks = info.stages.iter().flat_map(|stage| stage.tasks);
        let of_tasks = tasks.filter_map(|task| match task {
            Task::Fight(_, spot, _) => Some(*spot),
            _ => task.search().map(|search| search.spot),
        });
        let found = match info.find.map(|find| find.source) {
            Some(Source::Lies(spot)) => Some(spot),
            _ => None,
        };
        let scene = info.scene.iter().map(|(_, spot)| *spot);
        for spot in of_tasks.chain(scene).chain(found) {
            if let Spot::Room(place, kind, number, _) = spot {
                let room = BuildingId::nth(place, kind, number);
                assert!(room.is_some(), "{quest:?}: {spot:?}");
            }
            spots.entry(spot.area()).or_default().push(spot);
        }
    }
    for seed in [1, 42, 1234] {
        for (area, spots) in &spots {
            let map = AreaMap::generate(seed, *area);
            let start = match area {
                AreaId::Outdoors => PlaceId::Hearthvale.info().tile,
                _ => map.portals[0].tile,
            };
            let seen = match area {
                AreaId::Outdoors => reachable_by_boat(&map, start),
                _ => reachable(&map, start),
            };
            for spot in spots {
                let tile = map.free_near(spot.tile());
                let found = map.index(tile.0, tile.1).is_some_and(|i| seen[i]);
                assert!(found, "seed {seed}: {spot:?} is cut off");
                let away = distance(tile, spot.tile());
                assert!(away < 4.0, "seed {seed}: {spot:?} is {away} off");
            }
        }
    }
}

#[test]
fn what_lies_by_the_wayside_lies_far_from_everything_and_can_be_reached() {
    use crate::quest::{QuestId, Source};

    for seed in [1, 42, 1234] {
        let map = outdoors(seed);
        let seen = reachable(&map, PlaceId::Hearthvale.info().tile);
        let mut count = 0;
        for quest in QuestId::ALL {
            let Some(find) = quest.info().find else {
                continue;
            };
            let Source::Wayside(from, to, _) = find.source else {
                continue;
            };
            let (area, tile) = find.lies_at(seed).unwrap();
            assert_eq!(area, AreaId::Outdoors);
            let near = map.free_near(tile);
            assert!(distance(near, tile) < 4.0, "seed {seed}: {quest:?}");
            let index = map.index(near.0, near.1).unwrap();
            assert!(seen[index], "seed {seed}: {quest:?} is cut off");
            for place in [from, to] {
                let away = distance(near, place.info().tile);
                assert!(
                    away > 12.0,
                    "seed {seed}: {quest:?} is {away} from {place:?}"
                );
            }
            count += 1;
        }
        assert!(count >= 4);
    }
}

#[test]
fn the_way_into_an_area_leads_through_its_doors() {
    let hall = PersonId::Sigrun.area();
    let goal = PersonId::Sigrun.tile();
    let city = AreaId::City(PlaceId::Frosthold);
    assert_eq!(way_in(hall, hall, goal), Some(goal));
    assert_eq!(way_in(city, hall, goal), Some(hall.doorstep()));
    assert_eq!(way_in(AreaId::Outdoors, hall, goal), Some(city.doorstep()));
    // From another city, one has to leave first.
    assert_eq!(way_in(AreaId::City(PlaceId::Saltmere), hall, goal), None);
}

#[test]
fn people_stand_far_enough_apart_to_be_told_from_each_other() {
    let mut close = vec![];
    for (i, a) in PersonId::ALL.into_iter().enumerate() {
        for b in PersonId::ALL.into_iter().skip(i + 1) {
            if a.area() == b.area() && distance(a.tile(), b.tile()) < 3.0 {
                close.push((a, b));
            }
        }
    }
    assert!(close.is_empty(), "{close:?}");
    // Nor does a chest come between them and the hero.
    for person in PersonId::ALL {
        let (area, tile) = chest(person.info().home);
        let has_chest = person.info().home.treasure().is_some() && area == person.area();
        let apart = distance(person.tile(), tile);
        assert!(
            !has_chest || apart > 1.0,
            "{person:?} stands at a chest: {apart}"
        );
    }
}

#[test]
fn nothing_in_a_city_stands_in_anything_else() {
    let cities = PlaceId::ALL
        .into_iter()
        .filter(|place| place.info().kind == PlaceKind::City);
    for city in cities {
        let plan = city::plan(city);
        let mut taken = HashSet::new();
        for (kind, tile) in plan.buildings.iter().chain(plan.props) {
            for tile in footprint(*kind, *tile) {
                assert!(taken.insert(tile), "{city:?}: {kind:?} at {tile:?}");
            }
        }
        for (kind, tile) in plan.buildings {
            let door = area::doorstep(*kind, *tile);
            assert!(!taken.contains(&door), "{city:?}: {kind:?} at {tile:?}");
        }
    }
}

#[test]
fn every_city_has_what_a_city_needs() {
    use PropKind::*;
    for city in PlaceId::ALL {
        if city.info().kind != PlaceKind::City {
            continue;
        }
        for kind in [
            GreatHall, Temple, Tavern, Shop, Smithy, Barracks, Warehouse, Tower,
        ] {
            assert!(BuildingId::find(city, kind).is_some(), "{city:?}: {kind:?}");
        }
        assert!(BuildingId::all_in(city).len() > 60, "{city:?}");
    }
}

#[test]
fn every_far_country_has_a_city() {
    use PlaceId::*;
    for seed in SEEDS {
        for (city, home) in [
            (Elarion, Region::Amberwood),
            (Greywater, Region::DrownedCoast),
            (Qaresh, Region::Sunscar),
            (Ironmoor, Region::Windplains),
            (Highspire, Region::ShatteredPeaks),
        ] {
            let (x, y) = city.info().tile;
            assert_eq!(climate::region(seed, x, y), home, "seed {seed}: {city:?}");
        }
    }
}

#[test]
fn the_far_countries_are_more_perilous_than_home() {
    for seed in SEEDS {
        let around = |place: PlaceId| {
            let (area, position) = refuge(place);
            peril(seed, area, position)
        };
        assert_eq!(around(PlaceId::Hearthvale), 1.0);
        assert!(around(PlaceId::Highspire) > around(PlaceId::Elarion));
        assert!(
            around(PlaceId::BlueDepths) > 1.5,
            "caves are like their land"
        );
    }
}

#[test]
fn everyone_can_be_walked_up_to_and_spoken_to() {
    use crate::people::PersonId;
    use std::collections::HashMap;

    // Across a counter, but no further.
    const ARMS_LENGTH: f32 = 2.0;
    let mut people: HashMap<AreaId, Vec<PersonId>> = HashMap::new();
    for person in PersonId::ALL {
        people.entry(person.area()).or_default().push(person);
    }
    let mut cut_off = vec![];
    for seed in [1, 42, 1234] {
        for (area, people) in &people {
            let map = AreaMap::generate(seed, *area);
            let start = match area {
                AreaId::Outdoors => PlaceId::Hearthvale.info().tile,
                _ => map.portals[0].tile,
            };
            let seen = if *area == AreaId::Outdoors {
                reachable_by_boat(&map, start)
            } else {
                reachable(&map, start)
            };
            for person in people {
                let (x, y) = person.tile();
                let near = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy)));
                let can_stand = near
                    .filter(|tile| distance(*tile, (x, y)) <= ARMS_LENGTH)
                    .any(|tile| map.index(tile.0, tile.1).is_some_and(|i| seen[i]));
                if map.is_solid(x, y) || !can_stand {
                    cut_off.push((seed, *person, *area));
                }
            }
        }
    }
    assert!(cut_off.is_empty(), "{cut_off:#?}");
}
