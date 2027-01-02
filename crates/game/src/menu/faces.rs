//! Whoever takes part in a conversation, large and close, and what is said between them.

use bevy::prelude::*;
use emberfall_core::hero::Hero;

use super::pages::{Speaker, Speech, View};
use super::parts::{BLUE, DIM, GOLD, PALE, text};
use crate::art::{Expression, Look, PORTRAIT_HEIGHT, PORTRAIT_WIDTH, portrait};

pub(super) const TALK_WIDTH: f32 = 900.0;
/// Pixels on the screen for each pixel of a portrait.
const SCALE: f32 = 5.0;
/// Letters that are said in a second, which is how long the mouth moves.
const PACE: f32 = 17.0;
/// Seconds between two movements of the mouth, and between two blinks.
const SYLLABLE: f32 = 0.13;
const BLINKING: f32 = 3.4;
/// What somebody looks like who only listens.
const SHADED: Color = Color::srgb(0.5, 0.5, 0.58);

#[derive(Component)]
pub(super) struct Face {
    expressions: [Handle<Image>; Expression::ALL.len()],
    /// Seconds that are left to say something.
    speaks_for: f32,
    /// Seconds since the face has come into view.
    age: f32,
    /// Keeps two faces from blinking together.
    offset: f32,
}

impl Face {
    fn expression(&self) -> Expression {
        if self.speaks_for > 0.0 {
            // Every fourth syllable is swallowed, which looks less like a machine.
            let syllable = (self.age / SYLLABLE) as u32;
            if syllable.is_multiple_of(2) && syllable % 8 != 6 {
                return Expression::Speaking;
            }
        }
        if (self.age + self.offset) % BLINKING > BLINKING - 0.14 {
            return Expression::Blinking;
        }
        Expression::Listening
    }
}

/// The other one stands on the left, the hero on the right.
pub(super) fn faces(
    root: &mut ChildSpawnerCommands,
    view: &View,
    hero: &Hero,
    images: &mut Assets<Image>,
) {
    let speaker = view.speeches.last().map(|speech| speech.speaker);
    let partner = view
        .partner
        .map(|person| (Speaker::Person(person), Look::of_person(person)));
    let hero = (
        Speaker::Hero(hero.gender, hero.race, hero.class),
        Look::hero(hero.gender, hero.race, hero.class),
    );
    let alone = partner.is_none();
    root.spawn(Node {
        width: px(TALK_WIDTH),
        max_width: percent(98),
        padding: UiRect::horizontal(px(22)),
        justify_content: if alone {
            JustifyContent::FlexEnd
        } else {
            JustifyContent::SpaceBetween
        },
        align_items: AlignItems::FlexEnd,
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|row| {
        for (i, (who, look)) in partner.into_iter().chain([hero]).enumerate() {
            let speaks = speaker == Some(who);
            let length: usize = view
                .speeches
                .iter()
                .filter(|speech| speech.speaker == who)
                .map(|speech| speech.text.len())
                .sum();
            let expressions = Expression::ALL
                .map(|expression| images.add(portrait(&look, expression).into_image()));
            row.spawn((
                ImageNode::new(expressions[0].clone()).with_color(if speaks {
                    Color::WHITE
                } else {
                    SHADED
                }),
                Node {
                    width: px(PORTRAIT_WIDTH as f32 * SCALE),
                    height: px(PORTRAIT_HEIGHT as f32 * SCALE),
                    ..default()
                },
                Face {
                    expressions,
                    speaks_for: if speaks { length as f32 / PACE } else { 0.0 },
                    age: 0.0,
                    offset: i as f32 * 1.3,
                },
            ));
        }
    });
}

pub(super) fn move_faces(time: Res<Time>, mut faces: Query<(&mut Face, &mut ImageNode)>) {
    for (mut face, mut picture) in &mut faces {
        face.age += time.delta_secs();
        face.speaks_for -= time.delta_secs();
        let image = &face.expressions[face.expression() as usize];
        if picture.image != *image {
            picture.image = image.clone();
        }
    }
}

/// What somebody says, below their name unless it is already there.
pub(super) fn said_aloud(panel: &mut ChildSpawnerCommands, speech: &Speech, is_named: bool) {
    let (colour, side) = match speech.speaker {
        Speaker::Person(_) => (GOLD, AlignSelf::FlexStart),
        Speaker::Hero(..) => (BLUE, AlignSelf::FlexEnd),
    };
    if is_named {
        panel.spawn((
            text(&speech.name, 18.0, colour, Justify::Left),
            Node {
                align_self: side,
                flex_shrink: 0.0,
                margin: UiRect::bottom(px(4)),
                ..default()
            },
        ));
    }
    panel.spawn((
        text(&speech.text, 20.0, PALE, Justify::Left),
        Node {
            width: percent(100),
            flex_shrink: 0.0,
            margin: UiRect::bottom(px(12)),
            ..default()
        },
    ));
}

/// Which quest a conversation is about, in the corner where it is in nobody's way.
pub(super) fn quest_plate(panel: &mut ChildSpawnerCommands, about: &str) {
    panel
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: px(-30),
            left: px(0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(4)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.045, 0.05, 0.075, 0.93)),
            ))
            .with_child(text(about, 14.0, DIM, Justify::Center));
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(speaks_for: f32, age: f32) -> Face {
        Face {
            expressions: default(),
            speaks_for,
            age,
            offset: 0.0,
        }
    }

    #[test]
    fn only_whoever_speaks_moves_their_mouth_and_everybody_blinks() {
        let seen = |speaks_for: f32| -> Vec<_> {
            let ages = (0..80).map(|step| step as f32 * 0.05);
            ages.map(|age| face(speaks_for, age).expression()).collect()
        };
        let (speaker, listener) = (seen(9.0), seen(0.0));
        assert!(speaker.contains(&Expression::Speaking));
        assert!(speaker.contains(&Expression::Listening));
        assert!(!listener.contains(&Expression::Speaking));
        assert!(listener.contains(&Expression::Blinking));
    }

    #[test]
    fn expressions_are_kept_in_their_own_order() {
        for (i, expression) in Expression::ALL.into_iter().enumerate() {
            assert_eq!(expression as usize, i);
        }
    }
}
