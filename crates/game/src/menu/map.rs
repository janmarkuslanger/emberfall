//! The map: the country as far as the hero has seen it, with places, goals and the hero.

use bevy::image::ImageSampler;
use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::survey::{ACROSS, SQUARE, Survey, UP};
use emberfall_core::world::{AreaId, HEIGHT, TILE, WIDTH, is_open_sea, outdoors_position};

use super::pages::Scale;
use super::parts::{GOLD, text};
use crate::Session;
use crate::art::Canvas;
use crate::hud::goals;
use crate::terrain::Chart;

const WORLD: Vec2 = Vec2::new(WIDTH as f32, HEIGHT as f32);
/// The size of the map on the screen in pixels, if there is room for it.
const MAP_SIZE: Vec2 = Vec2::new(484.0 * WORLD.x / WORLD.y, 484.0);
/// What else is on the page, above and below the map and beside it.
const SURROUNDED_BY: Vec2 = Vec2::new(70.0, 218.0);

/// How much of the world is shown of the surroundings.
const SURROUNDINGS: f32 = 0.2;
const UNKNOWN: [u8; 3] = [24, 24, 32];
/// A goal is larger than everything else on the map.
const GOAL_SIZE: f32 = 17.0;

/// The size of the map in a window of some size. Whatever the page says below it has to fit as well.
pub(super) fn map_size(window: Option<Vec2>) -> Vec2 {
    let room = window.map_or(MAP_SIZE, |window| {
        window * Vec2::new(0.98, 0.96) - SURROUNDED_BY
    });
    MAP_SIZE * (room / MAP_SIZE).min_element().clamp(0.25, 1.0)
}

impl Scale {
    /// The south-western corner of the part that is shown, and its size, in tiles.
    fn window(self, hero: Vec2) -> (Vec2, Vec2) {
        match self {
            Self::World => (Vec2::ZERO, WORLD),
            Self::Surroundings => {
                let size = WORLD * SURROUNDINGS;
                let corner = hero - size / 2.0;
                (corner.clamp(Vec2::ZERO, WORLD - size), size)
            }
        }
    }
}

/// The part of a picture of the world that shows so many tiles from a south-western corner. Each of
/// its pixels shows some tiles in both directions.
pub fn cut(corner: Vec2, size: Vec2, tiles: i32) -> Rect {
    // Images count from the north.
    let min = Vec2::new(corner.x, WORLD.y - corner.y - size.y);
    Rect {
        min: min / tiles as f32,
        max: (min + size) / tiles as f32,
    }
}

/// Covers the land that the hero has not seen, one pixel per square.
pub fn fog(survey: &Survey) -> Image {
    let mut canvas = Canvas::new(ACROSS, UP);
    for y in 0..UP {
        for x in 0..ACROSS {
            let centre = (x * SQUARE + SQUARE / 2, y * SQUARE + SQUARE / 2);
            if !survey.knows((x, y)) && !is_open_sea(centre) {
                canvas.set(x, UP - 1 - y, UNKNOWN);
            }
        }
    }
    let mut image = canvas.into_image();
    image.sampler = ImageSampler::linear();
    image
}

/// Something to point out, and where that is on the picture, in pixels from the south-west.
#[derive(Clone, Debug, PartialEq)]
struct GoalPin {
    place: PlaceId,
    at: Vec2,
    /// Only once for several goals in the same place.
    is_named: bool,
}

/// Where the hero should go. What is too far away for the map waits at its edge.
fn goal_pins(adventure: &Adventure, (corner, extent): (Vec2, Vec2), size: Vec2) -> Vec<GoalPin> {
    let mut pins: Vec<GoalPin> = vec![];
    for goal in goals(adventure) {
        let (x, y) = match goal.area {
            AreaId::Outdoors => goal.tile,
            _ => goal.place.info().tile,
        };
        let at = (Vec2::new(x as f32, y as f32) - corner) / extent * size;
        let margin = Vec2::splat(GOAL_SIZE / 2.0 + 2.0);
        let at = at.clamp(margin, size - margin).round();
        if !pins.iter().any(|pin| pin.at == at) {
            pins.push(GoalPin {
                place: goal.place,
                at,
                is_named: !pins.iter().any(|pin| pin.place == goal.place),
            });
        }
    }
    pins
}

pub(super) fn map_picture(
    panel: &mut ChildSpawnerCommands,
    session: &Session,
    chart: &Chart,
    scale: Scale,
    size: Vec2,
    images: &mut Assets<Image>,
) {
    let hero = Vec2::from(session.outdoors_position()) / TILE;
    let (corner, extent) = scale.window(hero);
    let goals = goal_pins(session, (corner, extent), size);
    panel
        .spawn((
            ImageNode {
                image: chart.0.clone(),
                rect: Some(cut(corner, extent, 1)),
                ..default()
            },
            Node {
                width: px(size.x),
                height: px(size.y),
                flex_shrink: 0.0,
                margin: UiRect::bottom(px(8)),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|map| {
            map.spawn((
                ImageNode {
                    image: images.add(fog(&session.survey)),
                    rect: Some(cut(corner, extent, SQUARE)),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
            ));
            let on_map = |tile: Vec2| (tile - corner) / extent * size;
            let mut pin = |at: Vec2, width: f32, colour: Color, name: Option<&str>| {
                if at.min_element() < 0.0 || at.cmpgt(size).any() {
                    return;
                }
                let is_goal = colour == GOLD;
                map.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - width / 2.0),
                        bottom: px(at.y - width / 2.0),
                        width: px(width),
                        height: px(width),
                        border: UiRect::all(px(if is_goal { 2 } else { 1 })),
                        border_radius: BorderRadius::all(px(if is_goal {
                            width / 2.0
                        } else {
                            0.0
                        })),
                        ..default()
                    },
                    BackgroundColor(colour),
                    BorderColor::from(Color::BLACK),
                ));
                let Some(name) = name else { return };
                // Names in the east are written to the left of their places.
                let (left, right) = if at.x < size.x * 0.8 {
                    (px(at.x + width / 2.0 + 3.0), auto())
                } else {
                    (auto(), px(size.x - at.x + width / 2.0 + 3.0))
                };
                map.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left,
                        right,
                        bottom: px(at.y - 8.0),
                        ..default()
                    },
                    if is_goal {
                        text(name, 14.0, GOLD, Justify::Left)
                    } else {
                        text(name, 12.0, Color::WHITE, Justify::Left)
                    },
                    TextShadow {
                        offset: Vec2::splat(1.0),
                        color: Color::BLACK,
                    },
                ));
            };
            for place in PlaceId::ALL {
                let info = place.info();
                let is_goal = goals.iter().any(|goal| goal.place == place);
                // A place has to be found. Goals come later, above everything else.
                if is_goal || !session.journal.is_discovered(place) {
                    continue;
                }
                let is_big = matches!(info.kind, PlaceKind::City | PlaceKind::Village);
                let (colour, width) = if is_big {
                    (Color::srgb(0.85, 0.85, 0.88), 9.0)
                } else {
                    (Color::srgb(0.66, 0.66, 0.7), 6.0)
                };
                // From afar, there is only room for the names that matter most.
                let is_named = is_big || scale == Scale::Surroundings;
                let tile = Vec2::new(info.tile.0 as f32, info.tile.1 as f32);
                pin(on_map(tile), width, colour, is_named.then_some(info.name));
            }
            // A boat is known once its harbour is.
            for (harbour, (x, y)) in session.boats() {
                if session.journal.is_discovered(harbour) {
                    let is_named = scale == Scale::Surroundings;
                    let name = is_named.then_some("Boat");
                    pin(
                        on_map(Vec2::new(x, y) / TILE),
                        6.0,
                        Color::srgb(0.72, 0.5, 0.3),
                        name,
                    );
                }
            }
            for goal in &goals {
                let name = goal.is_named.then_some(goal.place.info().name);
                pin(goal.at, GOAL_SIZE, GOLD, name);
            }
            if let Some((_, area, at)) = session.horse().filter(|_| !session.is_riding()) {
                let at = Vec2::from(outdoors_position(area, at)) / TILE;
                // A line above the name of the place it may stand in.
                pin(
                    on_map(at),
                    7.0,
                    Color::srgb(0.55, 0.32, 0.18),
                    Some("Your horse\n"),
                );
            }
            pin(on_map(hero), 9.0, Color::srgb(0.9, 0.2, 0.2), None);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::people::PersonId;
    use emberfall_core::quest::QuestId;
    use emberfall_core::world::tile_centre;

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        let mut adventure = Adventure::new(1, hero);
        adventure.skip_prologue();
        adventure.area = AreaId::Outdoors;
        adventure
    }

    fn pins(adventure: &Adventure, scale: Scale) -> Vec<GoalPin> {
        let hero = Vec2::from(adventure.outdoors_position()) / TILE;
        goal_pins(adventure, scale.window(hero), MAP_SIZE)
    }

    #[test]
    fn the_map_shows_where_the_followed_quest_leads_and_else_where_the_story_goes_on() {
        let mut adventure = adventure();
        let (_, story) = crate::menu::next_chapter(&adventure).unwrap();
        let home = pins(&adventure, Scale::World)[0].place;
        assert!(story.contains(home.info().name), "{story}");
        let quest = QuestId::LetterToTheNorth;
        assert!(adventure.accept(quest));
        let goals = adventure.journal.goals(quest);
        let places: Vec<_> = pins(&adventure, Scale::World)
            .iter()
            .map(|pin| pin.place)
            .collect();
        assert_eq!(places, [goals[0].place]);
        assert_ne!(places, [home]);
    }

    #[test]
    fn a_goal_beyond_the_surroundings_waits_at_their_edge_in_full() {
        let mut adventure = adventure();
        let quest = QuestId::LetterToTheNorth;
        adventure.accept(quest);
        let goal = adventure.journal.goals(quest)[0].place.info().tile;
        adventure.position = tile_centre((goal.0, goal.1 - 900));
        let near = &pins(&adventure, Scale::Surroundings)[0];
        assert!(near.is_named);
        assert!(near.at.y > MAP_SIZE.y - GOAL_SIZE, "{near:?}");
        assert!(near.at.y + GOAL_SIZE / 2.0 <= MAP_SIZE.y, "{near:?}");
        let (x, y) = PersonId::Maren.tile();
        adventure.position = tile_centre((x, y));
        let all = pins(&adventure, Scale::World);
        let expected = Vec2::new(goal.0 as f32, goal.1 as f32) / WORLD * MAP_SIZE;
        assert!(all[0].at.distance(expected) < 2.0, "{all:?}");
    }

    #[test]
    fn the_surroundings_never_reach_past_the_coast() {
        for share in [0.0, 0.1, 0.4, 1.0] {
            let hero = WORLD * share;
            let (corner, size) = Scale::Surroundings.window(hero);
            assert!(corner.min_element() >= 0.0 && (corner + size).cmple(WORLD + 0.01).all());
            let inside = hero.clamp(corner, corner + size);
            assert!(inside.distance(hero) < 0.01);
        }
    }

    #[test]
    fn the_map_leaves_room_for_the_rows_below_it_in_every_window() {
        assert_eq!(map_size(None), MAP_SIZE);
        assert_eq!(map_size(Some(Vec2::new(1920.0, 1080.0))), MAP_SIZE);
        for window in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(800.0, 600.0),
            Vec2::new(640.0, 480.0),
        ] {
            let size = map_size(Some(window));
            assert!(
                (size + SURROUNDED_BY).cmple(window).all(),
                "{window}: {size}"
            );
            assert!((size.x / size.y - MAP_SIZE.x / MAP_SIZE.y).abs() < 0.01);
        }
    }
}
