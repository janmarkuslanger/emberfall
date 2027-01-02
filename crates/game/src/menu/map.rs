//! The map: the country as far as the hero has seen it, with places, goals and the hero.

use bevy::image::ImageSampler;
use bevy::prelude::*;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::survey::{SQUARES, Survey};
use emberfall_core::world::{SIZE, TILE, is_open_sea};

use super::pages::Scale;
use super::parts::{GOLD, text};
use crate::Session;
use crate::art::Canvas;
use crate::terrain::Chart;

/// Edge length of the map on the screen in pixels. Leaves room for the rows below it in a window of
/// the usual size.
const MAP_SIZE: f32 = 484.0;
/// Edge length in tiles of what is shown of the surroundings.
const SURROUNDINGS: f32 = 720.0;
const UNKNOWN: [u8; 3] = [24, 24, 32];

impl Scale {
    /// The south-western corner of the part that is shown, and its edge length, in tiles.
    fn window(self, hero: Vec2) -> (Vec2, f32) {
        let world = SIZE as f32;
        match self {
            Self::World => (Vec2::ZERO, world),
            Self::Surroundings => {
                let corner = hero - SURROUNDINGS / 2.0;
                let furthest = Vec2::splat(world - SURROUNDINGS);
                (corner.clamp(Vec2::ZERO, furthest), SURROUNDINGS)
            }
        }
    }
}

/// The part of a square picture of the world that shows `edge` tiles from a south-western corner.
pub fn cut(corner: Vec2, edge: f32, pixels: f32) -> Rect {
    // Images count from the north.
    let top = SIZE as f32 - corner.y - edge;
    let rect = Rect::new(corner.x, top, corner.x + edge, top + edge);
    let shrink = pixels / SIZE as f32;
    Rect {
        min: rect.min * shrink,
        max: rect.max * shrink,
    }
}

/// Covers the land that the hero has not seen, one pixel per square.
pub fn fog(survey: &Survey) -> Image {
    let mut canvas = Canvas::new(SQUARES, SQUARES);
    for y in 0..SQUARES {
        for x in 0..SQUARES {
            let centre = ((x * 2 + 1) * SIZE, (y * 2 + 1) * SIZE);
            let centre = (centre.0 / (2 * SQUARES), centre.1 / (2 * SQUARES));
            if !survey.knows((x, y)) && !is_open_sea(centre) {
                canvas.set(x, SQUARES - 1 - y, UNKNOWN);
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
    let (corner, edge) = scale.window(hero);
    panel
        .spawn((
            ImageNode {
                image: chart.0.clone(),
                rect: Some(cut(corner, edge, SIZE as f32)),
                ..default()
            },
            Node {
                width: px(MAP_SIZE),
                height: px(MAP_SIZE),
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
                    rect: Some(cut(corner, edge, SQUARES as f32)),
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
                let at = (tile - corner) / edge * MAP_SIZE;
                if at.min_element() < 0.0 || at.max_element() > MAP_SIZE {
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
                let (left, right) = if at.x < MAP_SIZE * 0.72 {
                    (px(at.x + size / 2.0 + 3.0), auto())
                } else {
                    (auto(), px(MAP_SIZE - at.x + size / 2.0 + 3.0))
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
            pin(hero, 9.0, Color::srgb(0.9, 0.2, 0.2), None);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_surroundings_never_reach_past_the_coast() {
        let world = SIZE as f32;
        for hero in [0.0, 300.0, 1280.0, world].map(Vec2::splat) {
            let (corner, edge) = Scale::Surroundings.window(hero);
            assert!(corner.min_element() >= 0.0 && corner.max_element() + edge <= world);
            let inside = hero.clamp(corner, corner + edge);
            assert_eq!(inside, hero);
        }
    }
}
