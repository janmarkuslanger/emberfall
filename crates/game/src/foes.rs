//! Foes: where they appear and how they fight.

use std::collections::HashSet;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::daytime::Daytime;
use emberfall_core::foe::{FoeKind, Tactic};
use emberfall_core::hero::Hero;
use emberfall_core::people::PersonId;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::quest::{Outcome, QuestId};
use emberfall_core::weapon::{Element, WeaponId};
use emberfall_core::world::peril;
use emberfall_core::world::{TILE, garrison, settlement_area, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::Art;
use crate::combat::{Shot, ShotKind, Wound};
use crate::held::{Armed, Hand, arm};
use crate::player::{OUT_OF_SIGHT, Player};
use crate::{Dice, Land, Play, Scene, Session};

const HALF_WIDTH: f32 = 4.0;
/// Time between raising a weapon and striking, in which the hero can evade.
const WINDUP: f32 = 0.38;
/// Garrisons take their posts within the first distance and leave beyond the second.
const GARRISON_ARRIVES: f32 = 32.0 * TILE;
const GARRISON_LEAVES: f32 = 50.0 * TILE;
const MAX_ROAMING: usize = 6;
const SECONDS_BETWEEN_ROAMERS: f32 = 3.0;
/// The same by night.
const MAX_PROWLING: usize = 9;
const SECONDS_BETWEEN_PROWLERS: f32 = 2.0;
/// How much stronger whatever roams by night is. It is worth more, too.
const NIGHT_PERIL: f32 = 1.25;

#[derive(Component)]
pub struct Foe {
    pub kind: FoeKind,
    /// Who it was before it turned on the hero.
    pub person: Option<PersonId>,
    /// How the fight against it ends.
    pub outcome: Outcome,
    /// Seconds until somebody who runs is out of reach.
    pub running: Option<f32>,
    pub health: f32,
    /// How much stronger it is than others of its kind.
    pub peril: f32,
    /// How many times as much it endures as others in the same land.
    vigour: f32,
    /// Seconds of fire left.
    pub burning: f32,
    pub push: Vec2,
    pub flinch: f32,
    /// Whether it was sent after the hero and does not lose track of them.
    pub hunting: bool,
    /// Whether it is after the hero.
    pub alert: bool,
    /// Where to go first when something stands between it and the hero. Only people from a town
    /// know their way around.
    pub detour: Option<Vec2>,
    home: Vec2,
    cooldown: f32,
    pub windup: Option<f32>,
    /// Aimless walking while nothing is going on.
    stroll: Vec2,
    stroll_left: f32,
}

impl Foe {
    pub fn new(kind: FoeKind, home: Vec2, peril: f32) -> Self {
        // Named foes are the same wherever they live.
        let peril = if kind.is_unique() { 1.0 } else { peril };
        Self {
            kind,
            person: None,
            outcome: Outcome::Death,
            running: None,
            health: kind.stats().health * peril,
            peril,
            vigour: 1.0,
            burning: 0.0,
            push: Vec2::ZERO,
            flinch: 0.0,
            hunting: false,
            // People from a town only are foes because they have a reason.
            alert: kind.is_townsfolk(),
            detour: None,
            home,
            cooldown: 0.5,
            windup: None,
            stroll: Vec2::ZERO,
            stroll_left: 0.0,
        }
    }

    /// Makes it as strong as a quest demands, if it is not already.
    pub fn rise_to(&mut self, quest: QuestId) {
        self.peril = self.peril.max(quest.peril());
        self.vigour = quest.vigour();
        if self.person.is_some() && self.vigour > 1.0 {
            self.vigour *= LEADER;
        }
        self.health = self.stats().health;
    }

    /// Makes it at least this much stronger than others of its kind.
    pub fn grow_to(&mut self, peril: f32) {
        self.peril = self.peril.max(peril);
        self.health = self.stats().health;
    }

    pub fn stats(&self) -> emberfall_core::foe::Foe {
        let stats = self.kind.stats();
        emberfall_core::foe::Foe {
            name: self.person.map_or(stats.name, |person| person.info().name),
            health: stats.health * self.peril * self.vigour,
            damage: stats.damage * self.peril,
            xp: (stats.xp as f32 * self.peril) as u32,
            ..stats
        }
    }

    /// Middle of the body, given the transform at its feet.
    pub fn centre(&self, transform: &Transform) -> Vec2 {
        transform.translation.truncate() + Vec2::Y * self.stats().radius
    }
}

/// How much more than their followers those endure who lead them in the tales for experienced heroes.
const LEADER: f32 = 4.0;

/// What brought a foe into the world, and hence what removes it.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Origin {
    Garrison(PlaceId),
    Roaming,
    /// Waits for the hero because of a task of a quest.
    Quest(QuestId, usize),
    /// Lives there, and has had enough of the hero.
    Town,
}

/// Places whose garrison is currently in the world.
#[derive(Resource, Default)]
struct Manned(HashSet<PlaceId>);

#[derive(Component)]
struct HealthBar;

pub fn plugin(app: &mut App) {
    app.init_resource::<Manned>()
        .add_systems(OnEnter(Scene::World), |mut manned: ResMut<Manned>| {
            manned.0.clear();
        })
        .add_systems(
            Update,
            (man_garrisons, send_roamers, fight)
                .chain()
                .in_set(Play::Act),
        )
        .add_systems(Update, show_health.in_set(Play::Present));
}

/// What a foe is seen to fight with. Beasts and the drowned have only what they were born with.
fn weapon_of(foe: FoeKind) -> Option<WeaponId> {
    Some(match foe {
        FoeKind::Bandit => WeaponId::IronSword,
        FoeKind::BanditArcher => WeaponId::CrookedBow,
        FoeKind::Wight => WeaponId::RustySword,
        FoeKind::BanditChief
        | FoeKind::BarrowKing
        | FoeKind::CinderLord
        | FoeKind::OrcBerserker
        | FoeKind::Warlord => WeaponId::Greatsword,
        FoeKind::Orc => WeaponId::RustySword,
        FoeKind::OrcArcher => WeaponId::CrookedBow,
        FoeKind::FenWitch | FoeKind::OrcShaman => WeaponId::CrackedStaff,
        FoeKind::TurnedBlade | FoeKind::Guard => WeaponId::SteelSword,
        FoeKind::TurnedArcher => WeaponId::HuntingBow,
        FoeKind::TurnedMage => WeaponId::EmberStaff,
        FoeKind::Wolf
        | FoeKind::Bear
        | FoeKind::Spider
        | FoeKind::Scorpion
        | FoeKind::FrostTroll
        | FoeKind::Dragon
        | FoeKind::Drowned
        | FoeKind::EmberFiend
        // Bare fists.
        | FoeKind::Citizen => return None,
    })
}

/// Chieftains and kings are drawn like their followers, only larger.
pub fn scale_of(foe: FoeKind) -> f32 {
    match foe {
        FoeKind::BanditChief => 1.25,
        FoeKind::BarrowKing => 1.4,
        FoeKind::CinderLord => 1.6,
        FoeKind::FenWitch | FoeKind::Orc => 1.15,
        FoeKind::OrcArcher | FoeKind::OrcShaman => 1.1,
        FoeKind::OrcBerserker => 1.3,
        FoeKind::Warlord => 1.7,
        _ => 1.0,
    }
}

/// How much stronger people are who have heard of the hero.
fn match_for(hero: &Hero) -> f32 {
    1.0 + 0.08 * (hero.level - 1) as f32
}

pub fn spawn_foe(
    commands: &mut Commands,
    art: &Art,
    session: &Session,
    kind: FoeKind,
    at: Vec2,
    origin: Origin,
    person: Option<(PersonId, Outcome)>,
) -> Entity {
    // Somebody who has watched the hero fight is a match for them, whatever the land is like.
    let peril = match person {
        Some(_) => match_for(&session.hero),
        None if kind.is_townsfolk() => match_for(&session.hero),
        None => {
            let roams_by_night = origin == Origin::Roaming && session.daytime() == Daytime::Night;
            let share = if roams_by_night { NIGHT_PERIL } else { 1.0 };
            peril(session.seed, session.area, at.into()) * share
        }
    };
    let poses = person.map_or(&art.foes[&kind], |(person, _)| &art.people[&person]);
    let stats = kind.stats();
    let mut foe = Foe {
        person: person.map(|(person, _)| person),
        outcome: person.map_or(Outcome::Death, |(_, outcome)| outcome),
        ..Foe::new(kind, at, peril)
    };
    if let Origin::Quest(quest, _) = origin {
        foe.rise_to(quest);
    }
    let mut figure = commands.spawn((
        DespawnOnExit(Scene::World),
        foe,
        origin,
        Actor::bundle(poses.clone()),
        standing_at(at.x, at.y).with_scale(Vec2::splat(scale_of(kind)).extend(1.0)),
    ));
    figure.with_children(|parent| {
        parent.spawn(shadow(art, stats.radius * 2.1));
        let top = match kind {
            FoeKind::Dragon => 64.0,
            FoeKind::FrostTroll => 41.0,
            FoeKind::Wolf | FoeKind::Spider => 21.0,
            FoeKind::Bear | FoeKind::Scorpion => 26.0,
            _ => 28.0,
        };
        let width = stats.radius * 2.4;
        for (colour, layer) in [
            (Color::srgba(0.05, 0.04, 0.06, 0.8), 0.0003),
            (Color::srgb(0.78, 0.2, 0.18), 0.0004),
        ] {
            let mut bar = parent.spawn((
                Sprite {
                    color: colour,
                    custom_size: Some(Vec2::new(width, 2.0)),
                    ..default()
                },
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-width / 2.0, top, layer),
                Visibility::Hidden,
            ));
            if layer > 0.00035 {
                bar.insert(HealthBar);
            }
        }
    });
    if let Some(weapon) = weapon_of(kind) {
        arm(&mut figure, weapon);
    }
    figure.id()
}

fn man_garrisons(
    mut commands: Commands,
    art: Res<Art>,
    session: Res<Session>,
    mut manned: ResMut<Manned>,
    foes: Query<(Entity, &Origin)>,
) {
    let hero = Vec2::from(session.position);
    for place in PlaceId::ALL {
        if settlement_area(place) != session.area {
            continue;
        }
        let distance = match place.info().kind {
            // A cave is small enough to be manned as a whole.
            PlaceKind::Cave => 0.0,
            _ => hero.distance(tile_centre(place.info().tile).into()),
        };
        if distance > GARRISON_LEAVES && manned.0.remove(&place) {
            for (entity, origin) in &foes {
                if *origin == Origin::Garrison(place) {
                    commands.entity(entity).despawn();
                }
            }
        } else if distance < GARRISON_ARRIVES && manned.0.insert(place) {
            for (kind, post) in garrison(place) {
                if session.journal.is_slain(kind) {
                    continue;
                }
                spawn_foe(
                    &mut commands,
                    &art,
                    &session,
                    kind,
                    tile_centre(post).into(),
                    Origin::Garrison(place),
                    None,
                );
            }
        }
    }
}

/// Keeps a few foes roaming the wilds just out of sight, and forgets those left far behind.
fn send_roamers(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    mut dice: ResMut<Dice>,
    mut wait: Local<f32>,
    foes: Query<(Entity, &Origin, &Transform)>,
) {
    let hero = Vec2::from(session.position);
    let mut roaming = 0;
    for (entity, origin, transform) in &foes {
        if *origin != Origin::Roaming {
            continue;
        }
        if transform.translation.truncate().distance(hero) > OUT_OF_SIGHT * 1.8 {
            commands.entity(entity).despawn();
        } else {
            roaming += 1;
        }
    }
    *wait -= time.delta_secs();
    let daytime = session.daytime();
    let (most, pause) = match daytime {
        Daytime::Night => (MAX_PROWLING, SECONDS_BETWEEN_PROWLERS),
        _ => (MAX_ROAMING, SECONDS_BETWEEN_ROAMERS),
    };
    if *wait > 0.0 || roaming >= most {
        return;
    }
    *wait = pause;
    let direction = Vec2::from_angle(dice.range(0.0, std::f32::consts::TAU));
    let at = hero + direction * dice.range(OUT_OF_SIGHT, OUT_OF_SIGHT * 1.4);
    let tile = tile_at(at.x, at.y);
    if let Some(kind) = land.roaming_foe(tile, dice.unit(), daytime) {
        let at = tile_centre(tile).into();
        spawn_foe(
            &mut commands,
            &art,
            &session,
            kind,
            at,
            Origin::Roaming,
            None,
        );
    }
}

pub fn fight(
    mut commands: Commands,
    time: Res<Time>,
    land: Res<Land>,
    art: Res<Art>,
    mut dice: ResMut<Dice>,
    session: Res<Session>,
    player: Single<&Transform, (With<Player>, Without<Foe>)>,
    mut foes: Query<(
        Entity,
        &mut Foe,
        &mut Actor,
        &mut Transform,
        &mut Sprite,
        Option<&mut Armed>,
    )>,
    mut wounds: MessageWriter<Wound>,
) {
    let dt = time.delta_secs();
    let hero = player.translation.truncate();
    let bodies: Vec<_> = foes
        .iter()
        .map(|(entity, foe, _, transform, ..)| {
            (entity, transform.translation.truncate(), foe.stats().radius)
        })
        .collect();

    for (entity, mut foe, mut actor, mut transform, mut sprite, armed) in &mut foes {
        let stats = foe.stats();
        let at = transform.translation.truncate();
        let towards = hero - at;
        let distance = towards.length();
        let direction = towards.normalize_or_zero();
        foe.cooldown -= dt;
        foe.flinch -= dt;

        if distance < stats.sight * session.hero.conspicuousness() || foe.hunting {
            foe.alert = true;
        } else if foe.alert && distance > stats.sight * 2.2 {
            // Lost track of the hero: back to the post, and recover.
            foe.alert = false;
            foe.windup = None;
            foe.health = stats.health;
        }

        let mut velocity = Vec2::ZERO;
        if let Some(left) = &mut foe.running {
            *left -= dt;
            if *left <= 0.0 {
                commands.entity(entity).despawn();
            }
            velocity = -direction * stats.speed * 1.8;
        } else if let Some(left) = foe.windup {
            foe.windup = Some(left - dt);
            if left - dt <= 0.0 {
                foe.windup = None;
                foe.cooldown = stats.interval;
                let court = match foe.person {
                    _ if !foe.kind.is_townsfolk() => None,
                    Some(person) => person.info().home.court(),
                    None => session.court(),
                };
                strike(
                    &mut commands,
                    &art,
                    &foe,
                    &transform,
                    hero,
                    court,
                    &mut wounds,
                );
            }
        } else if foe.alert {
            let in_reach = match stats.tactic {
                Tactic::Melee => distance < stats.reach,
                Tactic::Ranged | Tactic::Caster(_) => distance < stats.reach,
                Tactic::Dragon => distance < stats.sight * 0.9,
            };
            if in_reach && foe.cooldown <= 0.0 {
                foe.windup = Some(WINDUP);
            } else {
                velocity = match stats.tactic {
                    Tactic::Ranged | Tactic::Caster(_) if distance < stats.reach * 0.5 => {
                        -direction
                    }
                    Tactic::Ranged | Tactic::Caster(_) if in_reach => Vec2::ZERO,
                    _ if distance < stats.reach * 0.7 => Vec2::ZERO,
                    _ => foe
                        .detour
                        .map_or(direction, |next| (next - at).normalize_or_zero()),
                } * stats.speed;
            }
        } else if at.distance(foe.home) > 60.0 {
            velocity = (foe.home - at).normalize_or_zero() * stats.speed * 0.7;
        } else {
            foe.stroll_left -= dt;
            if foe.stroll_left <= 0.0 {
                foe.stroll_left = dice.range(1.0, 3.5);
                foe.stroll = if dice.chance(0.5) {
                    Vec2::ZERO
                } else {
                    Vec2::from_angle(dice.range(0.0, std::f32::consts::TAU))
                };
            }
            velocity = foe.stroll * stats.speed * 0.3;
        }

        // Keep foes from standing inside each other.
        let mut crowding = Vec2::ZERO;
        for (other, place, radius) in &bodies {
            let apart = at - *place;
            let wanted = (radius + stats.radius) * 0.8;
            if *other != entity && apart.length() < wanted {
                crowding += apart.normalize_or(Vec2::X) * 40.0;
            }
        }

        let by = (velocity + crowding + foe.push) * dt;
        foe.push *= (-9.0 * dt).exp();
        let (x, y) = land.slide((at.x, at.y), (by.x, by.y), HALF_WIDTH);
        transform.translation.x = x;
        transform.translation.y = y;

        if let Some(mut armed) = armed {
            let windup = foe.windup.map(|left| 1.0 - (left / WINDUP).clamp(0.0, 1.0));
            armed.attack(direction, windup, stats.interval - foe.cooldown, foe.alert);
        }

        actor.velocity = velocity;
        actor.gaze = (foe.alert && foe.running.is_none()).then_some(direction);
        sprite.color = if foe.flinch > 0.0 {
            Color::srgb(1.0, 0.4, 0.35)
        } else if foe.windup.is_some() {
            Color::srgb(1.0, 0.8, 0.35)
        } else if foe.burning > 0.0 {
            Color::srgb(1.0, 0.65, 0.45)
        } else {
            Color::WHITE
        };
    }
}

/// Carries out an attack once its windup is over.
fn strike(
    commands: &mut Commands,
    art: &Art,
    foe: &Foe,
    transform: &Transform,
    hero: Vec2,
    court: Option<PlaceId>,
    wounds: &mut MessageWriter<Wound>,
) {
    let stats = foe.stats();
    let from = foe.centre(transform);
    let target = hero + Vec2::Y * 9.0;
    let Some(direction) = (target - from).try_normalize() else {
        return;
    };
    let distance = transform.translation.truncate().distance(hero);
    let mut shoot = |kind, direction: Vec2, range| {
        let muzzle = from + direction * stats.radius;
        Shot::spawn(
            commands,
            art,
            kind,
            muzzle,
            direction,
            range,
            stats.damage,
            true,
        );
    };
    match stats.tactic {
        Tactic::Ranged => shoot(ShotKind::Arrow, direction, stats.reach * 1.6),
        Tactic::Caster(element) => {
            shoot(ShotKind::Spell(element), direction, stats.reach * 1.5);
        }
        Tactic::Dragon if distance > stats.reach => {
            for step in -2..=2 {
                let angle = Vec2::from_angle(step as f32 * 0.22);
                shoot(
                    ShotKind::Spell(Element::Fire),
                    angle.rotate(direction),
                    stats.sight,
                );
            }
        }
        // Stepping back during the windup evades the blow.
        Tactic::Melee | Tactic::Dragon if distance < stats.reach * 1.2 => {
            wounds.write(Wound {
                damage: stats.damage,
                push: direction * 110.0,
                court,
            });
        }
        Tactic::Melee | Tactic::Dragon => {}
    }
}

fn show_health(
    foes: Query<(&Foe, &Children)>,
    mut bars: Query<(&mut Sprite, &mut Visibility, Has<HealthBar>), (Without<Foe>, Without<Hand>)>,
) {
    for (foe, children) in &foes {
        let stats = foe.stats();
        let share = (foe.health / stats.health).clamp(0.0, 1.0);
        // The shadow is the first child; the bars follow.
        for child in children.iter().skip(1) {
            let Ok((mut sprite, mut visibility, is_fill)) = bars.get_mut(child) else {
                continue;
            };
            visibility.set_if_neq(if share < 1.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if is_fill {
                sprite.custom_size = Some(Vec2::new(stats.radius * 2.4 * share, 2.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foes_of_late_quests_are_stronger_and_their_leaders_most_of_all() {
        let grown = |kind, person, quest| {
            let mut foe = Foe {
                person,
                ..Foe::new(kind, Vec2::ZERO, 1.4)
            };
            foe.rise_to(quest);
            assert_eq!(foe.health, foe.stats().health);
            foe.stats()
        };
        let early = grown(FoeKind::Wight, None, QuestId::WolvesAtTheGate);
        let late = grown(FoeKind::Wight, None, QuestId::TheFirstMourner);
        assert_eq!(early.health, FoeKind::Wight.stats().health * 1.4);
        assert!(late.health > 5.0 * early.health);
        assert!(late.damage > 2.0 * early.damage && late.damage < 4.0 * early.damage);
        let ithmar = Some(PersonId::Ithmar);
        let leader = grown(FoeKind::TurnedMage, ithmar, QuestId::TheFirstMourner);
        assert!(leader.health > 4.0 * late.health);
    }
}
