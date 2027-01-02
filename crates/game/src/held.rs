//! How people and foes carry their weapons: on the back while nothing is going on, in the hand when there
//! is trouble, and through the blow in a strike.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::weapon::{WeaponId, WeaponKind};

use crate::Play;
use crate::actor::Actor;
use crate::art::{Art, BOW_GRIP, DRAWN_BOW_GRIP};
use crate::steed::Raised;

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

/// Gives somebody a weapon to be seen with.
pub fn arm(figure: &mut EntityCommands, weapon: WeaponId) {
    figure.insert(Armed::with(weapon));
    for second in [false, true] {
        figure.with_child((
            Hand { second },
            Sprite::default(),
            Anchor::CENTER_LEFT,
            Transform::default(),
        ));
    }
}

/// Somebody who carries a weapon, and what they do with it. Needs a `Hand` among its children.
#[derive(Component, Clone, Copy)]
pub struct Armed {
    pub weapon: WeaponId,
    /// For the first and the second hand.
    pub stances: [Stance; 2],
    /// Whether an arrow is on the string of a raised bow.
    pub is_drawn: bool,
}

impl Armed {
    fn with(weapon: WeaponId) -> Self {
        Self {
            weapon,
            stances: [Stance::Stowed; 2],
            is_drawn: false,
        }
    }

    /// Shows somebody who attacks at intervals: `windup` is how far they are in raising the
    /// weapon, from 0 to 1, and `since` the seconds since the last attack.
    pub fn attack(&mut self, aim: Vec2, windup: Option<f32>, since: f32, is_wary: bool) {
        let kind = self.weapon.stats().kind;
        self.is_drawn = windup.is_some();
        let stance = match (kind, windup) {
            (WeaponKind::Bow, Some(_)) => Stance::Striking(aim, 0.0),
            (WeaponKind::Magic(_), Some(done)) => Stance::Striking(aim, done / 2.0),
            (_, Some(done)) => Stance::Raising(aim, done),
            (WeaponKind::Magic(_), None) if since < SWING_SECONDS => {
                Stance::Striking(aim, 0.5 + since / SWING_SECONDS / 2.0)
            }
            (_, None) if since < SWING_SECONDS => Stance::Striking(aim, since / SWING_SECONDS),
            _ if is_wary => Stance::Ready,
            _ => Stance::Stowed,
        };
        self.stances = [stance; 2];
    }
}

/// What somebody does with a weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stance {
    /// On the back, with the hands free.
    Stowed,
    Ready,
    /// Lifting a blade for a blow towards a direction, from 0 to 1.
    Raising(Vec2, f32),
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

/// `facing` is where they look, `hand_side` 1 for the hand on that side and -1 for the other.
fn hold(kind: WeaponKind, stance: Stance, facing: Vec2, hand_side: f32) -> Hold {
    let side = hand_side * if facing.x < 0.0 { -1.0 } else { 1.0 };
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
        (WeaponKind::Bow | WeaponKind::Magic(_), Stance::Raising(..)) => ready,
        (_, Stance::Raising(aim, done)) => {
            let raised = hold(kind, Stance::Striking(aim, 0.0), facing, hand_side);
            let turn = (raised.angle - ready.angle + PI).rem_euclid(2.0 * PI) - PI;
            Hold {
                grip: ready.grip.lerp(raised.grip, done),
                angle: ready.angle + turn * done,
                ..raised
            }
        }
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

pub fn hold_weapon(
    art: Res<Art>,
    figures: Query<(&Armed, &Actor, &Children, Option<&Raised>)>,
    mut hands: Query<(&Hand, &mut Sprite, &mut Transform)>,
) {
    for (armed, actor, children, raised) in &figures {
        let height = raised.map_or(0.0, |raised| raised.0);
        for child in children {
            if let Ok((hand, sprite, transform)) = hands.get_mut(*child) {
                show(armed, actor, height, hand, &art, sprite, transform);
            }
        }
    }
}

fn show(
    armed: &Armed,
    actor: &Actor,
    height: f32,
    hand: &Hand,
    art: &Art,
    mut sprite: Mut<Sprite>,
    mut transform: Mut<Transform>,
) {
    let weapon = armed.weapon;
    let kind = weapon.stats().kind;
    let hidden = hand.second && kind != WeaponKind::TwinBlades;
    sprite.color.set_alpha(if hidden { 0.0 } else { 1.0 });
    if hidden {
        return;
    }
    let stance = armed.stances[hand.second as usize];
    let is_drawn = armed.is_drawn && matches!(stance, Stance::Striking(..));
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
    let hand = edge - bob + Vec2::new(0.0, height);
    *transform = Transform::from_translation(hand.extend(layer)).with_rotation(turn);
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

    #[test]
    fn raising_a_blade_leads_from_the_hand_into_the_blow() {
        for kind in BLADES {
            for aim in [Vec2::X, Vec2::NEG_X, Vec2::NEG_Y] {
                let at = |stance| hold(kind, stance, aim, 1.0);
                let ready = at(Stance::Ready);
                let blow = at(Stance::Striking(aim, 0.0));
                assert!(gap(at(Stance::Raising(aim, 0.0)), ready) < 0.1);
                assert!(gap(at(Stance::Raising(aim, 1.0)), blow) < 0.1);
            }
        }
    }

    #[test]
    fn whoever_attacks_raises_strikes_and_lowers_the_weapon() {
        let stance = |weapon, windup, since, is_wary| {
            let mut armed = Armed::with(weapon);
            armed.attack(Vec2::X, windup, since, is_wary);
            (armed.stances[0], armed.is_drawn)
        };
        let sword = WeaponId::IronSword;
        assert_eq!(stance(sword, None, 9.0, false).0, Stance::Stowed);
        assert_eq!(stance(sword, None, 9.0, true).0, Stance::Ready);
        let raising = Stance::Raising(Vec2::X, 0.5);
        assert_eq!(stance(sword, Some(0.5), 9.0, true).0, raising);
        let blow = Stance::Striking(Vec2::X, 0.5);
        assert_eq!(stance(sword, None, SWING_SECONDS / 2.0, true).0, blow);
        let (bow, is_drawn) = stance(WeaponId::HuntingBow, Some(0.5), 9.0, true);
        assert!(is_drawn && matches!(bow, Stance::Striking(..)));
    }
}
