//! What running quests put into the world: things to examine, ambushes and people who call out.

use std::collections::HashSet;

use bevy::prelude::*;
use emberfall_core::quest::{Clue, Outcome, QuestId, Spot, Task};
use emberfall_core::world::{AreaId, TILE, tile_centre};

use crate::actor::standing_at;
use crate::art::Art;
use crate::foes::{Origin, spawn_foe};
use crate::folk::Interactable;
use crate::hud::Toasts;
use crate::light::Light;
use crate::menu::{Menu, Moment, Page};
use crate::{Land, Play, Scene, Session};

/// Foes of a quest appear within the first distance and give up beyond the second.
const AMBUSH_ARRIVES: f32 = 26.0 * TILE;
const AMBUSH_LEAVES: f32 = 50.0 * TILE;
/// How close the hero has to come to be called.
const EARSHOT: f32 = 11.0 * TILE;
/// Time to look around before somebody speaks up.
const PATIENCE: f32 = 1.0;

/// Something lying around because of a quest. Only what belongs to a task can be examined.
#[derive(Component, Clone, Copy, PartialEq)]
struct Trace {
    clue: Clue,
    spot: Spot,
    moment: Option<Moment>,
}

/// Fights whose foes are in the world.
#[derive(Resource, Default)]
struct Ambushes(HashSet<(QuestId, usize)>);

/// Seconds since the hero came here, and whether somebody has already spoken up.
#[derive(Resource, Default)]
struct Called {
    waited: f32,
    is_over: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Ambushes>()
        .init_resource::<Called>()
        .add_systems(
            OnEnter(Scene::World),
            |mut ambushes: ResMut<Ambushes>, mut called: ResMut<Called>| {
                ambushes.0.clear();
                *called = default();
            },
        )
        .add_systems(
            Update,
            (leave_traces, lay_ambushes, call_out)
                .chain()
                .in_set(Play::Act),
        );
}

/// Everything that should lie around in an area right now.
fn traces(session: &Session, area: AreaId) -> Vec<Trace> {
    let journal = &session.journal;
    let mut traces = vec![];
    for quest in journal.active() {
        let stage = journal.stage(quest).unwrap_or(0);
        for (task, what) in journal.open_tasks(quest) {
            if let Task::Search(search) = what {
                traces.push(Trace {
                    clue: search.clue,
                    spot: search.spot,
                    moment: Some(Moment { quest, stage, task }),
                });
            }
        }
    }
    for quest in QuestId::ALL {
        let begins = journal.is_available(quest, session.hero.level);
        if begins || journal.stage(quest) == Some(0) {
            for (clue, spot) in quest.info().scene {
                // While a task is about it, it is there already.
                if !traces.iter().any(|trace| trace.spot == *spot) {
                    traces.push(Trace {
                        clue: *clue,
                        spot: *spot,
                        moment: None,
                    });
                }
            }
        }
    }
    traces.retain(|trace| trace.spot.area() == area);
    traces
}

fn leave_traces(
    mut commands: Commands,
    art: Res<Art>,
    session: Res<Session>,
    land: Res<Land>,
    present: Query<(Entity, &Trace)>,
) {
    let wanted = traces(&session, land.id());
    for (entity, trace) in &present {
        if !wanted.contains(trace) {
            commands.entity(entity).despawn();
        }
    }
    for trace in wanted {
        if present.iter().any(|(_, known)| *known == trace) {
            continue;
        }
        let (x, y) = tile_centre(land.free_near(trace.spot.tile()));
        let mut thing = commands.spawn((
            DespawnOnExit(Scene::World),
            trace,
            Sprite::from_image(art.clues[&trace.clue].clone()),
            standing_at(x, y),
        ));
        if let Some(moment) = trace.moment {
            thing.insert((
                Interactable::Trace(moment),
                Light::flickering(44.0, [255, 214, 140]),
            ));
        }
    }
}

fn lay_ambushes(
    mut commands: Commands,
    art: Res<Art>,
    land: Res<Land>,
    mut session: ResMut<Session>,
    mut ambushes: ResMut<Ambushes>,
    mut toasts: ResMut<Toasts>,
    mut menu: ResMut<Menu>,
    foes: Query<(Entity, &Origin)>,
) {
    let hero = Vec2::from(session.position);
    let quests: Vec<_> = session.journal.active().collect();
    for quest in quests {
        for (number, task) in session.journal.open_tasks(quest) {
            let Some(ambush) = task.ambush() else {
                continue;
            };
            if ambush.area != land.id() {
                continue;
            }
            let (key, origin) = ((quest, number), Origin::Quest(quest, number));
            let (x, y) = ambush.tile;
            let distance = hero.distance(tile_centre((x, y)).into());
            let mut waiting = foes.iter().filter(|(_, other)| **other == origin);
            if !ambushes.0.contains(&key) {
                if distance > AMBUSH_ARRIVES {
                    continue;
                }
                ambushes.0.insert(key);
                let leader = ambush
                    .leader
                    .map(|(person, kind, outcome)| (kind, Some((person, outcome))));
                let others = ambush.foes.iter().map(|kind| (*kind, None));
                for (i, (kind, person)) in leader.into_iter().chain(others).enumerate() {
                    // Around the spot, not on top of each other.
                    let (dx, dy) = [(0, 0), (2, 1), (-2, 1), (1, -2), (-1, -2)][i % 5];
                    let at = tile_centre(land.free_near((x + dx, y + dy)));
                    spawn_foe(
                        &mut commands,
                        &art,
                        &session,
                        kind,
                        at.into(),
                        origin,
                        person,
                    );
                }
            } else if distance > AMBUSH_LEAVES {
                ambushes.0.remove(&key);
                for (entity, _) in waiting {
                    commands.entity(entity).despawn();
                }
            } else if waiting.next().is_none() {
                ambushes.0.remove(&key);
                let progress = session.complete(quest, number, None);
                toasts.progress(&progress, session.hero.level);
                // Whoever gave up has something to say.
                if let Some((person, _, Outcome::Surrender)) = ambush.leader
                    && let Some((quest, task)) = session.journal.matters_for(person).pop()
                {
                    let stage = session.journal.stage(quest).unwrap_or(0);
                    menu.open(Page::Said(Moment { quest, stage, task }, 0));
                }
            }
        }
    }
}

/// People in distress do not wait to be asked. Only one of them speaks up per visit, so that the
/// next one does not interrupt what the first has begun.
fn call_out(
    time: Res<Time>,
    session: Res<Session>,
    mut called: ResMut<Called>,
    mut menu: ResMut<Menu>,
) {
    called.waited += time.delta_secs();
    if called.is_over || called.waited < PATIENCE || menu.page().is_some() {
        return;
    }
    let hero = Vec2::from(session.position);
    let caller = QuestId::ALL.into_iter().find(|quest| {
        let info = quest.info();
        info.hails
            && session.journal.is_available(*quest, session.hero.level)
            && info.giver.area() == session.area
            && hero.distance(tile_centre(info.giver.tile()).into()) < EARSHOT
    });
    if let Some(quest) = caller {
        called.is_over = true;
        menu.open(Page::Offer(quest, 0));
    }
}
