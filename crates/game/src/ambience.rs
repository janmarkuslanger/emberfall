//! The camera, the passing of day and night, and snowfall.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use emberfall_core::daytime::Daytime;
use emberfall_core::world::{AreaId, TILE, Weather, tile_at};

use crate::hud::Toasts;
use crate::player::Player;
use crate::{Land, Play, Scene, Session};

/// World units visible from top to bottom.
pub const VIEW_HEIGHT: f32 = 240.0;
const FLAKES: usize = 110;
const FLAKE_AREA: Vec2 = Vec2::new(520.0, 280.0);

#[derive(Component)]
struct Flake {
    velocity: Vec2,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(Color::srgb_u8(9, 10, 16)))
        .add_systems(Startup, spawn_camera)
        .add_systems(OnEnter(Scene::World), spawn_weather)
        .add_systems(Update, (follow_hero, pass_time, snow).in_set(Play::Present));
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: VIEW_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn spawn_weather(mut commands: Commands) {
    for i in 0..FLAKES {
        let scatter = |salt| emberfall_core::noise::hash_unit(salt, i as i32, 0);
        let at = (Vec2::new(scatter(1), scatter(2)) - 0.5) * FLAKE_AREA;
        commands.spawn((
            DespawnOnExit(Scene::World),
            Flake {
                velocity: Vec2::new(-14.0 - 16.0 * scatter(3), -24.0 - 26.0 * scatter(4)),
            },
            Sprite::from_color(
                Color::srgba(1.0, 1.0, 1.0, 0.0),
                Vec2::splat(1.0 + scatter(5)),
            ),
            Transform::from_translation(at.extend(30.0)),
        ));
    }
}

pub fn follow_hero(
    land: Res<Land>,
    player: Single<&Transform, (With<Player>, Without<Camera>)>,
    mut camera: Single<&mut Transform, With<Camera>>,
) {
    let (width, height) = land.size();
    // Half the width of a 16:9 view.
    let half = Vec2::new(VIEW_HEIGHT * 8.0 / 9.0, VIEW_HEIGHT / 2.0);
    camera.translation.x = keep_inside(player.translation.x, half.x, width as f32 * TILE);
    camera.translation.y = keep_inside(player.translation.y + 10.0, half.y, height as f32 * TILE);
}

/// Keeps a view within an area, or centred on one that is smaller than the view.
fn keep_inside(at: f32, half_view: f32, size: f32) -> f32 {
    if size <= 2.0 * half_view {
        size / 2.0
    } else {
        at.clamp(half_view, size - half_view)
    }
}

fn pass_time(time: Res<Time>, mut session: ResMut<Session>, mut toasts: ResMut<Toasts>) {
    let before = session.daytime();
    session.pass_time(time.delta_secs());
    let now = session.daytime();
    // Nobody sees the sky from the bottom of a cave.
    if now == before || matches!(session.area, AreaId::Cave(_)) {
        return;
    }
    match now {
        Daytime::Morning => toasts.push("The sun rises"),
        Daytime::Day => {}
        Daytime::Evening => toasts.push("The sun goes down"),
        Daytime::Night => toasts.push("Night falls. Doors are locked, and other things wake up"),
    }
}

/// Snow falls in the north, ash in the Ashlands.
fn snow(
    time: Res<Time>,
    session: Res<Session>,
    land: Res<Land>,
    camera: Single<&Transform, (With<Camera>, Without<Flake>)>,
    mut flakes: Query<(&Flake, &mut Transform, &mut Sprite)>,
) {
    let weather = land.weather(tile_at(session.position.0, session.position.1));
    let falling = weather != Weather::Clear;
    let centre = camera.translation.truncate();
    let corner = centre - FLAKE_AREA / 2.0;
    for (flake, mut transform, mut sprite) in &mut flakes {
        let moved = transform.translation.truncate() + flake.velocity * time.delta_secs();
        // Wrapping around the view makes a few flakes cover the whole world.
        let wrapped = corner + (moved - corner).rem_euclid(FLAKE_AREA);
        transform.translation = wrapped.extend(transform.translation.z);
        let alpha = sprite.color.alpha();
        let wanted = if falling { 0.8 } else { 0.0 };
        if falling {
            let grey = if weather == Weather::Ash { 0.45 } else { 1.0 };
            sprite.color = Color::srgba(grey, grey, grey, alpha);
        }
        sprite
            .color
            .set_alpha(alpha + (wanted - alpha) * (time.delta_secs() * 1.5).min(1.0));
    }
}
