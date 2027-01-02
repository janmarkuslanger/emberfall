//! The fallen, as they lie around until the wilds have taken them back.

use std::collections::HashSet;

use bevy::prelude::*;
use emberfall_core::adventure::Spoil;
use emberfall_core::remains::Remains;

use crate::art::{Art, Canvas, blood_of};
use crate::foes::scale_of;
use crate::folk::Interactable;
use crate::light::Light;
use crate::{Land, Play, Scene, Session};

/// Flat on the ground, below everybody who is still on their feet.
const DEPTH: f32 = 1.5;

/// The body with a number.
#[derive(Component)]
struct Corpse(u32);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, lay_out.in_set(Play::Resolve));
}

/// What lies in the world is what the adventure knows of, and can be searched as long as there is
/// something on it.
fn lay_out(
    mut commands: Commands,
    art: Res<Art>,
    session: Res<Session>,
    land: Res<Land>,
    mut images: ResMut<Assets<Image>>,
    corpses: Query<(Entity, &Corpse, Has<Interactable>, Has<Light>)>,
) {
    let mut known = HashSet::new();
    for (entity, corpse, is_open, glows) in &corpses {
        known.insert(corpse.0);
        let Some(body) = session.body(corpse.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        if is_open && !session.is_worth_searching(body) {
            commands.entity(entity).remove::<Interactable>();
        }
        if glows && session.letter_of(body).is_none() {
            commands.entity(entity).remove::<Light>();
        }
    }
    for body in session.remains().filter(|body| body.area == land.id()) {
        if known.contains(&body.id) {
            continue;
        }
        let (x, y) = body.position;
        let mut corpse = commands.spawn((
            DespawnOnExit(Scene::World),
            Corpse(body.id),
            Sprite {
                image: picture(body, &art, &mut images),
                flip_x: body.id % 2 == 1,
                ..default()
            },
            Transform::from_xyz(x, y, DEPTH)
                .with_scale(Vec2::splat(scale_of(body.foe)).extend(1.0)),
        ));
        if session.is_worth_searching(body) {
            corpse.insert(Interactable::Remains(body.id));
        }
        // Something white sticks out.
        if session.letter_of(body).is_some() {
            corpse.insert(Light::flickering(44.0, [255, 214, 140]));
        }
    }
}

/// Few people turn on the hero, so what is left of them is only drawn when it is needed.
fn picture(body: &Remains, art: &Art, images: &mut Assets<Image>) -> Handle<Image> {
    let standing = body.person.map(|person| art.people[&person].pose(false, 0));
    let drawn = standing
        .and_then(|image| Canvas::from_image(images.get(&image)?))
        .map(|figure| figure.lying_down(blood_of(body.foe)));
    match drawn {
        Some(figure) => images.add(figure.into_figure()),
        None => art.fallen[&body.foe].clone(),
    }
}

/// A spoil as the hero would name it, such as "12 gold".
pub fn describe(spoil: Spoil) -> String {
    let several = |count: u32, what: &str| {
        let many = if count == 1 { "" } else { "s" };
        format!("{count} {what}{many}")
    };
    match spoil {
        Spoil::Gold(gold) => format!("{gold} gold"),
        Spoil::HealthPotions(count) => several(count, "health potion"),
        Spoil::ManaPotions(count) => several(count, "mana potion"),
        Spoil::Ore(ore) => format!("{ore} ember ore"),
        Spoil::Hides(count) => several(count, "bear hide"),
        Spoil::Trophies(trophy, count) => trophy.several(count),
        Spoil::Weapon(weapon) => weapon.stats().name.into(),
    }
}
