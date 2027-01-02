//! The law on the street: who has seen it, the guards who come for the hero, and those who were
//! beaten and lie there.

use std::collections::HashSet;

use bevy::prelude::*;
use emberfall_core::foe::FoeKind;
use emberfall_core::law::{Crime, KNOCKED_OUT};
use emberfall_core::people::PersonId;
use emberfall_core::places::PlaceId;
use emberfall_core::quest::Outcome;
use emberfall_core::world::{AreaId, cell_door, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::{Art, knocked_out};
use crate::foes::{self, Foe, Origin, spawn_foe};
use crate::folk::Interactable;
use crate::hud::Toasts;
use crate::menu::{Menu, Page};
use crate::player::{self, CHEST_HEIGHT, HALF_WIDTH, Player};
use crate::routines::{self, Lodging, Occupied, Soul, send_home, snore};
use crate::{Dice, Land, Play, Scene, Session};

/// How many guards walk the streets of a city.
const PATROLS: usize = 6;
/// How far people look when somebody breaks a lock. It is less for a quiet hero.
const ATTENTION: f32 = 130.0;
/// From how far away a guard recognises a hero who owes something.
const SIGHT: f32 = 170.0;
/// Seconds until a guard gives up on a hero who is out of sight.
const INTEREST: f32 = 5.0;
/// Close enough to lay a hand on somebody's shoulder.
const GRASP: f32 = 24.0;
const ROUND: f32 = 30.0;
/// A hero who runs for it gets away.
const CHASE: f32 = 92.0;
/// Seconds until the way to somebody who moves is looked up again.
const SECOND_THOUGHTS: f32 = 0.4;
/// Flat on the ground, below everybody who is still on their feet.
const FLOOR: f32 = 1.5;

/// What the hero has done just now, until the street has taken note of it.
#[derive(Resource, Default)]
pub struct Trouble {
    /// Crimes that only count if somebody sees them, and where.
    pub crimes: Vec<(Crime, PlaceId)>,
    /// People the hero raises a hand against.
    pub attacked: Vec<PersonId>,
    /// Where guards without a name went down.
    pub beaten: Vec<Vec2>,
    /// What the hero is told once the world goes on, also after a door or a night in the cell.
    pub news: Vec<String>,
}

impl Trouble {
    /// Commits a crime that is known to the watch in any case.
    pub fn charge(&mut self, session: &mut Session, crime: Crime, place: PlaceId) {
        if let Some(charge) = session.commit(crime, place) {
            self.news.push(charge.to_string());
        }
    }
}

/// A guard on their round.
#[derive(Component, Default)]
pub struct Guard {
    /// Where the round leads next.
    goal: Option<Vec2>,
    /// Seconds until they move on.
    pause: f32,
    /// Seconds for which they still look for the hero.
    interest: f32,
}

/// A way around whatever stands between somebody and where they want to go.
#[derive(Component, Default)]
struct Route {
    /// With the next step last.
    way: Vec<Vec2>,
    /// Seconds until it is looked up again.
    left: f32,
}

/// Somebody who lies where they went down. Those with a name are known to the adventure.
#[derive(Component)]
struct Unconscious {
    person: Option<PersonId>,
    /// Seconds until a guard without a name is back on their feet.
    left: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Trouble>()
        .add_systems(OnEnter(Scene::Title), |mut trouble: ResMut<Trouble>| {
            *trouble = Trouble::default();
        })
        .add_systems(OnEnter(Scene::World), man_watch)
        .add_systems(
            Update,
            (
                sit,
                patrol,
                (turn_on_hero, calm_down, get_up, lay_out).after(routines::gather),
                find_ways,
            )
                .chain()
                .before(foes::fight)
                .in_set(Play::Act),
        )
        // A door may already be closing behind the hero, or a page be open.
        .add_systems(
            Update,
            bear_witness.after(Play::Act).run_if(in_state(Scene::World)),
        )
        .add_systems(Update, tell.in_set(Play::Present));
}

fn tell(mut trouble: ResMut<Trouble>, mut toasts: ResMut<Toasts>) {
    if !trouble.news.is_empty() {
        trouble.news.drain(..).for_each(|news| toasts.push(news));
    }
}

/// Whether nothing blocks the view between two people, given the points where they stand.
fn sees(land: &Land, from: Vec2, to: Vec2) -> bool {
    let eyes = Vec2::Y * CHEST_HEIGHT;
    player::sees(land, from + eyes, to + eyes)
}

/// Whether anybody who is awake can see what the hero does.
fn bear_witness(
    mut session: ResMut<Session>,
    mut trouble: ResMut<Trouble>,
    land: Res<Land>,
    player: Single<&Transform, With<Player>>,
    people: Query<(&Interactable, &GlobalTransform)>,
) {
    if trouble.crimes.is_empty() {
        return;
    }
    let hero = player.translation.truncate();
    let attention = ATTENTION * session.hero.conspicuousness();
    let is_seen = people.iter().any(|(thing, place)| {
        let at = place.translation().truncate();
        matches!(
            thing,
            Interactable::Person(_)
                | Interactable::Resident(_)
                | Interactable::Seller(..)
                | Interactable::Guard(_)
        ) && at.distance(hero) < attention
            && sees(&land, at, hero)
    });
    for (crime, place) in std::mem::take(&mut trouble.crimes) {
        if is_seen {
            trouble.news.push("Somebody has seen you!".into());
            trouble.charge(&mut session, crime, place);
        }
    }
}

/// Puts a guard without a name on the street.
fn post(commands: &mut Commands, art: &Art, at: Vec2) {
    commands
        .spawn((
            DespawnOnExit(Scene::World),
            Guard::default(),
            Route::default(),
            Interactable::Guard(at.x as usize),
            Actor::bundle(art.foes[&FoeKind::Guard].clone()),
            standing_at(at.x, at.y),
        ))
        .with_child(shadow(art, 14.0));
}

fn man_watch(mut commands: Commands, art: Res<Art>, land: Res<Land>, session: Res<Session>) {
    match land.id() {
        AreaId::City(_) => {
            // Nobody is caught before they have looked around.
            let hero = Vec2::from(session.position);
            let posts = land.portals().iter().map(|door| tile_centre(door.tile));
            let posts: Vec<Vec2> = posts
                .map(Vec2::from)
                .filter(|post| post.distance(hero) > SIGHT * 1.3)
                .collect();
            for i in 0..PATROLS.min(posts.len()) {
                post(&mut commands, &art, posts[i * posts.len() / PATROLS]);
            }
        }
        AreaId::Interior(building) if building.place.gaol() == Some(building) => {
            let post_at = tile_centre(land.free_near(GAOLER));
            post(&mut commands, &art, post_at.into());
            if let Some(door) = cell_door(building).filter(|_| session.prisoner_of().is_some()) {
                let (x, y) = tile_centre(door);
                commands.spawn((
                    DespawnOnExit(Scene::World),
                    Interactable::Cell,
                    Transform::from_xyz(x, y, 0.0),
                ));
            }
        }
        _ => {}
    }
}

/// Where the guard of a gaol begins their round, out of sight of the cell.
const GAOLER: (i32, i32) = (4, 7);

/// Tells a hero who has just been locked up what there is to do.
fn sit(land: Res<Land>, session: Res<Session>, mut menu: ResMut<Menu>) {
    if land.is_changed() && session.prisoner_of().is_some() {
        menu.open(Page::Cell);
    }
}

/// Whether somebody can walk from one point straight to another.
pub fn is_clear(land: &Land, from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / 4.0).ceil().max(1.0);
    (1..=steps as i32).all(|step| {
        let at = from.lerp(to, step as f32 / steps);
        land.fits(at.x, at.y, HALF_WIDTH)
    })
}

impl Route {
    /// Where to go first on the way to a goal. It is the goal itself when nothing is in between.
    fn next(&mut self, land: &Land, from: Vec2, goal: Vec2, seconds: f32) -> Option<Vec2> {
        if is_clear(land, from, goal) {
            self.way.clear();
            return Some(goal);
        }
        self.left -= seconds;
        if self.way.is_empty() || self.left <= 0.0 {
            self.left = SECOND_THOUGHTS;
            let way = land.path(tile_at(from.x, from.y), tile_at(goal.x, goal.y))?;
            self.way = way
                .into_iter()
                .rev()
                .map(|tile| tile_centre(tile).into())
                .collect();
        }
        while self
            .way
            .last()
            .is_some_and(|next| next.distance(from) < 2.0)
        {
            self.way.pop();
        }
        self.way.last().copied()
    }
}

/// Guards walk their rounds until they see a hero whose name is on the list.
fn patrol(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    mut dice: ResMut<Dice>,
    mut menu: ResMut<Menu>,
    mut toasts: ResMut<Toasts>,
    player: Single<&Transform, With<Player>>,
    mut guards: Query<
        (Entity, &mut Guard, &mut Route, &mut Actor, &mut Transform),
        Without<Player>,
    >,
) {
    let Some(city) = session.court() else { return };
    let dt = time.delta_secs();
    let hero = player.translation.truncate();
    let is_wanted = session.bounty_in(city) > 0
        && session.aboard().is_none()
        && session.prisoner_of().is_none();
    let is_hunted = session.is_hunted_in(city);
    let sight = SIGHT * session.hero.conspicuousness();
    for (entity, mut guard, mut route, mut actor, mut transform) in &mut guards {
        let at = transform.translation.truncate();
        let distance = at.distance(hero);
        guard.interest -= dt;
        if !is_wanted {
            guard.interest = 0.0;
        } else if distance < sight && sees(&land, at, hero) {
            if guard.interest <= 0.0 {
                toasts.push(if is_hunted {
                    "Guard: \"That is the one!\""
                } else {
                    "Guard: \"You there. Stand still.\""
                });
            }
            guard.interest = INTEREST;
            if is_hunted {
                commands.entity(entity).despawn();
                draw_sword(&mut commands, &art, &session, at, city);
                continue;
            }
            if distance < GRASP {
                actor.velocity = Vec2::ZERO;
                guard.interest = 0.0;
                menu.open(Page::Arrest(city));
                return;
            }
        }
        let (goal, pace) = if guard.interest > 0.0 {
            (Some(hero), CHASE)
        } else {
            guard.pause -= dt;
            if guard.goal.is_some_and(|goal| goal.distance(at) < 4.0) {
                guard.goal = None;
                guard.pause = dice.range(2.0, 7.0);
            } else if guard.goal.is_none() && guard.pause <= 0.0 {
                guard.goal = Some(somewhere(&land, at, &mut dice));
            }
            (guard.goal, ROUND)
        };
        let next = goal.map(|goal| route.next(&land, at, goal, dt));
        if next == Some(None) {
            // There is no way, so they think of something else.
            guard.goal = None;
            guard.pause = 1.0;
        }
        let to = next.flatten().map_or(Vec2::ZERO, |next| next - at);
        let by = to.clamp_length_max(pace * dt);
        let (x, y) = land.slide((at.x, at.y), (by.x, by.y), HALF_WIDTH);
        transform.translation.x = x;
        transform.translation.y = y;
        actor.velocity = to.normalize_or_zero() * pace;
        actor.gaze = (guard.interest > 0.0).then_some(hero - at);
    }
}

/// The next stop of a round: some door of a city, or a few steps across a room.
fn somewhere(land: &Land, at: Vec2, dice: &mut Dice) -> Vec2 {
    let doors = land.portals();
    let tile = if let AreaId::City(_) = land.id() {
        doors[dice.range(0.0, doors.len() as f32 - 0.01) as usize].tile
    } else {
        let (x, y) = tile_at(at.x, at.y);
        let mut steps = || dice.range(-7.0, 7.0) as i32;
        land.free_near((x + steps(), y + steps()))
    };
    tile_centre(tile).into()
}

/// Turns a guard without a name into a foe.
fn draw_sword(commands: &mut Commands, art: &Art, session: &Session, at: Vec2, city: PlaceId) {
    let guard = spawn_foe(
        commands,
        art,
        session,
        FoeKind::Guard,
        at,
        Origin::Town,
        None,
    );
    commands
        .entity(guard)
        .insert((Route::default(), Interactable::Surrender(city)));
}

/// Nobody puts up with being attacked.
fn turn_on_hero(
    mut commands: Commands,
    art: Res<Art>,
    mut session: ResMut<Session>,
    mut trouble: ResMut<Trouble>,
    figures: Query<(Entity, &Soul, &Transform), Without<Occupied>>,
) {
    if trouble.attacked.is_empty() {
        return;
    }
    for person in std::mem::take(&mut trouble.attacked) {
        let mut figures = figures.iter();
        let Some((figure, _, at)) = figures.find(|(_, soul, _)| **soul == Soul::Person(person))
        else {
            continue;
        };
        commands.entity(figure).despawn();
        let (kind, crime) = if person.is_guard() {
            (FoeKind::Guard, Crime::Resistance)
        } else {
            (FoeKind::Citizen, Crime::Assault)
        };
        let foe = spawn_foe(
            &mut commands,
            &art,
            &session,
            kind,
            at.translation.truncate(),
            Origin::Town,
            Some((person, Outcome::Death)),
        );
        let mut foe = commands.entity(foe);
        foe.insert((Soul::Person(person), Occupied, Route::default()));
        let home = person.info().home;
        if let Some(city) = home.court().filter(|_| person.is_guard()) {
            foe.insert(Interactable::Surrender(city));
        }
        trouble.charge(&mut session, crime, home);
    }
}

/// Whoever has lost the hero, or has no reason to go after them any more, goes back to what they
/// were doing.
fn calm_down(
    mut commands: Commands,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    lodging: Res<Lodging>,
    foes: Query<(Entity, &Foe, &Transform)>,
) {
    let is_hunted = session
        .court()
        .is_some_and(|city| session.is_hunted_in(city));
    for (entity, foe, at) in &foes {
        if !foe.kind.is_townsfolk() || foe.health <= 0.0 {
            continue;
        }
        let at = at.translation.truncate();
        // Whoever has paid for it is forgiven.
        let is_settled = |person: PersonId| {
            let city = person.info().home.court();
            city.is_some_and(|city| session.bounty_in(city) == 0)
        };
        match foe.person {
            Some(person) if !foe.alert || is_settled(person) => {
                commands.entity(entity).despawn();
                send_home(&mut commands, &art, &session, &land, &lodging, person, at);
            }
            None if !foe.alert || !is_hunted => {
                commands.entity(entity).despawn();
                post(&mut commands, &art, at);
            }
            _ => {}
        }
    }
}

/// Brings everybody back to their feet whose time has come.
fn get_up(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    lodging: Res<Lodging>,
    mut lying: Query<(Entity, &mut Unconscious, &Transform)>,
) {
    for (entity, mut unconscious, at) in &mut lying {
        let at = at.translation.truncate();
        unconscious.left -= time.delta_secs();
        match unconscious.person {
            Some(person) if !session.is_knocked_out(person) => {
                commands.entity(entity).despawn();
                send_home(&mut commands, &art, &session, &land, &lodging, person, at);
            }
            None if unconscious.left <= 0.0 => {
                commands.entity(entity).despawn();
                post(&mut commands, &art, at);
            }
            _ => {}
        }
    }
}

/// Lays everybody on the ground who was knocked out.
fn lay_out(
    mut commands: Commands,
    session: Res<Session>,
    mut trouble: ResMut<Trouble>,
    mut images: ResMut<Assets<Image>>,
    lying: Query<&Unconscious>,
) {
    let known: HashSet<_> = lying.iter().filter_map(|lying| lying.person).collect();
    let people = session.unconscious();
    let people = people.filter(|(person, _)| !known.contains(person));
    let mut fallen: Vec<_> = people
        .map(|(person, at)| (Some(person), at.into()))
        .collect();
    if !trouble.beaten.is_empty() {
        fallen.extend(trouble.beaten.drain(..).map(|at| (None, at)));
    }
    for (person, at) in fallen {
        let mut figure = commands.spawn((
            DespawnOnExit(Scene::World),
            Unconscious {
                person,
                left: KNOCKED_OUT,
            },
            Sprite::from_image(images.add(knocked_out(person))),
            Transform::from_translation(at.extend(FLOOR)),
        ));
        figure.with_child(snore(9.0));
        if let Some(person) = person {
            figure.insert((
                Soul::Person(person),
                Occupied,
                Interactable::Unconscious(person),
            ));
        }
    }
}

/// People from a town walk around houses and not against them.
fn find_ways(
    time: Res<Time>,
    land: Res<Land>,
    player: Single<&Transform, (With<Player>, Without<Foe>)>,
    mut foes: Query<(&mut Foe, &mut Route, &Transform)>,
) {
    let hero = player.translation.truncate();
    for (mut foe, mut route, at) in &mut foes {
        let at = at.translation.truncate();
        let next = route.next(&land, at, hero, time.delta_secs());
        foe.detour = next.filter(|next| *next != hero);
    }
}

/// What a guard says to somebody whose name is on no list.
pub fn small_talk(pick: usize) -> &'static str {
    const LINES: [&str; 5] = [
        "Move along.",
        "All quiet. I like it quiet.",
        "Lock your door at night. I cannot be everywhere.",
        "You have an honest face. I have been wrong before.",
        "My feet hurt. Do not write that down.",
    ];
    LINES[pick % LINES.len()]
}
