//! The horse of the hero, and the hero on its back.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::horse::Breed;

use crate::actor::{animate, depth, shadow};
use crate::art::{APRON, Art, SADDLE, View};
use crate::folk::Interactable;
use crate::player::Player;
use crate::{Play, Scene, Session};

/// The horse is drawn behind whoever rides it, and its near side in front of them.
const BEHIND: f32 = 0.0008;
const IN_FRONT: f32 = 0.0016;
/// World units between two steps of a gallop.
const LEAP: f32 = 19.0;
/// What is left of the saddle under a rider in the middle of a leap.
const BOUNCE: f32 = 1.0;

/// The horse of the hero.
#[derive(Component)]
pub struct Steed {
    breed: Breed,
    view: View,
    /// How far it has come since it stood still.
    way: f32,
}

/// The side of the horse that hides the far leg of its rider.
#[derive(Component)]
struct Flank;

/// How far above the ground somebody is.
#[derive(Component, Clone, Copy, Default, PartialEq)]
pub struct Raised(pub f32);

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (saddle, carry)
            .chain()
            .after(animate)
            .before(crate::held::hold_weapon)
            .in_set(Play::Present),
    );
}

/// Brings the horse into view as soon as it is on the same map as the hero.
fn saddle(
    mut commands: Commands,
    art: Res<Art>,
    session: Res<Session>,
    steeds: Query<(Entity, &Steed)>,
) {
    let here = session.horse().filter(|(_, area, _)| *area == session.area);
    let breed = here.map(|(breed, ..)| breed);
    for (entity, steed) in &steeds {
        if Some(steed.breed) == breed {
            return;
        }
        commands.entity(entity).despawn();
    }
    let Some(breed) = breed else { return };
    let tack = &art.steeds[breed as usize];
    commands
        .spawn((
            DespawnOnExit(Scene::World),
            Steed {
                breed,
                view: View::Side,
                way: 0.0,
            },
            Interactable::Steed(breed),
            Sprite::from_image(tack.pose(View::Side, 0)),
            Anchor::BOTTOM_CENTER,
            Transform::default(),
        ))
        .with_children(|parent| {
            let (sprite, mut place) = shadow(&art, 30.0);
            place.translation.y += APRON;
            parent.spawn((sprite, place));
            parent.spawn((
                Flank,
                Sprite::from_image(tack.flank.clone()),
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, 0.0, IN_FRONT),
                Visibility::Hidden,
            ));
        });
}

/// Keeps the horse where it is, and under the hero while they ride.
fn carry(
    time: Res<Time>,
    art: Res<Art>,
    session: Res<Session>,
    mut player: Single<(&Player, &mut Anchor, &mut Raised, &Sprite), Without<Steed>>,
    images: Res<Assets<Image>>,
    mut steeds: Query<(&mut Steed, &Children, &mut Transform, &mut Sprite), Without<Player>>,
    mut flanks: Query<
        (&mut Sprite, &mut Visibility),
        (With<Flank>, Without<Steed>, Without<Player>),
    >,
) {
    let (player, anchor, raised, rider) = &mut *player;
    let is_ridden = session.is_riding();
    let mut height = 0.0;
    let Some((_, _, (x, y))) = session.horse() else {
        return;
    };
    for (mut steed, children, mut transform, mut sprite) in &mut steeds {
        let course = if is_ridden {
            player.course()
        } else {
            Vec2::ZERO
        };
        if course == Vec2::ZERO {
            steed.way = 0.0;
        } else {
            steed.way += course.length() * time.delta_secs();
            steed.view = match () {
                () if course.x.abs() >= 0.9 * course.y.abs() => View::Side,
                () if course.y < 0.0 => View::Front,
                () => View::Back,
            };
            if course.x != 0.0 {
                sprite.flip_x = course.x < 0.0;
            }
        }
        if !is_ridden {
            steed.view = View::Side;
        }
        let step = if steed.way == 0.0 {
            0
        } else {
            1 + (steed.way / LEAP) as usize % 2
        };
        let image = art.steeds[steed.breed as usize].pose(steed.view, step);
        if sprite.image != image {
            sprite.image = image;
        }
        // Seen from the side, the rider sits in the middle of it; otherwise it hides their legs.
        let is_sideways = steed.view == View::Side;
        let z = depth(y)
            + if is_sideways || !is_ridden {
                -BEHIND
            } else {
                BEHIND
            };
        transform.set_if_neq(Transform::from_xyz(x, y - APRON, z));
        for child in children {
            if let Ok((mut flank, mut visibility)) = flanks.get_mut(*child) {
                flank.flip_x = sprite.flip_x;
                visibility.set_if_neq(if is_ridden && is_sideways {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        if is_ridden {
            height = SADDLE + if step == 1 { BOUNCE } else { 0.0 };
        }
    }
    raised.set_if_neq(Raised(height));
    // The picture goes up, while the hero stays where the horse stands.
    let tall = images
        .get(&rider.image)
        .map_or(1.0, |image| image.height() as f32);
    anchor.set_if_neq(Anchor(Vec2::new(0.0, -0.5 - height / tall)));
}
