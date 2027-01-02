//! Who travels with the hero, and what happens on the way because of a quest.

use std::collections::HashMap;

use bevy::prelude::*;
use emberfall_core::foe::FoeKind;
use emberfall_core::people::PersonId;
use emberfall_core::quest::{Meeting, Outcome, QuestId};
use emberfall_core::weapon::WeaponId;
use emberfall_core::world::{AreaId, Ground, Shore, TILE, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::Art;
use crate::combat::Strike;
use crate::foes::{Foe, Origin, spawn_foe};
use crate::held::{Armed, arm};
use crate::hud::Toasts;
use crate::menu::{Menu, Page};
use crate::player::HALF_WIDTH;
use crate::{Dice, Land, Play, Scene, Session};

/// How close companions stay, and from where on they have lost the way and catch up unseen.
const CLOSE: f32 = 2.2 * TILE;
const LOST: f32 = 18.0 * TILE;
/// How far companions go for a foe, how close they have to get, and how often they strike.
const EAGER: f32 = 8.0 * TILE;
const REACH: f32 = 22.0;
const INTERVAL: f32 = 0.9;
/// Damage of a companion's blow, and what every level of the hero adds to it.
const BLOW: f32 = 4.0;
const BLOW_PER_LEVEL: f32 = 1.2;
/// Seconds between two remarks.
const SILENCE: f32 = 14.0;
/// How far the hero walks in a stage before something happens on the road.
const UNEVENTFUL: f32 = 45.0 * TILE;
/// Where whatever happens on the road comes from.
const HORIZON: f32 = 13.0 * TILE;
const RUNNING: f32 = 150.0;
/// How far the hero walks through the old country before orcs find them again, at least and at most.
const TRUCE: (f32, f32) = (1400.0 * TILE, 2400.0 * TILE);
/// How close together raiders come.
const RANK: f32 = 0.16;
const RAIDS: [&str; 5] = [
    "A horn, from the coast. Orcs!",
    "Orcs! They have come over the sea again.",
    "Somebody is beating a drum behind the hill. Orcs!",
    "Birds fly up all at once. Orcs are coming!",
    "You smell tar and smoke. A boat of orcs has landed.",
];

#[derive(Clone, Copy, PartialEq)]
pub enum Who {
    /// Somebody who travels along because of a quest, and whether they fight.
    Person(PersonId, bool),
    /// A beast that the hero has tamed.
    Beast(FoeKind),
}

impl Who {
    /// How hard they hit, as a share of what an armed companion does, if they fight at all.
    fn mettle(self) -> Option<f32> {
        match self {
            Self::Person(_, fights) => fights.then_some(1.0),
            Self::Beast(kind) => Some(kind.mettle()),
        }
    }
}

#[derive(Component)]
pub struct Fellow {
    pub who: Who,
    cooldown: f32,
}

/// Somebody with a message. After it, they go back to where they came from.
#[derive(Component)]
struct Runner {
    quest: QuestId,
    number: usize,
    leaving: Option<f32>,
}

/// What companions have said so far, and the seconds until the next remark.
#[derive(Resource, Default)]
struct Chatter {
    said: HashMap<(QuestId, PersonId), usize>,
    silence: f32,
}

/// How far the hero has walked in the current stage of a quest with something on the road.
#[derive(Resource, Default)]
struct Walked {
    stage: Option<(QuestId, usize)>,
    distance: f32,
    last: Vec2,
}

/// How far the hero has walked since the last raid, and how far it is to the next one.
#[derive(Resource, Default)]
struct Truce {
    walked: f32,
    last: Vec2,
    /// 0 until it has been decided.
    lasts: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Truce>()
        .init_resource::<Chatter>()
        .init_resource::<Walked>()
        .add_systems(
            OnEnter(Scene::Title),
            |mut chatter: ResMut<Chatter>, mut walked: ResMut<Walked>, mut truce: ResMut<Truce>| {
                *chatter = default();
                *walked = default();
                *truce = default();
            },
        )
        .add_systems(
            Update,
            (
                gather_company,
                accompany,
                remark,
                meet_on_the_road,
                raid,
                run,
            )
                .chain()
                .in_set(Play::Act),
        );
}

/// Lets companions appear beside the hero, and go when their part of the way is over.
fn gather_company(
    mut commands: Commands,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    fellows: Query<(Entity, &Fellow)>,
) {
    let wanted: Vec<_> = session
        .journal
        .company()
        .map(|(_, companion)| Who::Person(companion.person, companion.fights))
        .chain(session.pet.map(Who::Beast))
        .collect();
    for (entity, fellow) in &fellows {
        if !wanted.contains(&fellow.who) {
            commands.entity(entity).despawn();
        }
    }
    let (x, y) = tile_at(session.position.0, session.position.1);
    for (i, who) in wanted.into_iter().enumerate() {
        if fellows.iter().any(|(_, fellow)| fellow.who == who) {
            continue;
        }
        let at = tile_centre(land.free_near((x + [-1, 1, 0][i % 3], y)));
        join(&mut commands, &art, who, at.into());
    }
}

/// Puts a companion into the world.
pub fn join(commands: &mut Commands, art: &Art, who: Who, at: Vec2) {
    let (poses, width) = match who {
        Who::Person(person, _) => (&art.people[&person], 14.0),
        Who::Beast(kind) => (&art.foes[&kind], kind.stats().radius * 2.1),
    };
    let mut figure = commands.spawn((
        DespawnOnExit(Scene::World),
        Fellow { who, cooldown: 0.0 },
        Actor::bundle(poses.clone()),
        standing_at(at.x, at.y),
    ));
    figure.with_child(shadow(art, width));
    if let Who::Person(_, true) = who {
        arm(&mut figure, WeaponId::IronSword);
    }
}

/// How fast the hero gets ahead, on foot or on a horse. Whoever follows them runs as fast as that.
fn pace(session: &Session) -> f32 {
    let riding = session.riding_speed(Ground::Grass);
    riding.unwrap_or_else(|| session.hero.walk_speed())
}

/// Companions stay close to the hero and, if they can fight, go for foes nearby.
fn accompany(
    time: Res<Time>,
    land: Res<Land>,
    session: Res<Session>,
    foes: Query<(Entity, &Foe, &Transform), Without<Fellow>>,
    mut fellows: Query<(
        &mut Fellow,
        &mut Actor,
        &mut Transform,
        &mut Visibility,
        Option<&mut Armed>,
    )>,
    mut strikes: MessageWriter<Strike>,
) {
    let dt = time.delta_secs();
    let hero = Vec2::from(session.position);
    let pace = pace(&session);
    let mut places: Vec<Vec2> = vec![];
    for (mut fellow, mut actor, mut transform, mut visibility, armed) in &mut fellows {
        let at = transform.translation.truncate();
        fellow.cooldown -= dt;
        // They lie low in the boat and get out with the hero.
        if session.aboard().is_some() {
            visibility.set_if_neq(Visibility::Hidden);
            actor.velocity = Vec2::ZERO;
            continue;
        }
        let has_landed = *visibility == Visibility::Hidden;
        visibility.set_if_neq(Visibility::Inherited);
        if has_landed || at.distance(hero) > LOST {
            let (x, y) = tile_at(hero.x, hero.y);
            let (x, y) = tile_centre(land.free_near((x - 1, y)));
            transform.translation = standing_at(x, y).translation;
            continue;
        }
        let mettle = fellow.who.mettle();
        let is_decent = !matches!(fellow.who, Who::Beast(_));
        let foe = foes
            .iter()
            .filter(|(_, foe, _)| foe.alert && foe.running.is_none())
            // People with a name of their own do not lay hands on a town.
            .filter(|(_, foe, _)| !is_decent || !foe.kind.is_townsfolk())
            .map(|(entity, _, place)| (entity, place.translation.truncate()))
            .filter(|(_, place)| mettle.is_some() && place.distance(hero) < EAGER)
            .min_by(|a, b| at.distance(a.1).total_cmp(&at.distance(b.1)));
        let (goal, near) = foe.map_or((hero, CLOSE), |(_, place)| (place, REACH * 0.8));
        let towards = goal - at;
        let mut velocity = if towards.length() > near {
            towards.normalize_or_zero() * (pace * 1.15)
        } else {
            Vec2::ZERO
        };
        if let Some((target, place)) = foe
            && at.distance(place) < REACH
            && fellow.cooldown <= 0.0
            && let Some(mettle) = mettle
        {
            fellow.cooldown = INTERVAL;
            strikes.write(Strike {
                target,
                damage: (BLOW + BLOW_PER_LEVEL * session.hero.level as f32)
                    * mettle
                    * session.hero.leadership(),
                push: towards.normalize_or_zero() * 40.0,
                burns: false,
                by_hero: false,
            });
        }
        // Two companions do not stand inside each other.
        for other in &places {
            if at.distance(*other) < TILE {
                velocity += (at - *other).normalize_or(Vec2::X) * 40.0;
            }
        }
        let (x, y) = land.slide((at.x, at.y), (velocity.x * dt, velocity.y * dt), HALF_WIDTH);
        transform.translation.x = x;
        transform.translation.y = y;
        if let Some(mut armed) = armed {
            let aim = towards.normalize_or(Vec2::X);
            armed.attack(aim, None, INTERVAL - fellow.cooldown, foe.is_some());
        }
        actor.velocity = velocity;
        actor.gaze = foe.map(|(_, place)| place - at);
        places.push(Vec2::new(x, y));
    }
}

/// Companions talk while nothing else is going on.
fn remark(
    time: Res<Time>,
    session: Res<Session>,
    foes: Query<&Foe>,
    mut chatter: ResMut<Chatter>,
    mut toasts: ResMut<Toasts>,
) {
    chatter.silence -= time.delta_secs();
    if chatter.silence > 0.0 || foes.iter().any(|foe| foe.alert) {
        return;
    }
    let next = session
        .journal
        .company()
        .filter_map(|(quest, companion)| {
            let key = (quest, companion.person);
            let said = chatter.said.get(&key).copied().unwrap_or(0);
            companion.lines.get(said).map(|line| (said, key, *line))
        })
        .min_by_key(|(said, ..)| *said);
    if let Some((said, key, line)) = next {
        toasts.push(format!("{}: \"{line}\"", key.1.info().name));
        chatter.said.insert(key, said + 1);
        chatter.silence = SILENCE;
    }
}

/// As long as the war goes on, orcs come over the sea and up to the hero, wherever in the old country
/// that is. On their own shore they are at home and need not be sent.
#[allow(clippy::too_many_arguments)]
fn raid(
    mut commands: Commands,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    mut truce: ResMut<Truce>,
    mut dice: ResMut<Dice>,
    mut toasts: ResMut<Toasts>,
    foes: Query<&Foe>,
    runners: Query<&Runner>,
) {
    let hero = Vec2::from(session.position);
    let step = hero.distance(truce.last);
    truce.last = hero;
    let tile = tile_at(hero.x, hero.y);
    let is_out_there = session.area == AreaId::Outdoors
        && session.aboard().is_none()
        && Shore::of(tile) == Shore::Mainland;
    if !is_out_there || !session.is_at_war() {
        return;
    }
    if truce.lasts == 0.0 {
        truce.lasts = dice.range(TRUCE.0, TRUCE.1);
    }
    // Neither a door nor a waylight counts as walking.
    if step < 2.0 * TILE {
        truce.walked += step;
    }
    let is_busy = foes.iter().any(|foe| foe.alert) || !runners.is_empty();
    if truce.walked < truce.lasts
        || is_busy
        || land.roaming_foe(tile, 0.5, session.daytime()).is_none()
    {
        return;
    }
    (truce.walked, truce.lasts) = (0.0, 0.0);
    toasts.push(RAIDS[(dice.unit() * RAIDS.len() as f32) as usize % RAIDS.len()]);
    let peril = session.raid_peril();
    let from = dice.range(0.0, std::f32::consts::TAU);
    for (i, kind) in session.raiders(dice.unit()).iter().enumerate() {
        let at = hero + Vec2::from_angle(from + i as f32 * RANK) * HORIZON;
        let at = tile_centre(land.free_near(tile_at(at.x, at.y))).into();
        let foe = spawn_foe(
            &mut commands,
            &art,
            &session,
            *kind,
            at,
            Origin::Roaming,
            None,
        );
        commands
            .entity(foe)
            .entry::<Foe>()
            .and_modify(move |mut foe| {
                foe.grow_to(peril);
                foe.hunting = true;
            });
    }
}

/// Once the hero has walked for a while, whatever waits for this stage comes over the horizon.
#[allow(clippy::too_many_arguments)]
fn meet_on_the_road(
    mut commands: Commands,
    art: Res<Art>,
    land: Res<Land>,
    mut session: ResMut<Session>,
    mut walked: ResMut<Walked>,
    mut dice: ResMut<Dice>,
    mut toasts: ResMut<Toasts>,
    foes: Query<&Foe>,
    runners: Query<&Runner>,
) {
    let hero = Vec2::from(session.position);
    let step = hero.distance(walked.last);
    walked.last = hero;
    if session.area != AreaId::Outdoors {
        return;
    }
    let Some((quest, number, meeting)) = session.journal.encounters().next() else {
        return;
    };
    let stage = session.journal.stage(quest).map(|stage| (quest, stage));
    if walked.stage != stage {
        walked.stage = stage;
        walked.distance = 0.0;
    }
    // Stepping out of a door is not walking.
    if step < 2.0 * TILE {
        walked.distance += step;
    }
    let (x, y) = tile_at(hero.x, hero.y);
    let is_busy = foes.iter().any(|foe| foe.alert) || !runners.is_empty();
    if walked.distance < UNEVENTFUL
        || is_busy
        || land.roaming_foe((x, y), 0.5, session.daytime()).is_none()
    {
        return;
    }
    let mut arrive = |turn: f32| {
        let angle = dice.range(0.0, std::f32::consts::TAU) + turn;
        let at = hero + Vec2::from_angle(angle) * HORIZON;
        Vec2::from(tile_centre(land.free_near(tile_at(at.x, at.y))))
    };
    match meeting {
        Meeting::Attack(notice, kinds) => {
            session.journal.meet(quest, number);
            toasts.push(notice);
            for (i, kind) in kinds.iter().enumerate() {
                let at = arrive(i as f32);
                let foe = spawn_foe(
                    &mut commands,
                    &art,
                    &session,
                    *kind,
                    at,
                    Origin::Roaming,
                    None::<(PersonId, Outcome)>,
                );
                // They have come for the hero.
                commands
                    .entity(foe)
                    .entry::<Foe>()
                    .and_modify(move |mut foe| {
                        foe.rise_to(quest);
                        foe.hunting = true;
                    });
            }
        }
        Meeting::Runner(person, _) => {
            let at = arrive(0.0);
            toasts.push("Somebody is calling after you");
            commands
                .spawn((
                    DespawnOnExit(Scene::World),
                    Runner {
                        quest,
                        number,
                        leaving: None,
                    },
                    Actor::bundle(art.people[&person].clone()),
                    standing_at(at.x, at.y),
                ))
                .with_child(shadow(&art, 14.0));
        }
    }
}

/// Messengers run up to the hero, say what they have to say and leave.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    land: Res<Land>,
    mut session: ResMut<Session>,
    mut menu: ResMut<Menu>,
    mut runners: Query<(Entity, &mut Runner, &mut Actor, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let hero = Vec2::from(session.position);
    let speed = RUNNING.max(pace(&session) * 1.3);
    for (entity, mut runner, mut actor, mut transform) in &mut runners {
        let at = transform.translation.truncate();
        let towards = (hero - at).normalize_or_zero();
        let velocity = if let Some(left) = &mut runner.leaving {
            *left -= dt;
            if *left <= 0.0 {
                commands.entity(entity).despawn();
            }
            towards * -speed
        } else {
            if at.distance(hero) < CLOSE {
                session.journal.meet(runner.quest, runner.number);
                menu.open(Page::Runner(runner.quest, runner.number, 0));
                runner.leaving = Some(3.0);
            }
            towards * speed
        };
        let by = (velocity.x * dt, velocity.y * dt);
        // Nobody who has run this far is stopped by a tree.
        let (x, y) = match land.slide((at.x, at.y), by, HALF_WIDTH) {
            there if Vec2::from(there).distance(at) > 0.3 * speed * dt => there,
            _ => (at.x + by.0, at.y + by.1),
        };
        transform.translation.x = x;
        transform.translation.y = y;
        actor.velocity = velocity;
    }
}
