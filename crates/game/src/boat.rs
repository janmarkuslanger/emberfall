//! Boats at their piers, and the one that the hero sits in.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::places::PlaceId;
use emberfall_core::world::AreaId;

use crate::actor::{animate, standing_at};
use crate::art::Art;
use crate::folk::Interactable;
use crate::player::Player;
use crate::{Play, Scene, Session};

/// How deep the hero sits in a boat.
const DEPTH: f32 = 5.0;
/// The hull is drawn behind whoever sits in it, and its near side in front of them.
const BEHIND: f32 = 0.0008;
const IN_FRONT: f32 = 0.0016;

/// A boat, by its harbour.
#[derive(Component)]
pub struct Boat(pub PlaceId);

/// The side of a boat that hides the feet of whoever sits in it.
#[derive(Component)]
struct NearSide;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::World), moor).add_systems(
        Update,
        (
            (|mut session: ResMut<Session>| session.fetch_boats()).in_set(Play::Act),
            float.after(animate).in_set(Play::Present),
        ),
    );
}

fn moor(mut commands: Commands, art: Res<Art>, session: Res<Session>) {
    if session.area != AreaId::Outdoors {
        return;
    }
    for (harbour, (x, y)) in session.boats() {
        commands
            .spawn((
                DespawnOnExit(Scene::World),
                Boat(harbour),
                Interactable::Boat(harbour),
                Sprite::from_image(art.boat.clone()),
                Anchor::BOTTOM_CENTER,
                standing_at(x, y - DEPTH),
            ))
            .with_child((
                NearSide,
                Sprite::from_image(art.boat_side.clone()),
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, 0.0, IN_FRONT),
            ));
    }
}

/// Keeps every boat where it is, and the one with the hero in it under them.
fn float(
    time: Res<Time>,
    session: Res<Session>,
    player: Single<&Player>,
    mut boats: Query<(&Boat, &Children, &mut Transform, &mut Sprite), Without<NearSide>>,
    mut sides: Query<&mut Sprite, With<NearSide>>,
) {
    let places: Vec<_> = session.boats().collect();
    for (boat, children, mut transform, mut sprite) in &mut boats {
        let Some((_, (x, y))) = places.iter().find(|(harbour, _)| *harbour == boat.0) else {
            continue;
        };
        // Water never lies still.
        let bob = (time.elapsed_secs() * 1.9 + *x * 0.01).sin() * 0.6;
        let mut place = standing_at(*x, *y - DEPTH + bob);
        let is_steered = session.aboard() == Some(boat.0);
        place.translation.z = crate::actor::depth(*y) - BEHIND;
        transform.set_if_neq(place);
        let course = player.course();
        if is_steered && course.x != 0.0 {
            sprite.flip_x = course.x < 0.0;
        }
        for child in children {
            if let Ok(mut side) = sides.get_mut(*child) {
                side.flip_x = sprite.flip_x;
            }
        }
    }
}
