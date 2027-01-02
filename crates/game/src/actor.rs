//! What all moving figures share: poses, walking animation and draw order.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::Play;
use crate::art::{Art, Poses};

/// Draw order of things standing on the ground: further south is drawn in front.
/// Stays between flat things on the ground (1) and the weather (30) everywhere in the world.
pub fn depth(y: f32) -> f32 {
    28.0 - y * 0.00045
}

/// Places something by the point where it touches the ground.
pub fn standing_at(x: f32, y: f32) -> Transform {
    Transform::from_xyz(x, y, depth(y))
}

#[derive(Component)]
pub struct Actor {
    poses: Poses,
    /// Current velocity; drives the stride and where the figure looks.
    pub velocity: Vec2,
    /// Direction to face while standing or fighting, overriding the walking direction.
    pub gaze: Option<Vec2>,
    stride: f32,
    /// Where the figure looked last.
    facing: Vec2,
}

impl Actor {
    pub fn new(poses: Poses) -> Self {
        Self {
            poses,
            velocity: Vec2::ZERO,
            gaze: None,
            stride: 0.0,
            facing: Vec2::NEG_Y,
        }
    }

    pub fn facing(&self) -> Vec2 {
        self.facing
    }

    pub fn is_walking(&self) -> bool {
        self.velocity.length() >= 5.0
    }

    /// The sprite, anchored at its feet, plus the figure itself.
    pub fn bundle(poses: Poses) -> (Sprite, Anchor, Self) {
        let sprite = Sprite::from_image(poses.pose(false, 0));
        (sprite, Anchor::BOTTOM_CENTER, Self::new(poses))
    }
}

pub fn shadow(art: &Art, width: f32) -> (Sprite, Transform) {
    (
        Sprite {
            image: art.shadow.clone(),
            custom_size: Some(Vec2::new(width, width * 0.38)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.5, -0.0005),
    )
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, animate.in_set(Play::Present));
}

pub fn animate(time: Res<Time>, mut actors: Query<(&mut Actor, &mut Sprite, &mut Transform)>) {
    for (mut actor, mut sprite, mut transform) in &mut actors {
        transform.translation.z = depth(transform.translation.y);
        let speed = actor.velocity.length();
        let step = if !actor.is_walking() {
            actor.stride = 0.0;
            0
        } else {
            actor.stride += time.delta_secs() * speed / 14.0;
            1 + actor.stride as usize % 2
        };
        let look = actor.gaze.unwrap_or(actor.velocity);
        if look.length_squared() < 0.01 {
            continue;
        }
        // Straight up or down, the figure stays turned to the side it was.
        let x = if look.x.abs() > 0.1 {
            sprite.flip_x = look.x < 0.0;
            look.x
        } else {
            actor.facing.x.signum() * 0.1
        };
        actor.facing = Vec2::new(x, look.y);
        let pose = actor.poses.pose(look.y > look.x.abs(), step);
        if sprite.image != pose {
            sprite.image = pose;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::world::{HEIGHT, TILE};

    #[test]
    fn things_stand_above_the_ground_and_below_the_weather_everywhere() {
        let north = HEIGHT as f32 * TILE;
        assert!(depth(north) > 2.0 && depth(0.0) < 30.0);
        assert!(depth(100.0) > depth(101.0), "further south is in front");
    }
}
