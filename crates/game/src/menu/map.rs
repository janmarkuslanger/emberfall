//! The map: the country as far as the hero has seen it, with places, goals and the hero.

use bevy::image::ImageSampler;
use bevy::prelude::*;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::survey::{ACROSS, SQUARE, Survey, UP};
use emberfall_core::world::{HEIGHT, TILE, WIDTH, is_open_sea, outdoors_position};

use super::pages::Scale;
use super::parts::{GOLD, text};
use crate::Session;
use crate::art::Canvas;
use crate::terrain::Chart;

const WORLD: Vec2 = Vec2::new(WIDTH as f32, HEIGHT as f32);
/// The size of the map on the screen in pixels. Leaves room for the rows below it in a window of
/// the usual size.
pub(super) const MAP_SIZE: Vec2 = Vec2::new(484.0 * WORLD.x / WORLD.y, 484.0);
/// How much of the world is shown of the surroundings.
const SURROUNDINGS: f32 = 0.2;
const UNKNOWN: [u8; 3] = [24, 24, 32];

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

pub(super) fn map_picture(
    panel: &mut ChildSpawnerCommands,
    session: &Session,
    chart: &Chart,
    scale: Scale,
    images: &mut Assets<Image>,
) {
    let goals = session
        .tracked
        .map(|quest| session.journal.goals(quest))
        .unwrap_or_default();
    let hero = Vec2::from(session.outdoors_position()) / TILE;
    let (corner, extent) = scale.window(hero);
    panel
        .spawn((
            ImageNode {
                image: chart.0.clone(),
                rect: Some(cut(corner, extent, 1)),
                ..default()
            },
            Node {
                width: px(MAP_SIZE.x),
                height: px(MAP_SIZE.y),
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
            let mut pin = |tile: Vec2, size: f32, colour: Color, name: Option<&str>| {
                let at = (tile - corner) / extent * MAP_SIZE;
                if at.min_element() < 0.0 || at.cmpgt(MAP_SIZE).any() {
                    return;
                }
                map.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - size / 2.0),
                        bottom: px(at.y - size / 2.0),
                        width: px(size),
                        height: px(size),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(colour),
                    BorderColor::from(Color::BLACK),
                ));
                let Some(name) = name else { return };
                // Names in the east are written to the left of their places.
                let (left, right) = if at.x < MAP_SIZE.x * 0.8 {
                    (px(at.x + size / 2.0 + 3.0), auto())
                } else {
                    (auto(), px(MAP_SIZE.x - at.x + size / 2.0 + 3.0))
                };
                map.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left,
                        right,
                        bottom: px(at.y - 8.0),
                        ..default()
                    },
                    text(name, 12.0, Color::WHITE, Justify::Left),
                    TextShadow {
                        offset: Vec2::splat(1.0),
                        color: Color::BLACK,
                    },
                ));
            };
            for place in PlaceId::ALL {
                let info = place.info();
                let goal = goals.iter().any(|goal| goal.place == place);
                // A place has to be found, or asked about.
                if !goal && !session.journal.is_discovered(place) {
                    continue;
                }
                let is_big = matches!(info.kind, PlaceKind::City | PlaceKind::Village);
                let (colour, size) = match (goal, is_big) {
                    (true, _) => (GOLD, 11.0),
                    (_, true) => (Color::srgb(0.85, 0.85, 0.88), 9.0),
                    _ => (Color::srgb(0.66, 0.66, 0.7), 6.0),
                };
                // From afar, there is only room for the names that matter most.
                let is_named = goal || is_big || scale == Scale::Surroundings;
                let tile = Vec2::new(info.tile.0 as f32, info.tile.1 as f32);
                pin(tile, size, colour, is_named.then_some(info.name));
            }
            // A boat is known once its harbour is.
            for (harbour, (x, y)) in session.boats() {
                if session.journal.is_discovered(harbour) {
                    let is_named = scale == Scale::Surroundings;
                    let name = is_named.then_some("Boat");
                    pin(
                        Vec2::new(x, y) / TILE,
                        6.0,
                        Color::srgb(0.72, 0.5, 0.3),
                        name,
                    );
                }
            }
            if let Some((_, area, at)) = session.horse().filter(|_| !session.is_riding()) {
                let at = Vec2::from(outdoors_position(area, at)) / TILE;
                // A line above the name of the place it may stand in.
                pin(at, 7.0, Color::srgb(0.55, 0.32, 0.18), Some("Your horse\n"));
            }
            pin(hero, 9.0, Color::srgb(0.9, 0.2, 0.2), None);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
