//! What is heard and seen of those who sell things.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};
use bevy::text::TextBounds;
use emberfall_core::people::PersonId;
use emberfall_core::trade::Trade;

use crate::art::Art;
use crate::folk::QuestMark;
use crate::player::Player;
use crate::routines::{Commute, gather};
use crate::{Dice, Play, Scene};

/// From how far away the hero hears somebody shout.
const EARSHOT: f32 = 190.0;
/// Seconds for which a cry hangs in the air, and between two of them.
const CRY_LASTS: f32 = 3.6;
const SILENCE: (f32, f32) = (2.0, 6.0);
/// Just above the cloth of a stall, seen from the feet of whoever stands behind it.
const OVER_THE_STALL: f32 = 45.0;
/// Above everything that stands, and below the darkness.
const IN_THE_AIR: f32 = 8.0;
/// Letters are drawn large and scaled down, so that the zoom of the camera does not blur them.
const LETTERS: f32 = 34.0;
const SCALE: f32 = 0.2;
/// How wide a cry gets before it goes on in the next line.
const LINE: f32 = 118.0;

/// Somebody who stands behind a stall and shouts about it.
#[derive(Component)]
pub struct Hawker(pub Trade);

/// Words in the air, with the seconds that are left.
#[derive(Component)]
struct Cry(f32);

/// Seconds until somebody shouts again.
#[derive(Resource, Default)]
struct Silence(f32);

/// A sign over the head of somebody who sells what a hero can use.
#[derive(Component)]
struct Sign(PersonId);

pub fn plugin(app: &mut App) {
    app.init_resource::<Silence>()
        .add_systems(OnEnter(Scene::World), |mut silence: ResMut<Silence>| {
            silence.0 = SILENCE.0
        })
        .add_systems(Update, cry_out.after(gather).in_set(Play::Act))
        .add_systems(Update, (fade, hide_signs).in_set(Play::Present));
}

/// Hangs a sign over the head of whoever sells what a hero can use.
pub fn hang_sign(parent: &mut ChildSpawnerCommands, art: &Art, person: PersonId) {
    let info = person.info();
    let sign = if !info.wares.is_empty() {
        &art.weapon_sign
    } else if info.potions {
        &art.potion_sign
    } else {
        return;
    };
    parent.spawn((
        Sign(person),
        Sprite::from_image(sign.clone()),
        Transform::from_xyz(0.0, 34.0, 0.9).with_scale(Vec3::new(0.85, 0.85, 1.0)),
    ));
}

/// Quests are more urgent than wares.
fn hide_signs(marks: Query<(&QuestMark, &Text2d)>, mut signs: Query<(&Sign, &mut Visibility)>) {
    for (sign, mut visibility) in &mut signs {
        let mut marks = marks.iter();
        let is_covered = marks.any(|(mark, text)| mark.0 == sign.0 && !text.0.is_empty());
        visibility.set_if_neq(if is_covered {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Every now and then, somebody close to the hero praises what they sell.
fn cry_out(
    mut commands: Commands,
    time: Res<Time>,
    mut silence: ResMut<Silence>,
    mut dice: ResMut<Dice>,
    player: Single<&Transform, With<Player>>,
    hawkers: Query<(Entity, &Hawker, &Transform), Without<Commute>>,
) {
    silence.0 -= time.delta_secs();
    if silence.0 > 0.0 {
        return;
    }
    let hero = player.translation.truncate();
    let mut near: Vec<_> = hawkers
        .iter()
        .filter(|(.., at)| at.translation.truncate().distance(hero) < EARSHOT)
        .map(|(entity, hawker, _)| (entity, hawker.0))
        .collect();
    near.sort_by_key(|(entity, _)| *entity);
    let Some((hawker, trade)) = pick(&near, &mut dice) else {
        return;
    };
    let Some(cry) = pick(&trade.cries(), &mut dice) else {
        return;
    };
    silence.0 = CRY_LASTS + dice.range(SILENCE.0, SILENCE.1);
    commands.entity(hawker).with_child((
        Cry(CRY_LASTS),
        Text2d::new(cry),
        TextFont {
            font_size: FontSize::Px(LETTERS),
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.96, 0.86)),
        TextLayout::justify(Justify::Center),
        TextBounds::new_horizontal(LINE / SCALE),
        Text2dShadow {
            offset: Vec2::new(3.0, -3.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.9),
        },
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(0.0, OVER_THE_STALL, IN_THE_AIR).with_scale(Vec3::splat(SCALE)),
    ));
}

fn pick<T: Copy>(from: &[T], dice: &mut Dice) -> Option<T> {
    let number = dice.range(0.0, from.len() as f32) as usize;
    from.get(number.min(from.len().saturating_sub(1))).copied()
}

fn fade(
    mut commands: Commands,
    time: Res<Time>,
    mut cries: Query<(Entity, &mut Cry, &mut TextColor, &mut Text2dShadow)>,
) {
    for (entity, mut cry, mut colour, mut shadow) in &mut cries {
        cry.0 -= time.delta_secs();
        let strength = (cry.0 * 2.5).clamp(0.0, 1.0);
        colour.0.set_alpha(strength);
        shadow.color.set_alpha(0.9 * strength);
        if cry.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
