//! What happens on the way without any quest: robbers, people on the run, and people who need help
//! or only look like it.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::foe::FoeKind;
use emberfall_core::wayfarer::{Encounter, Wayfarer};
use emberfall_core::weapon::WeaponId;
use emberfall_core::world::{AreaId, TILE, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::{Art, lying_by_the_way};
use crate::foes::{Foe, Origin, spawn_foe};
use crate::folk::Interactable;
use crate::held::arm;
use crate::hud::{Toasts, heading};
use crate::menu::{Action, Chosen, Menu, Page};
use crate::player::{HALF_WIDTH, OUT_OF_SIGHT};
use crate::wayfarers::{Way, pick, set_out};
use crate::{Dice, Land, Play, Scene, Session};

/// How far the hero walks before something happens, at least and at most.
const UNEVENTFUL: (f32, f32) = (700.0 * TILE, 1300.0 * TILE);
/// How much of the country can be seen to each side, and above and below.
const SIGHT: Vec2 = Vec2::new(19.0 * TILE, 12.0 * TILE);
/// How fast people come up to the hero, and how fast they run for their lives.
const HURRY: f32 = 120.0;
const FLIGHT: f32 = 100.0;
/// Robbers stop at the first distance, and the hero finds out about a bait at the second.
const CIRCLE: f32 = 2.4 * TILE;
const TOO_LATE: f32 = 3.5 * TILE;
/// Seconds after which robbers look for somebody else, and until they are gone.
const PERSISTENCE: f32 = 40.0;
const RETREAT: f32 = 5.0;
/// Health that robbers have left when the hero does not let them finish the sentence.
const TAKEN_ABACK: f32 = 0.7;
/// Beasts that are after somebody, and how far behind.
const PACK: usize = 3;
const BEHIND: f32 = 5.0 * TILE;

/// How far the hero has walked since something happened.
#[derive(Resource, Default)]
pub struct Fate {
    walked: f32,
    last: Vec2,
    /// How far it is until something happens again, or 0 until that has been decided.
    due: f32,
    /// What that will be, if it is already certain.
    pub next: Option<Encounter>,
    /// Whether nothing happens at all.
    pub is_kind: bool,
}

impl Fate {
    /// Lets something happen as soon as there is room for it.
    pub fn bring(&mut self, encounter: Encounter) {
        self.is_kind = false;
        self.next = Some(encounter);
        (self.walked, self.due) = (1.0, 1.0);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mood {
    /// On the way to the hero, for some more seconds.
    Coming(f32),
    /// Waiting for an answer.
    Waiting,
    /// Gone after some more seconds.
    Leaving(f32),
}

#[derive(Component)]
pub struct Robber {
    kind: FoeKind,
    /// Where they stand, counted from the hero.
    spot: Vec2,
    mood: Mood,
}

/// Somebody who runs, and those they run from.
#[derive(Component)]
pub struct Hunted {
    who: Wayfarer,
    pick: usize,
    by: Vec<Entity>,
}

/// Somebody who lies by the way.
#[derive(Component)]
pub struct Casualty {
    pick: usize,
    is_bait: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Fate>()
        .add_systems(OnEnter(Scene::Title), |mut fate: ResMut<Fate>| {
            *fate = default();
        })
        .add_systems(
            Update,
            (happen, spring_the_trap, hold_up, flee)
                .chain()
                .in_set(Play::Act),
        )
        // The world stands still while the hero thinks about it.
        .add_systems(Update, answer.run_if(in_state(Scene::World)));
}

/// Where somebody comes from who is to come into sight from one side.
fn horizon(side: Vec2) -> Vec2 {
    let Vec2 { x, y } = SIGHT / side.abs().max(Vec2::splat(0.01));
    side * x.min(y)
}

/// In which direction something is, the way people say it.
fn points_to(way: Vec2) -> &'static str {
    match heading(way) {
        "E" => "east",
        "NE" => "north-east",
        "N" => "north",
        "NW" => "north-west",
        "W" => "west",
        "SW" => "south-west",
        "S" => "south",
        _ => "south-east",
    }
}

/// Somewhere that somebody can stand, as close as possible to where they should.
fn footing(land: &Land, at: Vec2) -> Vec2 {
    tile_centre(land.free_near(tile_at(at.x, at.y))).into()
}

#[allow(clippy::too_many_arguments)]
fn happen(
    mut commands: Commands,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    mut images: ResMut<Assets<Image>>,
    mut fate: ResMut<Fate>,
    mut dice: ResMut<Dice>,
    mut toasts: ResMut<Toasts>,
    foes: Query<&Foe>,
    others: Query<(), Or<(With<Robber>, With<Hunted>, With<Casualty>)>>,
) {
    let hero = Vec2::from(session.position);
    let step = hero - fate.last;
    fate.last = hero;
    if session.area != AreaId::Outdoors || session.aboard().is_some() || fate.is_kind {
        return;
    }
    if fate.due == 0.0 {
        fate.due = dice.range(UNEVENTFUL.0, UNEVENTFUL.1);
    }
    // Neither a door nor a waylight counts as walking.
    if step.length() < 2.0 * TILE {
        fate.walked += step.length();
    }
    let tile = tile_at(hero.x, hero.y);
    let daytime = session.daytime();
    if fate.walked < fate.due
        || foes.iter().any(|foe| foe.alert)
        || !others.is_empty()
        // Nothing happens where people live.
        || land.roaming_foe(tile, 0.5, daytime).is_none()
    {
        return;
    }
    let Some(region) = land.region(tile) else {
        return;
    };
    (fate.walked, fate.due) = (0.0, 0.0);
    let encounter = fate.next.take();
    let encounter = encounter.unwrap_or_else(|| Encounter::at(region, daytime, dice.unit()));
    let side = Vec2::from_angle(dice.range(0.0, std::f32::consts::TAU));
    match encounter {
        Encounter::Robbers => {
            toasts.push("Somebody whistles. Somebody else whistles back.");
            let at = hero + horizon(side);
            gang(&mut commands, &art, &land, &session, at, None);
        }
        Encounter::Hunted => {
            let who = match dice.unit() {
                _ if region.is_overseas() => Wayfarer::Runaway,
                ..0.5 => Wayfarer::Traveller,
                ..0.8 => Wayfarer::Pedlar,
                _ => Wayfarer::Pilgrim,
            };
            // All of a kind, and never the rarest, of whom one is enough.
            let roll = dice.range(0.0, 0.85);
            let Some(kind) = land.roaming_foe(tile, roll, daytime) else {
                return;
            };
            let by = (0..PACK).map(|i| {
                let at =
                    hero + horizon(side) + side * BEHIND + side.perp() * (i as f32 - 1.0) * TILE;
                let (at, origin) = (footing(&land, at), Origin::Roaming);
                let foe = spawn_foe(&mut commands, &art, &session, kind, at, origin, None);
                hunt(&mut commands, foe, 1.0);
                foe
            });
            let by = by.collect();
            toasts.push(format!(
                "{}: \"Help! They are right behind me!\"",
                who.label()
            ));
            let (at, pick) = (footing(&land, hero + horizon(side)), pick(&mut dice));
            commands
                .spawn((
                    DespawnOnExit(Scene::World),
                    Hunted { who, pick, by },
                    Actor::bundle(art.wayfarers[&who][pick % 2].clone()),
                    standing_at(at.x, at.y),
                ))
                .with_child(shadow(&art, 14.0));
        }
        Encounter::Wounded | Encounter::Bait => {
            // Where the hero is going.
            let ahead = step.try_normalize().unwrap_or(side);
            let (at, pick) = (footing(&land, hero + horizon(ahead)), pick(&mut dice));
            toasts.push(format!(
                "Somebody is calling for help, {} of here",
                points_to(at - hero)
            ));
            commands.spawn((
                DespawnOnExit(Scene::World),
                Casualty {
                    pick,
                    is_bait: encounter == Encounter::Bait,
                },
                Interactable::Wounded,
                Sprite::from_image(images.add(lying_by_the_way(pick))),
                Anchor::BOTTOM_CENTER,
                standing_at(at.x, at.y),
            ));
        }
    }
}

/// Sends a foe after the hero with a share of its health.
fn hunt(commands: &mut Commands, foe: Entity, share: f32) {
    commands
        .entity(foe)
        .entry::<Foe>()
        .and_modify(move |mut foe| {
            foe.health *= share;
            foe.hunting = true;
        });
}

/// Puts a gang of robbers into the world that comes for the hero. One of them may be there already.
fn gang(
    commands: &mut Commands,
    art: &Art,
    land: &Land,
    session: &Session,
    from: Vec2,
    first: Option<Vec2>,
) {
    let hero = Vec2::from(session.position);
    let front = (from - hero).normalize_or(Vec2::NEG_Y);
    let kinds = session.robbers();
    for (i, kind) in kinds.iter().enumerate() {
        // All around the hero, and the one who talks in front.
        let side = Vec2::from_angle(i as f32 * std::f32::consts::TAU / kinds.len() as f32);
        let side = side.rotate(front);
        let at = match first {
            Some(at) if i == 0 => at,
            _ => footing(
                land,
                hero + horizon(side.lerp(front, 0.6).normalize_or(front)),
            ),
        };
        let mut figure = commands.spawn((
            DespawnOnExit(Scene::World),
            Robber {
                kind: *kind,
                spot: side * CIRCLE,
                mood: Mood::Coming(PERSISTENCE),
            },
            Actor::bundle(art.foes[kind].clone()),
            standing_at(at.x, at.y),
        ));
        figure.with_child(shadow(art, 14.0));
        arm(
            &mut figure,
            match kind {
                FoeKind::BanditArcher => WeaponId::CrookedBow,
                _ => WeaponId::IronSword,
            },
        );
    }
}

/// Whoever bends down to a bait finds out how well it feels.
fn spring_the_trap(
    mut commands: Commands,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    mut toasts: ResMut<Toasts>,
    casualties: Query<(Entity, &Casualty, &Transform)>,
) {
    let hero = Vec2::from(session.position);
    for (entity, casualty, transform) in &casualties {
        let at = transform.translation.truncate();
        if at.distance(hero) > OUT_OF_SIGHT * 1.9 {
            commands.entity(entity).despawn();
        } else if casualty.is_bait && at.distance(hero) < TOO_LATE {
            commands.entity(entity).despawn();
            toasts.push("The wounded man gets up. He is in very good health");
            gang(&mut commands, &art, &land, &session, at, Some(at));
        }
    }
}

/// Moves somebody in a hurry, whom no tree can stop.
fn rush(land: &Land, transform: &mut Transform, velocity: Vec2, dt: f32) {
    let (at, by) = (transform.translation.truncate(), velocity * dt);
    let there = Vec2::from(land.slide((at.x, at.y), (by.x, by.y), HALF_WIDTH));
    let to = if there.distance(at) > 0.3 * by.length() {
        there
    } else {
        at + by
    };
    transform.translation.x = to.x;
    transform.translation.y = to.y;
}

fn hold_up(
    mut commands: Commands,
    time: Res<Time>,
    land: Res<Land>,
    session: Res<Session>,
    mut menu: ResMut<Menu>,
    foes: Query<&Foe>,
    mut robbers: Query<(Entity, &mut Robber, &mut Actor, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let hero = Vec2::from(session.position);
    // They let others go first.
    let is_busy = foes.iter().any(|foe| foe.alert) || session.aboard().is_some();
    let mut are_here = !robbers.is_empty();
    for (entity, mut robber, mut actor, mut transform) in &mut robbers {
        let at = transform.translation.truncate();
        let to = hero + robber.spot - at;
        let velocity = match &mut robber.mood {
            Mood::Coming(left) => {
                *left -= dt;
                if *left < 0.0 {
                    robber.mood = Mood::Leaving(RETREAT);
                }
                if is_busy || to.length() < 4.0 {
                    Vec2::ZERO
                } else {
                    to.normalize() * HURRY
                }
            }
            Mood::Waiting => Vec2::ZERO,
            Mood::Leaving(left) => {
                *left -= dt;
                if *left < 0.0 {
                    commands.entity(entity).despawn();
                }
                (at - hero).normalize_or(Vec2::Y) * HURRY
            }
        };
        are_here &= matches!(robber.mood, Mood::Coming(_)) && to.length() < TILE;
        rush(&land, &mut transform, velocity, dt);
        actor.velocity = velocity;
        actor.gaze = (velocity == Vec2::ZERO).then_some(hero - at);
    }
    let region = land.region(tile_at(hero.x, hero.y));
    if let (true, false, Some(region)) = (are_here, is_busy, region) {
        for (_, mut robber, ..) in &mut robbers {
            robber.mood = Mood::Waiting;
        }
        menu.open(Page::Robbers(region));
    }
}

/// Whoever runs for their life runs behind the hero, and is grateful once it is over.
fn flee(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    land: Res<Land>,
    mut session: ResMut<Session>,
    mut toasts: ResMut<Toasts>,
    foes: Query<&Transform, (With<Foe>, Without<Hunted>)>,
    mut hunted: Query<(Entity, &Hunted, &mut Actor, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let hero = Vec2::from(session.position);
    for (entity, hunted, mut actor, mut transform) in &mut hunted {
        let at = transform.translation.truncate();
        let behind: Vec<_> = hunted
            .by
            .iter()
            .filter_map(|foe| foes.get(*foe).ok())
            .collect();
        if at.distance(hero) > OUT_OF_SIGHT * 1.9 {
            commands.entity(entity).despawn();
            continue;
        }
        if behind.is_empty() {
            let reward = session.reward();
            session.hero.gold += reward;
            toasts.push(format!(
                "{}: \"I had already said goodbye to everybody. Take this.\"",
                hunted.who.label()
            ));
            toasts.push(format!("Found {reward} gold"));
            commands.entity(entity).despawn();
            let away = Way::Country(at + (at - hero).normalize_or(Vec2::Y) * OUT_OF_SIGHT * 3.0);
            set_out(&mut commands, &art, hunted.who, hunted.pick, at, away);
            continue;
        }
        let middle = behind
            .iter()
            .map(|at| at.translation.truncate())
            .sum::<Vec2>();
        let middle = middle / behind.len() as f32;
        let goal = hero + (hero - middle).normalize_or(Vec2::Y) * CIRCLE;
        let to = goal - at;
        let velocity = if to.length() < TILE / 2.0 {
            Vec2::ZERO
        } else {
            to.normalize() * FLIGHT
        };
        rush(&land, &mut transform, velocity, dt);
        actor.velocity = velocity;
        actor.gaze = (velocity == Vec2::ZERO).then_some(middle - at);
    }
}

/// What the hero has decided.
#[allow(clippy::too_many_arguments)]
fn answer(
    mut commands: Commands,
    mut chosen: MessageReader<Chosen>,
    art: Res<Art>,
    mut session: ResMut<Session>,
    mut menu: ResMut<Menu>,
    mut dice: ResMut<Dice>,
    mut toasts: ResMut<Toasts>,
    mut robbers: Query<(Entity, &mut Robber, &Transform)>,
    casualties: Query<(Entity, &Casualty, &Transform)>,
) {
    for Chosen(action) in chosen.read() {
        // Whether they leave, and otherwise how much health they have left.
        let attack = match action {
            Action::PayRobbers => {
                let toll = session.pay_toll();
                toasts.push(format!("You pay {toll} gold. They wish you a safe journey"));
                None
            }
            Action::RefuseRobbers if dice.chance(session.composure()) => {
                toasts.push("They look at your weapon, and then at each other. They go");
                None
            }
            Action::RefuseRobbers => {
                toasts.push("Robber: \"Then we will look for it ourselves.\"");
                Some(1.0)
            }
            Action::FightRobbers => {
                toasts.push("You do not let them finish the sentence");
                Some(TAKEN_ABACK)
            }
            Action::Tend => {
                menu.close();
                let Some((entity, casualty, transform)) = nearest(&casualties, &session) else {
                    continue;
                };
                if let Some(levels) = session.tend() {
                    toasts.push("Stranger: \"I had counted on a wolf. Thank you.\"");
                    toasts.levels(levels, session.hero.level);
                    commands.entity(entity).despawn();
                    let at = transform.translation.truncate();
                    let who = Wayfarer::Traveller;
                    set_out(&mut commands, &art, who, casualty.pick, at, Way::Arrived);
                }
                continue;
            }
            _ => continue,
        };
        menu.close();
        for (entity, mut robber, transform) in &mut robbers {
            let Some(share) = attack else {
                robber.mood = Mood::Leaving(RETREAT);
                continue;
            };
            commands.entity(entity).despawn();
            let at = transform.translation.truncate();
            let (kind, origin) = (robber.kind, Origin::Roaming);
            let foe = spawn_foe(&mut commands, &art, &session, kind, at, origin, None);
            hunt(&mut commands, foe, share);
        }
    }
}

fn nearest<'a>(
    casualties: &'a Query<(Entity, &Casualty, &Transform)>,
    session: &Session,
) -> Option<(Entity, &'a Casualty, &'a Transform)> {
    let hero = Vec2::from(session.position);
    let away = |at: &Transform| at.translation.truncate().distance(hero);
    casualties
        .iter()
        .min_by(|a, b| away(a.2).total_cmp(&away(b.2)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_appears_in_front_of_the_hero_out_of_thin_air() {
        for i in 0..64 {
            let side = Vec2::from_angle(i as f32 * 0.1);
            let at = horizon(side).abs();
            assert!(at.x > SIGHT.x - 0.1 || at.y > SIGHT.y - 0.1, "{at}");
            assert!(at.x < SIGHT.x + 0.1 && at.y < SIGHT.y + 0.1, "{at}");
        }
    }
}
