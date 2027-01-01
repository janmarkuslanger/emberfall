//! A small map of the surroundings in the corner of the screen.

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::survey::{SQUARES, Survey};
use emberfall_core::world::{AreaId, SIZE, TILE};

use crate::menu::{cut, fog};
use crate::settings::Settings;
use crate::terrain::Chart;
use crate::{Play, Session};

/// Edge length on the screen in pixels, and how much of the country that is in tiles.
const EDGE: f32 = 168.0;
const REACH: f32 = 112.0;

const GOAL: Color = Color::srgb(0.95, 0.82, 0.5);
const TOWN: Color = Color::srgb(0.85, 0.85, 0.88);
const PLACE: Color = Color::srgb(0.66, 0.66, 0.7);
const HERO: Color = Color::srgb(0.9, 0.2, 0.2);

#[derive(Component)]
pub struct Minimap;

#[derive(Component)]
struct Ground;

/// Covers what the hero has not seen.
#[derive(Component)]
struct Fog(Option<Survey>);

/// Holds the pins that are shown.
#[derive(Component, Default)]
struct Pins(Vec<Pin>);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pin {
    /// Pixels from the south-western corner.
    at: Vec2,
    size: f32,
    colour: Color,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (show, lift_fog, scroll, set_pins)
            .chain()
            .in_set(Play::Present),
    );
}

/// Belongs into a corner of the screen.
pub fn minimap() -> impl Bundle {
    let layer = || Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (
        Minimap,
        Node {
            width: px(EDGE),
            height: px(EDGE),
            flex_shrink: 0.0,
            display: Display::None,
            overflow: Overflow::clip(),
            ..default()
        },
        Outline::new(px(2), px(0), Color::srgba(0.03, 0.03, 0.06, 0.8)),
        children![
            (Ground, ImageNode::default(), layer()),
            (Fog(None), ImageNode::default(), layer()),
            (Pins::default(), layer()),
        ],
    )
}

/// Only the open country is on the map.
fn show(session: Res<Session>, settings: Res<Settings>, mut map: Single<&mut Node, With<Minimap>>) {
    let display = if settings.minimap && session.area == AreaId::Outdoors {
        Display::Flex
    } else {
        Display::None
    };
    if map.display != display {
        map.display = display;
    }
}

fn lift_fog(
    session: Res<Session>,
    mut images: ResMut<Assets<Image>>,
    cover: Single<(&mut Fog, &mut ImageNode)>,
) {
    let (mut shown, mut picture) = cover.into_inner();
    if shown.0.as_ref() != Some(&session.survey) {
        picture.image = images.add(fog(&session.survey));
        shown.0 = Some(session.survey.clone());
    }
}

fn scroll(
    session: Res<Session>,
    chart: Res<Chart>,
    mut ground: Single<&mut ImageNode, (With<Ground>, Without<Fog>)>,
    mut cover: Single<&mut ImageNode, With<Fog>>,
) {
    let corner = Vec2::from(session.outdoors_position()) / TILE - REACH / 2.0;
    let part = cut(corner, REACH, SIZE as f32);
    if ground.rect != Some(part) || ground.image != chart.0 {
        ground.image = chart.0.clone();
        ground.rect = Some(part);
        cover.rect = Some(cut(corner, REACH, SQUARES as f32));
    }
}

fn set_pins(mut commands: Commands, session: Res<Session>, layer: Single<(Entity, &mut Pins)>) {
    let (layer, mut shown) = layer.into_inner();
    let wanted = pins(&session);
    if shown.0 == wanted {
        return;
    }
    commands
        .entity(layer)
        .despawn_related::<Children>()
        .with_children(|layer| {
            for pin in &wanted {
                layer.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(pin.at.x - pin.size / 2.0),
                        bottom: px(pin.at.y - pin.size / 2.0),
                        width: px(pin.size),
                        height: px(pin.size),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(pin.colour),
                    BorderColor::from(Color::BLACK),
                ));
            }
        });
    shown.0 = wanted;
}

/// Places the hero knows nearby, goals in whatever distance, and the hero in the middle.
fn pins(adventure: &Adventure) -> Vec<Pin> {
    let hero = Vec2::from(adventure.outdoors_position()) / TILE;
    let goals = adventure
        .tracked
        .map(|quest| adventure.journal.goals(quest))
        .unwrap_or_default();
    let mut pins = vec![];
    for place in PlaceId::ALL {
        let info = place.info();
        let is_goal = goals.iter().any(|goal| goal.place == place);
        if !is_goal && !adventure.journal.is_discovered(place) {
            continue;
        }
        let tile = Vec2::new(info.tile.0 as f32, info.tile.1 as f32);
        let at = ((tile - hero) / REACH + 0.5) * EDGE;
        let (colour, size) = match info.kind {
            _ if is_goal => (GOAL, 10.0),
            PlaceKind::City | PlaceKind::Village => (TOWN, 8.0),
            _ => (PLACE, 6.0),
        };
        // A goal out of reach waits at the edge, in its direction.
        let nearest = at.clamp(Vec2::splat(size / 2.0), Vec2::splat(EDGE - size / 2.0));
        if is_goal || nearest == at {
            pins.push(Pin {
                at: nearest.round(),
                size,
                colour,
            });
        }
    }
    pins.push(Pin {
        at: Vec2::splat(EDGE / 2.0),
        size: 7.0,
        colour: HERO,
    });
    pins
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::quest::QuestId;
    use emberfall_core::world::tile_centre;

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        let mut adventure = Adventure::new(1, hero);
        adventure.area = AreaId::Outdoors;
        adventure
    }

    #[test]
    fn distant_goals_wait_at_the_edge_in_their_direction() {
        let mut adventure = adventure();
        let quest = QuestId::TheNightItFlewOver;
        assert!(adventure.accept(quest));
        adventure.tracked = Some(quest);
        let goal = adventure.journal.goals(quest)[0].place.info().tile;
        adventure.position = tile_centre((goal.0 - 900, goal.1));
        let all = pins(&adventure);
        let goal = all.iter().find(|pin| pin.colour == GOAL).unwrap();
        assert!(goal.at.x > EDGE - 10.0, "{goal:?}");
        assert!((goal.at.y - EDGE / 2.0).abs() < 2.0, "{goal:?}");
    }

    #[test]
    fn unknown_places_are_not_given_away() {
        let mut adventure = adventure();
        adventure.position = tile_centre(PlaceId::WolfDen.info().tile);
        let hero_only = pins(&adventure);
        assert_eq!(hero_only.len(), 1, "{hero_only:?}");
    }
}
