//! People come and go with the quests they belong to and with the hours of the day.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::daytime::is_between;
use emberfall_core::horse::STABLE_HOURS;
use emberfall_core::people::{Berth, PersonId, absence, spare_beds};
use emberfall_core::world::{AreaId, AreaMap, TILE, distance, tile_at, tile_centre};

use crate::actor::{Actor, depth, shadow, standing_at};
use crate::art::Art;
use crate::folk::{Interactable, QuestMark};
use crate::player::{OUT_OF_SIGHT, Player};
use crate::{Land, Play, Scene, Session, bustle, market};

/// Faster than a stroll: they know where they are going.
const PACE: f32 = 34.0;
/// How close to a door people begin to fade into it.
const THRESHOLD: f32 = 12.0;

/// Somebody who belongs to an area, with a name or as the n-th of those without.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Soul {
    Person(PersonId),
    Stranger(usize),
    /// Somebody without a name who sells things, by the number of their stall.
    Seller(usize),
    /// Whoever sells the horses at the stables.
    Groom,
}

/// What somebody is doing, as far as an area is concerned.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Elsewhere,
    Up((i32, i32)),
    Asleep(Berth, (i32, i32)),
}

/// Marks a sleeping figure.
#[derive(Component)]
pub struct Dreamer;

/// Somebody whom the hours of the day do not concern: they fight, or they lie unconscious.
#[derive(Component)]
pub struct Occupied;

/// On the way from or to bed.
#[derive(Component)]
pub struct Commute {
    /// What is left of the way, with the next step last.
    way: Vec<Vec2>,
    /// Whether they are gone at the end of it.
    leaves: bool,
}

impl Commute {
    /// On the way to somewhere else in the same area, given the steps in their order.
    pub fn along(way: Vec<(i32, i32)>) -> Self {
        let steps = way.into_iter().rev();
        Self {
            way: steps.map(|tile| tile_centre(tile).into()).collect(),
            leaves: false,
        }
    }
}

/// The beds that are left for people without a name, and for the hero.
#[derive(Resource, Default)]
pub struct Lodging(Vec<(i32, i32)>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Lodging>()
        .add_systems(OnEnter(Scene::World), prepare)
        .add_systems(Update, (gather, commute).chain().in_set(Play::Act));
}

fn beds_to_spare(area: AreaId) -> Vec<(i32, i32)> {
    match area {
        AreaId::Interior(building) => spare_beds(building),
        _ => vec![],
    }
}

/// Whether a bed is free for the hero at any hour.
pub fn is_free_bed(land: &AreaMap, tile: (i32, i32)) -> bool {
    let taken = land.residents().len();
    beds_to_spare(land.id())
        .iter()
        .skip(taken)
        .any(|bed| *bed == tile)
}

fn prepare(land: Res<Land>, mut lodging: ResMut<Lodging>) {
    lodging.0 = beds_to_spare(land.id());
}

/// What tells strangers apart.
fn pick_of(number: usize, tile: (i32, i32)) -> usize {
    number + tile.0 as usize
}

impl Soul {
    fn all(land: &AreaMap) -> impl Iterator<Item = Self> + use<> {
        let strangers = 0..land.residents().len();
        let people = PersonId::ALL.into_iter().map(Self::Person);
        // Where somebody with a name stands, nobody else is needed.
        let stalls = land.stalls().iter().enumerate();
        let unmanned = stalls.filter(|(_, stall)| stall.keeper.is_none());
        let sellers: Vec<_> = unmanned.map(|(number, _)| Self::Seller(number)).collect();
        let strangers = strangers.map(Self::Stranger);
        let groom = land.stables().map(|_| Self::Groom);
        people.chain(strangers).chain(sellers).chain(groom)
    }

    fn state(self, hour: f32, session: &Session, land: &AreaMap, lodging: &Lodging) -> State {
        let here = land.id();
        match self {
            Self::Person(person) => {
                let journal = &session.journal;
                let travels = || journal.company().any(|(_, mate)| mate.person == person);
                let night = person.is_asleep(hour).then(|| person.sleeps_at()).flatten();
                let area = night.map_or_else(|| person.area(), |(area, _)| area);
                if area != here || !person.is_present(journal) || travels() {
                    return State::Elsewhere;
                }
                match (person.berth(), night) {
                    (Some(berth), Some((_, bed))) => State::Asleep(berth, bed),
                    _ => State::Up(person.tile()),
                }
            }
            Self::Stranger(number) => {
                let Some(tile) = land.residents().get(number).copied() else {
                    return State::Elsewhere;
                };
                let absence = absence(here, pick_of(number, tile));
                if absence.is_none_or(|absence| !is_between(hour, absence)) {
                    return State::Up(tile);
                }
                match (here, lodging.0.get(number)) {
                    (AreaId::Interior(building), Some(bed)) => {
                        State::Asleep(Berth::Bed(building, *bed), *bed)
                    }
                    _ => State::Elsewhere,
                }
            }
            Self::Seller(number) => match land.stalls().get(number) {
                Some(stall) if stall.is_open(number, hour) => State::Up(stall.seat()),
                _ => State::Elsewhere,
            },
            Self::Groom => match land.stables() {
                Some(stables) if is_between(hour, STABLE_HOURS) => State::Up(stables.groom),
                _ => State::Elsewhere,
            },
        }
    }

    /// The door through which they leave and come back, seen from a tile.
    fn door(self, land: &AreaMap, from: (i32, i32)) -> Option<(i32, i32)> {
        if let AreaId::Interior(_) = land.id() {
            return land.portals().first().map(|way_out| way_out.tile);
        }
        let home = match self {
            Self::Person(person) => person.sleeps_at().map(|(area, _)| area),
            Self::Stranger(_) | Self::Seller(_) | Self::Groom => None,
        };
        let doors = land.portals().iter().filter(|portal| match home {
            Some(home) => portal.to == home,
            None => matches!(portal.to, AreaId::Interior(_)),
        });
        doors
            .map(|portal| portal.tile)
            .min_by(|a, b| distance(*a, from).total_cmp(&distance(*b, from)))
    }

    /// Where they step into view or out of it.
    fn wing(self, land: &AreaMap, state: State, from: (i32, i32)) -> Option<(i32, i32)> {
        match state {
            State::Elsewhere => self.door(land, from),
            State::Up(tile) => Some(tile),
            State::Asleep(_, bed) => Some(land.free_near(bed)),
        }
    }
}

/// Puts everybody where they belong, and sends those on their way for whom it is time.
pub fn gather(
    mut commands: Commands,
    art: Res<Art>,
    session: Res<Session>,
    land: Res<Land>,
    lodging: Res<Lodging>,
    player: Single<&Transform, With<Player>>,
    mut last: Local<f32>,
    figures: Query<(Entity, &Soul, &Transform, Has<Dreamer>, Has<Commute>), Without<Occupied>>,
    occupied: Query<&Soul, With<Occupied>>,
) {
    let hero = player.translation.truncate();
    let hour = session.hour();
    // Whoever enters an area finds everybody in their place.
    let before = if land.is_changed() { hour } else { *last };
    *last = hour;
    let known: HashMap<_, _> = figures
        .iter()
        .map(|(entity, soul, at, dreams, walks)| (*soul, (entity, at, dreams, walks)))
        .collect();
    let occupied: HashSet<_> = occupied.iter().copied().collect();
    for soul in Soul::all(&land) {
        let is_out = |soul| matches!(soul, Soul::Person(person) if session.is_knocked_out(person));
        if occupied.contains(&soul) || is_out(soul) {
            continue;
        }
        let now = soul.state(hour, &session, &land, &lodging);
        let figure = known.get(&soul);
        let is_settled = match (figure, now) {
            (None, State::Elsewhere) | (Some((.., true)), _) => true,
            (Some((_, _, dreams, _)), State::Up(_)) => !dreams,
            (Some((_, _, dreams, _)), State::Asleep(..)) => *dreams,
            _ => false,
        };
        if is_settled {
            continue;
        }
        let was = soul.state(before, &session, &land, &lodging);
        // Only the time of day sends people on foot, and nobody watches those far away.
        let way = |from: (i32, i32), to: State| {
            let is_near = Vec2::from(tile_centre(from)).distance(hero) < OUT_OF_SIGHT * 1.5;
            if was == now || !is_near {
                return None;
            }
            let mut way = land.path(from, soul.wing(&land, to, from)?)?;
            way.reverse();
            Some(way.into_iter().map(|tile| spot(&land, tile)))
        };
        if let Some((entity, at, dreams, _)) = figure {
            let from = tile_at(at.translation.x, at.translation.y);
            if !dreams && let Some(way) = way(from, now) {
                commands.entity(*entity).insert(Commute {
                    way: way.collect(),
                    leaves: true,
                });
                continue;
            }
            commands.entity(*entity).despawn();
        }
        let goal = match now {
            State::Elsewhere => continue,
            State::Up(tile) | State::Asleep(_, tile) => tile,
        };
        let start = soul.wing(&land, was, goal);
        let way = start.and_then(|start| Some((start, way(start, now)?.collect())));
        match (now, way) {
            (State::Asleep(berth, bed), None) => lay_down(&mut commands, &art, soul, berth, bed),
            (_, None) => {
                stand(&mut commands, &art, &land, soul, goal, goal);
            }
            (_, Some((start, way))) => {
                let leaves = matches!(now, State::Asleep(..));
                let figure = stand(&mut commands, &art, &land, soul, start, goal);
                commands.entity(figure).insert(Commute { way, leaves });
            }
        }
    }
}

/// Sends somebody from where they have no business to be to where they belong at this hour.
pub fn send_home(
    commands: &mut Commands,
    art: &Art,
    session: &Session,
    land: &AreaMap,
    lodging: &Lodging,
    person: PersonId,
    at: Vec2,
) {
    let soul = Soul::Person(person);
    let now = soul.state(session.hour(), session, land, lodging);
    let from = tile_at(at.x, at.y);
    // Whoever does not find the way is put there.
    let way = soul.wing(land, now, from);
    let Some(way) = way.and_then(|goal| land.path(from, goal)) else {
        return;
    };
    let way = way.into_iter().rev();
    let way = way.map(|tile| spot(land, tile)).collect();
    let leaves = !matches!(now, State::Up(_));
    let figure = stand(commands, art, land, soul, from, from);
    commands.entity(figure).insert(Commute { way, leaves });
}

/// Where somebody stands who is on a tile. Behind a stall, that is the middle of it.
fn spot(land: &AreaMap, tile: (i32, i32)) -> Vec2 {
    let at = Vec2::from(tile_centre(tile));
    match land.stall_manned_from(tile) {
        Some(stall) => Vec2::new((stall.tile.0 + 1) as f32 * TILE, at.y),
        None => at,
    }
}

fn stand(
    commands: &mut Commands,
    art: &Art,
    land: &AreaMap,
    soul: Soul,
    tile: (i32, i32),
    home: (i32, i32),
) -> Entity {
    let Vec2 { x, y } = spot(land, tile);
    let scoped = (DespawnOnExit(Scene::World), soul);
    let figure = match soul {
        Soul::Stranger(number) => {
            let pick = pick_of(number, home);
            let figure = commands
                .spawn((
                    scoped,
                    Interactable::Resident(pick),
                    Actor::bundle(art.residents[pick % art.residents.len()].clone()),
                    standing_at(x, y),
                ))
                .with_child(shadow(art, 14.0))
                .id();
            bustle::occupy(commands, art, land, figure, number, home);
            figure
        }
        Soul::Seller(number) => {
            let trade = land.stalls()[number].trade;
            commands
                .spawn((
                    scoped,
                    Interactable::Seller(trade, number),
                    Actor::bundle(art.sellers[&trade].clone()),
                    standing_at(x, y),
                ))
                .with_child(shadow(art, 14.0))
                .id()
        }
        Soul::Groom => commands
            .spawn((
                scoped,
                Interactable::Groom,
                Actor::bundle(art.groom.clone()),
                standing_at(x, y),
            ))
            .with_child(shadow(art, 14.0))
            .id(),
        Soul::Person(person) => {
            let size = if person.info().is_child { 0.78 } else { 1.0 };
            // The cloth of a stall would hide it.
            let is_behind_stall = land.stall_manned_from(home).is_some();
            let mark = if is_behind_stall { 52.0 } else { 33.0 };
            commands
                .spawn((
                    scoped,
                    Interactable::Person(person),
                    Actor::bundle(art.people[&person].clone()),
                    standing_at(x, y).with_scale(Vec2::splat(size).extend(1.0)),
                ))
                .with_children(|parent| {
                    parent.spawn(shadow(art, 14.0));
                    parent.spawn((
                        QuestMark(person),
                        label(FontWeight::BOLD, 48.0, Color::srgb(1.0, 0.82, 0.3)),
                        Transform::from_xyz(0.0, mark, 1.0).with_scale(Vec3::splat(0.3)),
                    ));
                    market::hang_sign(parent, art, person);
                })
                .id()
        }
    };
    if let Some(stall) = land.stall_manned_from(home) {
        commands.entity(figure).insert(market::Hawker(stall.trade));
    }
    figure
}

fn label(weight: FontWeight, size: f32, colour: Color) -> impl Bundle {
    (
        Text2d::default(),
        TextFont {
            font_size: FontSize::Px(size),
            weight,
            ..default()
        },
        TextColor(colour),
    )
}

fn lay_down(commands: &mut Commands, art: &Art, soul: Soul, berth: Berth, tile: (i32, i32)) {
    let image = match soul {
        Soul::Person(person) => art.sleepers.get(&person).cloned().unwrap_or_default(),
        Soul::Stranger(number) | Soul::Seller(number) => {
            art.sleeping_residents[number % art.sleeping_residents.len()].clone()
        }
        // Sleeps in the hay, where nobody sees it.
        Soul::Groom => return,
    };
    let (x, y) = tile_centre(tile);
    // Drawn on top of the bed, whose picture stands at the edge of its tile.
    let foot = y - TILE / 2.0 + 1.0;
    let (place, top) = match berth {
        Berth::Bed(..) => (Vec3::new(x, foot, depth(foot) + 0.0001), 27.0),
        Berth::Floor(..) | Berth::Rough => (standing_at(x, foot).translation, 15.0),
    };
    let mut figure = commands.spawn((
        DespawnOnExit(Scene::World),
        soul,
        Dreamer,
        Sprite::from_image(image),
        Anchor::BOTTOM_CENTER,
        Transform::from_translation(place),
    ));
    if let Soul::Person(person) = soul {
        figure.insert(Interactable::Sleeper(person));
    }
    figure.with_child(snore(top + 4.0));
}

/// What is heard from somebody whose head is that far above the ground.
pub fn snore(height: f32) -> impl Bundle {
    (
        label(FontWeight::NORMAL, 36.0, Color::srgba(0.8, 0.86, 1.0, 0.8)),
        Transform::from_xyz(9.0, height, 1.0).with_scale(Vec3::splat(0.22)),
        Snore,
    )
}

/// The letters above a sleeper.
#[derive(Component)]
struct Snore;

fn commute(
    mut commands: Commands,
    time: Res<Time>,
    mut walkers: Query<(
        Entity,
        &mut Commute,
        &mut Actor,
        &mut Transform,
        &mut Sprite,
    )>,
    mut snores: Query<&mut Text2d, With<Snore>>,
) {
    let letters = 1 + (time.elapsed_secs() * 0.9) as usize % 3;
    for mut text in &mut snores {
        if text.0.len() != letters {
            text.0 = "z".repeat(letters);
        }
    }
    for (entity, mut commute, mut actor, mut transform, mut sprite) in &mut walkers {
        let at = transform.translation.truncate();
        let Some(next) = commute.way.last().copied() else {
            if commute.leaves {
                commands.entity(entity).despawn();
            } else {
                commands.entity(entity).remove::<Commute>();
                actor.velocity = Vec2::ZERO;
                actor.gaze = Some(Vec2::NEG_Y);
                sprite.color.set_alpha(1.0);
            }
            continue;
        };
        let step = PACE * time.delta_secs();
        let to = next - at;
        if to.length() <= step {
            commute.way.pop();
        }
        let moved = at + to.clamp_length_max(step);
        actor.gaze = None;
        actor.velocity = to.normalize_or_zero() * PACE;
        transform.translation.x = moved.x;
        transform.translation.y = moved.y;
        let end = commute.way.first().filter(|_| commute.leaves);
        let left = end.map_or(THRESHOLD, |end| end.distance(moved));
        sprite.color.set_alpha((left / THRESHOLD).clamp(0.0, 1.0));
    }
}
