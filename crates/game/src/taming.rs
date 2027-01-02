//! The rope: thrown like a shot, and what becomes of the beast that it catches.

use bevy::prelude::*;
use emberfall_core::belt::Usable;
use emberfall_core::skill::SkillId;

use crate::art::Art;
use crate::combat::{Roped, Shot, ShotKind, land_strikes};
use crate::controls::Controls;
use crate::foes::Foe;
use crate::hud::Toasts;
use crate::player::{CHEST_HEIGHT, Player, sees};
use crate::road::{Fellow, Who, join};
use crate::{Dice, Land, Play, Session};

const REACH: f32 = 105.0;
/// Seconds to coil the rope up again.
const COILING: f32 = 2.0;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, throw.in_set(Play::Act))
        .add_systems(Update, hold.after(land_strikes).in_set(Play::Resolve));
}

/// Throws the rope at the nearest beast in sight, or ahead if there is none.
fn throw(
    mut commands: Commands,
    time: Res<Time>,
    controls: Controls,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    mut toasts: ResMut<Toasts>,
    mut coiling: Local<f32>,
    player: Single<(&Player, &Transform)>,
    foes: Query<(&Foe, &Transform)>,
) {
    *coiling -= time.delta_secs();
    let used = controls.just_used(&session.hero.belt);
    if !used.contains(&Some(Usable::Rope)) || *coiling > 0.0 {
        return;
    }
    if !session.hero.knows(SkillId::Taming) {
        toasts.push("You have no rope. A hunter could teach you to tame beasts");
        return;
    }
    *coiling = COILING;
    let (player, place) = *player;
    let from = place.translation.truncate() + Vec2::Y * CHEST_HEIGHT;
    let direction = foes
        .iter()
        .filter(|(foe, _)| foe.kind.wildness().is_some())
        .map(|(foe, place)| foe.centre(place) - from)
        .filter(|way| way.length() < REACH && sees(&land, from, from + *way))
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .and_then(Vec2::try_normalize)
        .unwrap_or(player.aim());
    Shot::spawn(
        &mut commands,
        &art,
        ShotKind::Rope,
        from + direction * 8.0,
        direction,
        REACH,
        0.0,
        false,
    );
}

/// The beast gives in and follows, or it tears itself loose.
fn hold(
    mut commands: Commands,
    art: Res<Art>,
    mut caught: MessageReader<Roped>,
    mut session: ResMut<Session>,
    mut dice: ResMut<Dice>,
    mut toasts: ResMut<Toasts>,
    mut foes: Query<(&mut Foe, &Transform)>,
    fellows: Query<(Entity, &Fellow)>,
) {
    for Roped(beast) in caught.read() {
        let Ok((mut foe, place)) = foes.get_mut(*beast) else {
            continue;
        };
        // Slain in this very moment, or already on its way.
        if foe.health <= 0.0 || foe.running.is_some() {
            continue;
        }
        let stats = foe.stats();
        foe.alert = true;
        let share = foe.health / stats.health;
        if session.hero.taming_chance(foe.kind, share).is_none() {
            toasts.push(match foe.kind.wildness() {
                Some(_) => format!("{}: too wild for what you know about taming", stats.name),
                None => "The rope is of no use here".into(),
            });
            continue;
        }
        if !session.tame(foe.kind, share, &mut dice) {
            toasts.push(format!("{} tears itself loose", stats.name));
            continue;
        }
        foe.health = 0.0;
        commands.entity(*beast).despawn();
        for (entity, fellow) in &fellows {
            if matches!(fellow.who, Who::Beast(_)) {
                commands.entity(entity).despawn();
            }
        }
        let at = place.translation.truncate();
        join(&mut commands, &art, Who::Beast(foe.kind), at);
        toasts.push(format!("{} follows you from now on", stats.name));
        let levels = session.hero.gain_xp(stats.xp);
        toasts.levels(levels, session.hero.level);
    }
}
