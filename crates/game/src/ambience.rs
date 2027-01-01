//! The camera, the passing of day and night, and snowfall.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use emberfall_core::adventure::DAY_LENGTH;
use emberfall_core::world::{Ground, SIZE, TILE, tile_at};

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
    player: Single<&Transform, (With<Player>, Without<Camera>)>,
    mut camera: Single<&mut Transform, With<Camera>>,
) {
    let edge = SIZE as f32 * TILE - VIEW_HEIGHT;
    camera.translation.x = player.translation.x.clamp(VIEW_HEIGHT, edge);
    camera.translation.y = (player.translation.y + 10.0).clamp(VIEW_HEIGHT / 2.0, edge);
}

fn pass_time(time: Res<Time>, mut session: ResMut<Session>) {
    session.clock = (session.clock + time.delta_secs()) % DAY_LENGTH;
}

/// Snow falls in the north, ash in the Ashlands.
fn snow(
    time: Res<Time>,
    session: Res<Session>,
    land: Res<Land>,
    camera: Single<&Transform, (With<Camera>, Without<Flake>)>,
    mut flakes: Query<(&Flake, &mut Transform, &mut Sprite)>,
) {
    let (x, y) = tile_at(session.position.0, session.position.1);
    // Roads and clearings have their own ground, so look at the surroundings as well.
    let around = |ground| {
        [(0, 0), (4, 0), (-4, 0), (0, 4), (0, -4)]
            .iter()
            .any(|(dx, dy)| land.ground(x + dx, y + dy) == ground)
    };
    let (snowing, ashfall) = (around(Ground::Snow), around(Ground::Ash));
    let centre = camera.translation.truncate();
    let corner = centre - FLAKE_AREA / 2.0;
    for (flake, mut transform, mut sprite) in &mut flakes {
        let moved = transform.translation.truncate() + flake.velocity * time.delta_secs();
        // Wrapping around the view makes a few flakes cover the whole world.
        let wrapped = corner + (moved - corner).rem_euclid(FLAKE_AREA);
        transform.translation = wrapped.extend(transform.translation.z);
        let alpha = sprite.color.alpha();
        let wanted = if snowing || ashfall { 0.8 } else { 0.0 };
        if snowing || ashfall {
            let grey = if ashfall { 0.45 } else { 1.0 };
            sprite.color = Color::srgba(grey, grey, grey, alpha);
        }
        sprite
            .color
            .set_alpha(alpha + (wanted - alpha) * (time.delta_secs() * 1.5).min(1.0));
    }
}
