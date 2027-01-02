//! Saves the hero without being asked: on arriving somewhere, after a quest, once a minute and on
//! quitting.

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;

use crate::foes::Foe;
use crate::hud::Toasts;
use crate::settings::Settings;
use crate::{Play, Saves, Scene, Session, Slot};

/// Seconds of play after which the hero is saved again.
const INTERVAL: f32 = 60.0;

#[derive(Resource, Default)]
struct Pending {
    /// Something happened that has not been saved yet.
    is_due: bool,
    /// Seconds of play since the last time.
    since: f32,
    /// How many quests had come to an end at the last look.
    finished: usize,
}

/// A copy of the hero that is written when the game closes. Quitting from the menu bar of macOS
/// ends the game without running another system, but it still drops the world.
#[derive(Resource, Default)]
struct Farewell(Option<(Saves, Slot, Adventure)>);

impl Drop for Farewell {
    fn drop(&mut self) {
        // After a crash the hero may be in a state that should not be kept.
        if std::thread::panicking() {
            return;
        }
        if let Some((saves, slot, adventure)) = &self.0
            && let Err(problem) = saves.write(*slot, adventure)
        {
            error!("{problem}");
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pending>()
        .init_resource::<Farewell>()
        .add_systems(OnEnter(Scene::World), arrive)
        .add_systems(Update, save.in_set(Play::Present))
        .add_systems(Last, prepare_farewell);
}

fn arrive(session: Res<Session>, mut pending: ResMut<Pending>) {
    *pending = Pending {
        is_due: true,
        since: 0.0,
        finished: session.journal.finished(),
    };
}

fn save(
    time: Res<Time>,
    settings: Res<Settings>,
    saves: Res<Saves>,
    session: Res<Session>,
    foes: Query<&Foe>,
    mut pending: ResMut<Pending>,
    mut toasts: ResMut<Toasts>,
) {
    pending.since += time.delta_secs();
    let finished = session.journal.finished();
    pending.is_due |= finished != pending.finished || pending.since >= INTERVAL;
    pending.finished = finished;
    // A fight is waited out, so that loading never leads back into the middle of one.
    if !pending.is_due
        || !settings.autosave
        || session.hero.is_dead()
        || foes.iter().any(|foe| foe.alert)
    {
        return;
    }
    pending.is_due = false;
    pending.since = 0.0;
    if let Err(problem) = saves.write(session.slot, &session) {
        toasts.push(format!("Autosave failed: {problem}"));
    }
}

fn prepare_farewell(
    settings: Res<Settings>,
    saves: Res<Saves>,
    session: Option<Res<Session>>,
    mut farewell: ResMut<Farewell>,
) {
    match session {
        // The fallen are not saved: they go back to where they were saved last.
        Some(session) if settings.autosave && !session.hero.is_dead() => {
            if session.is_changed() || settings.is_changed() || farewell.0.is_none() {
                let adventure = session.adventure.clone();
                farewell.0 = Some((saves.clone(), session.slot, adventure));
            }
        }
        _ => farewell.0 = None,
    }
}
