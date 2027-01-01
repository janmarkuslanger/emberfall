//! How the hero carries their weapon: on the back while nothing is going on, in the hand when there
//! is trouble, and through the blow in a strike.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::weapon::WeaponKind;

use crate::actor::Actor;
use crate::art::{Art, BOW_GRIP, DRAWN_BOW_GRIP};
use crate::player::Player;
use crate::{Play, Session};

/// How long a blow takes to see, from the first movement until the weapon is back.
pub const SWING_SECONDS: f32 = 0.26;
/// The share of it in which the blade cuts. The rest brings it back.
const CUT: f32 = 0.55;
/// Where the hands are, from the middle of the feet.
const HAND: Vec2 = Vec2::new(6.5, 9.0);
const SHOULDER: Vec2 = Vec2::new(0.0, 10.5);
/// How far the hand is from the shoulder in a blow.
const ARM: f32 = 5.5;

/// The picture of an equipped weapon. The second hand is only visible with twin swords.
#[derive(Component)]
pub struct Hand {
    second: bool,
}

impl Hand {
    pub fn pair() -> [(Self, Sprite, Anchor, Transform); 2] {
        [false, true].map(|second| {
            (
                Self { second },
                Sprite::default(),
                Anchor::CENTER_LEFT,
                Transform::default(),
            )
        })
    }
}

/// What the hero does with a weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stance {
    /// Carried, with the hands free.
    Stowed,
    Ready,
    /// In a blow or shot towards a direction, from 0 at its beginning to 1 at its end.
    Striking(Vec2, f32),
}

/// Where a weapon is. Its picture points to the right, with the grip on the left.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hold {
    grip: Vec2,
    angle: f32,
    in_front: bool,
}

/// `facing` is where the hero looks, `side` 1 for the hand on that side and -1 for the other.
fn hold(kind: WeaponKind, stance: Stance, facing: Vec2, side: f32) -> Hold {
    let side = side * if facing.x < 0.0 { -1.0 } else { 1.0 };
    let from_behind = facing.y > facing.x.abs();
    // Leaning outwards from upright.
    let upright = |lean: f32| FRAC_PI_2 - side * lean;
    let hand = Vec2::new(side * HAND.x, HAND.y);
    let ready = Hold {
        grip: match kind {
            WeaponKind::Bow => hand + Vec2::X * side * 1.5,
            _ => hand,
        },
        angle: match kind {
            WeaponKind::Bow if side < 0.0 => PI,
            WeaponKind::Bow => 0.0,
            WeaponKind::Magic(_) => upright(0.3),
            _ => upright(0.55),
        },
        in_front: !from_behind,
    };
    match (kind, stance) {
        // A wand is never put away; there is always a use for some light.
        (WeaponKind::Magic(_), Stance::Striking(_, done)) => Hold {
            angle: upright(0.3 + 0.5 * (done * PI).sin()),
            ..ready
        },
        (_, Stance::Ready) | (WeaponKind::Magic(_), Stance::Stowed) => ready,
        (WeaponKind::Bow, Stance::Stowed) => Hold {
            grip: Vec2::new(-side * 7.5, 14.0),
            angle: if side < 0.0 { -0.35 } else { PI + 0.35 },
            in_front: from_behind,
        },
        // The hilt looks over the shoulder, the point down past the other hip.
        (_, Stance::Stowed) => Hold {
            grip: Vec2::new(side * 7.0, 19.0),
            angle: -FRAC_PI_2 - side * 0.65,
            in_front: from_behind,
        },
        (WeaponKind::Bow, Stance::Striking(aim, _)) => Hold {
            grip: SHOULDER + aim * 9.0,
            angle: aim.to_angle(),
            in_front: aim.y < 0.5,
        },
        (_, Stance::Striking(aim, done)) => {
            let reach = if kind == WeaponKind::TwoHanded {
                1.45
            } else {
                1.2
            };
            let begins = aim.to_angle() + side * reach;
            let ends = aim.to_angle() - side * reach;
            if done < CUT {
                // Fast at first, as if the weight of the blade pulled it along.
                let left = 1.0 - done / CUT;
                let angle = begins + (ends - begins) * (1.0 - left * left);
                let direction = Vec2::from_angle(angle);
                return Hold {
                    grip: SHOULDER + direction * ARM,
                    angle,
                    in_front: direction.y < 0.5,
                };
            }
            let back = (done - CUT) / (1.0 - CUT);
            let back = back * back * (3.0 - 2.0 * back);
            let turn = (ready.angle - ends + PI).rem_euclid(2.0 * PI) - PI;
            let from = SHOULDER + Vec2::from_angle(ends) * ARM;
            Hold {
                grip: from.lerp(ready.grip, back),
                angle: ends + turn * back,
                in_front: ready.in_front,
            }
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, hold_weapon.in_set(Play::Present));
}

fn hold_weapon(
    session: Res<Session>,
    art: Res<Art>,
    player: Single<(&Player, &Actor)>,
    mut hands: Query<(&Hand, &mut Sprite, &mut Transform)>,
) {
    let (player, actor) = *player;
    let weapon = session.hero.equipped;
    let kind = weapon.stats().kind;
    for (hand, mut sprite, mut transform) in &mut hands {
        let hidden = hand.second && kind != WeaponKind::TwinBlades;
        sprite.color.set_alpha(if hidden { 0.0 } else { 1.0 });
        if hidden {
            continue;
        }
        let stance = player.stance(kind, hand.second);
        let is_drawn = player.draws_bow() && matches!(stance, Stance::Striking(..));
        let (image, grip) = match kind {
            WeaponKind::Bow if is_drawn => (&art.drawn_bows[&weapon], DRAWN_BOW_GRIP),
            WeaponKind::Bow => (&art.weapons[&weapon], BOW_GRIP),
            _ => (&art.weapons[&weapon], 2.0),
        };
        if sprite.image != *image {
            sprite.image = image.clone();
        }
        let side = if hand.second { -1.0 } else { 1.0 };
        let hold = hold(kind, stance, actor.facing(), side);
        let turn = Quat::from_rotation_z(hold.angle);
        // The picture hangs on its left edge, the hero holds it a little further in.
        let edge = hold.grip - Vec2::from_angle(hold.angle) * grip;
        // The whole body sinks a little with every stride.
        let bob = if actor.is_walking() {
            Vec2::Y
        } else {
            Vec2::ZERO
        };
        let layer = if hold.in_front { 0.0002 } else { -0.0002 };
        *transform = Transform::from_translation((edge - bob).extend(layer)).with_rotation(turn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLADES: [WeaponKind; 3] = [
        WeaponKind::OneHanded,
        WeaponKind::TwoHanded,
        WeaponKind::TwinBlades,
    ];

    fn gap(a: Hold, b: Hold) -> f32 {
        let point = |hold: Hold| hold.grip + Vec2::from_angle(hold.angle) * 15.0;
        point(a).distance(point(b))
    }

    #[test]
    fn a_weapon_in_hand_stays_where_it_is_when_only_the_aim_wanders() {
        for kind in BLADES.into_iter().chain([WeaponKind::Bow]) {
            let first = hold(kind, Stance::Ready, Vec2::new(1.0, 0.2), 1.0);
            let second = hold(kind, Stance::Ready, Vec2::new(0.6, -0.7), 1.0);
            assert_eq!(first, second);
        }
    }

    #[test]
    fn it_is_held_on_the_side_the_hero_looks_to_and_hidden_by_their_back() {
        let right = hold(WeaponKind::OneHanded, Stance::Ready, Vec2::X, 1.0);
        let left = hold(WeaponKind::OneHanded, Stance::Ready, Vec2::NEG_X, 1.0);
        assert!(right.grip.x > 0.0 && left.grip.x < 0.0);
        assert!(right.in_front);
        let away = hold(WeaponKind::OneHanded, Stance::Ready, Vec2::Y, 1.0);
        assert!(!away.in_front);
        // On the back it is the other way round.
        for kind in [WeaponKind::Bow, WeaponKind::TwoHanded] {
            assert!(!hold(kind, Stance::Stowed, Vec2::NEG_Y, 1.0).in_front);
            assert!(hold(kind, Stance::Stowed, Vec2::Y, 1.0).in_front);
        }
    }

    #[test]
    fn a_blow_passes_through_the_aim_and_ends_in_the_hand_without_a_jump() {
        for kind in BLADES {
            for (aim, side) in [(Vec2::X, 1.0), (Vec2::NEG_X, 1.0), (Vec2::NEG_Y, -1.0)] {
                let at = |done| hold(kind, Stance::Striking(aim, done), aim, side);
                let steps: Vec<_> = (0..=100).map(|i| at(i as f32 / 100.0)).collect();
                let hits = |hold: &Hold| Vec2::from_angle(hold.angle).dot(aim) > 0.99;
                assert!(steps.iter().any(hits), "{kind:?} {aim}");
                assert!(steps.windows(2).all(|pair| gap(pair[0], pair[1]) < 4.0));
                let ready = hold(kind, Stance::Ready, aim, side);
                assert!(gap(steps[100], ready) < 0.1, "{kind:?} {aim}");
            }
        }
    }

    #[test]
    fn a_bow_points_at_the_target() {
        for aim in [Vec2::X, Vec2::NEG_Y, Vec2::new(-0.6, 0.8)] {
            let hold = hold(WeaponKind::Bow, Stance::Striking(aim, 0.5), aim, 1.0);
            assert!(Vec2::from_angle(hold.angle).dot(aim) > 0.999);
        }
    }
}
