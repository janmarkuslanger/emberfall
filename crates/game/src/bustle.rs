//! What goes on in the streets of the cities while the hero does something else: people run
//! errands or stop for a chat, children play, and there are animals that belong to nobody.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::daytime::is_between;
use emberfall_core::noise::Rng;
use emberfall_core::world::{AreaId, AreaMap, CHUNK, Prop, PropKind, tile_at, tile_centre};

use crate::actor::{Actor, depth, shadow, standing_at};
use crate::art::Art;
use crate::folk::{Interactable, Stroller, stroll};
use crate::player::{OUT_OF_SIGHT, Player};
use crate::routines::{Commute, gather};
use crate::watch::is_clear;
use crate::{Dice, Land, Play, Scene, Session};

/// Every stranger with a number that can be divided by this stays around one spot.
const IDLERS: usize = 4;
/// Seconds that an errand takes once somebody is there.
const ERRAND: (f32, f32) = (3.0, 14.0);
/// Errands do not lead further than that, in tiles.
const FARTHEST: f32 = 34.0;
/// How close the hero gets before people who talk with each other look up.
const INTRUSION: f32 = 26.0;

const CHILDREN: usize = 6;
const CATS: usize = 7;
const DOGS: usize = 5;
const HENS: usize = 10;
const FLOCKS: usize = 5;
const FLOCK: usize = 6;
/// When children, hens and pigeons are about, in hours.
const PLAYTIME: (u32, u32) = (8, 19);
const RUN: f32 = 62.0;
const PLAYGROUND: f32 = 60.0;

/// How close the hero gets before pigeons fly off, and how far they have to be for them to return.
const SHY: f32 = 40.0;
const SAFE: f32 = 110.0;
/// Seconds in the air, and until they think of coming back.
const FLIGHT: f32 = 2.2;
const ABSENCE: f32 = 9.0;
/// In front of everything that stands on the ground.
const IN_THE_AIR: f32 = 29.0;

/// An animal of the streets that likes people.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pet {
    Cat,
    Dog,
}

impl Pet {
    pub fn name(self) -> &'static str {
        match self {
            Self::Cat => "cat",
            Self::Dog => "dog",
        }
    }

    pub fn thanks(self) -> &'static str {
        match self {
            Self::Cat => "The cat allows it for exactly as long as it wants to",
            Self::Dog => {
                "The dog has decided that you are its best friend. You are the ninth today"
            }
        }
    }
}

/// Somebody who has things to do all over the city.
#[derive(Component)]
struct Errands {
    /// Seconds until they go on.
    left: f32,
    /// Where they look when they have got where they wanted to go.
    sight: Option<Vec2>,
}

/// Somebody who talks with whoever stands in that direction.
#[derive(Component)]
struct Chatting(Vec2);

/// A child that runs around a spot.
#[derive(Component)]
struct Playing {
    around: Vec2,
    goal: Vec2,
    left: f32,
}

/// Something that is only about by day.
#[derive(Component)]
struct Daylight;

#[derive(Component)]
struct Pigeon {
    /// Where it sits when nobody bothers it.
    perch: Vec2,
    mood: Mood,
    pecks: bool,
    /// Seconds until it does something else.
    left: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    Calm,
    /// Up and away.
    Fleeing(Vec2),
    Gone,
    /// On its way back from up there.
    Landing(Vec2),
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::World), populate)
        .add_systems(
            Update,
            (run_errands, chat, play)
                .after(gather)
                .after(stroll)
                .in_set(Play::Act),
        )
        .add_systems(Update, (flutter, keep_hours).in_set(Play::Present));
}

/// Gives a stranger something to do. Indoors, everybody just stands around.
pub fn occupy(
    commands: &mut Commands,
    art: &Art,
    land: &AreaMap,
    figure: Entity,
    number: usize,
    home: (i32, i32),
) {
    let mut figure = commands.entity(figure);
    if let Some(partner) = land.partner_of(number) {
        let east = land.residents()[partner].0 > home.0;
        figure.insert(Chatting(if east { Vec2::X } else { Vec2::NEG_X }));
        return;
    }
    figure.insert(Stroller::around(tile_centre(home).into()));
    let is_busy = matches!(land.id(), AreaId::City(_)) && !number.is_multiple_of(IDLERS);
    if !is_busy {
        return;
    }
    figure.insert(Errands {
        // Not everybody sets out at once.
        left: (number * 7 % 15) as f32,
        sight: None,
    });
    if number.is_multiple_of(3) {
        let load = &art.loads[number / 3 % art.loads.len()];
        figure.with_child((
            Sprite::from_image(load.clone()),
            Transform::from_xyz(5.0, 17.0, 0.0002),
        ));
    }
}

/// Sends people from door to door and from stall to stall.
fn run_errands(
    mut commands: Commands,
    time: Res<Time>,
    land: Res<Land>,
    mut dice: ResMut<Dice>,
    player: Single<&Transform, With<Player>>,
    mut walkers: Query<
        (Entity, &mut Errands, &mut Stroller, &mut Actor, &Transform),
        (Without<Commute>, Without<Player>),
    >,
) {
    let hero = player.translation.truncate();
    for (entity, mut errands, mut stroller, mut actor, at) in &mut walkers {
        let at = at.translation.truncate();
        if let Some(sight) = errands.sight.take() {
            stroller.settle(at);
            actor.gaze = Some(sight);
        }
        errands.left -= time.delta_secs();
        // Nobody has to move whom the hero cannot see.
        if errands.left > 0.0 || at.distance(hero) > 1.6 * OUT_OF_SIGHT {
            continue;
        }
        errands.left = dice.range(ERRAND.0, ERRAND.1);
        let Some((goal, sight)) = errand(&land, tile_at(at.x, at.y), &mut dice) else {
            continue;
        };
        if let Some(way) = land.path(tile_at(at.x, at.y), goal) {
            errands.sight = Some(sight);
            commands.entity(entity).insert(Commute::along(way));
        }
    }
}

/// A door or a stall that is not too far away, and where to look once one is there.
fn errand(land: &AreaMap, from: (i32, i32), dice: &mut Dice) -> Option<((i32, i32), Vec2)> {
    let stalls = land.stalls().iter().flat_map(|stall| {
        let (x, y) = stall.tile;
        [((x, y - 1), Vec2::Y), ((x + 1, y - 1), Vec2::Y)]
    });
    // At a door, they turn around and look at the street.
    let doors = land.portals().iter().map(|door| (door.tile, Vec2::NEG_Y));
    let goals: Vec<_> = stalls
        .chain(doors)
        .filter(|(tile, _)| {
            let away = emberfall_core::world::distance(*tile, from);
            (4.0..FARTHEST).contains(&away)
        })
        .collect();
    let number = dice.range(0.0, goals.len() as f32) as usize;
    goals.get(number).copied()
}

fn chat(
    player: Single<&Transform, With<Player>>,
    mut talkers: Query<(&Chatting, &mut Actor, &Transform), (Without<Commute>, Without<Player>)>,
) {
    let hero = player.translation.truncate();
    for (chatting, mut actor, at) in &mut talkers {
        let to_hero = hero - at.translation.truncate();
        actor.gaze = Some(if to_hero.length() < INTRUSION {
            to_hero
        } else {
            chatting.0
        });
    }
}

fn play(
    time: Res<Time>,
    land: Res<Land>,
    mut dice: ResMut<Dice>,
    mut children: Query<(&mut Playing, &mut Actor, &mut Transform)>,
) {
    for (mut playing, mut actor, mut transform) in &mut children {
        let at = transform.translation.truncate();
        playing.left -= time.delta_secs();
        let to = playing.goal - at;
        let step = RUN * time.delta_secs();
        if to.length() > step && playing.left > 0.0 {
            let moved = at + to.clamp_length_max(step);
            actor.velocity = to.normalize_or_zero() * RUN;
            transform.translation.x = moved.x;
            transform.translation.y = moved.y;
            continue;
        }
        actor.velocity = Vec2::ZERO;
        // Out of breath every now and then.
        if playing.left > 0.0 && playing.left < 2.0 {
            continue;
        }
        let angle = dice.range(0.0, std::f32::consts::TAU);
        let goal = playing.around + Vec2::from_angle(angle) * dice.range(0.2, 1.0) * PLAYGROUND;
        if is_clear(&land, at, goal) {
            playing.goal = goal;
            playing.left = dice.range(1.5, 3.5);
        }
    }
}

/// Everything that stands in an area.
fn props(land: &AreaMap) -> impl Iterator<Item = &Prop> {
    let (width, height) = land.size();
    let chunks = (0..=height / CHUNK).flat_map(move |y| (0..=width / CHUNK).map(move |x| (x, y)));
    chunks.flat_map(|chunk| land.props_in_chunk(chunk))
}

fn populate(mut commands: Commands, art: Res<Art>, land: Res<Land>, session: Res<Session>) {
    if !matches!(land.id(), AreaId::City(_)) {
        return;
    }
    // They are always found in the same parts of a city.
    let mut rng = Rng::new(session.seed ^ land.residents().len() as u64);
    let streets = land.residents();
    let mut spot = |spread: i32| {
        let (x, y) = streets[rng.range(0.0, streets.len() as f32 - 0.01) as usize];
        let mut aside = || rng.range(-(spread as f32), spread as f32) as i32;
        let (x, y) = tile_centre(land.free_near((x + aside(), y + aside())));
        Vec2::new(x, y)
    };
    let scoped = || DespawnOnExit(Scene::World);

    for i in 0..CATS + DOGS {
        let Vec2 { x, y } = spot(6);
        let (pet, poses, width) = if i < CATS {
            (Pet::Cat, &art.cats[i % art.cats.len()], 13.0)
        } else {
            (Pet::Dog, &art.dogs[i % art.dogs.len()], 17.0)
        };
        commands
            .spawn((
                scoped(),
                Interactable::Pet(pet),
                Stroller::around(Vec2::new(x, y)),
                Actor::bundle(poses.clone()),
                standing_at(x, y),
            ))
            .with_child(shadow(&art, width));
    }

    let mut yard = Vec2::ZERO;
    for i in 0..HENS {
        // There are always some of them in one place.
        if i % 5 == 0 {
            yard = spot(8);
        }
        let (x, y) = tile_at(yard.x + 9.0 * (i % 5) as f32, yard.y);
        let (x, y) = tile_centre(land.free_near((x, y)));
        commands
            .spawn((
                scoped(),
                Daylight,
                Stroller::around(Vec2::new(x, y)),
                Actor::bundle(art.hens[i % art.hens.len()].clone()),
                standing_at(x, y),
            ))
            .with_child(shadow(&art, 9.0));
    }

    let mut playground = Vec2::ZERO;
    for i in 0..CHILDREN {
        if i % 3 == 0 {
            playground = spot(2);
        }
        // None of these has a beard.
        let look = [1, 2, 7, 6, 3, 5][i % 6];
        commands
            .spawn((
                scoped(),
                Daylight,
                Playing {
                    around: playground,
                    goal: playground,
                    left: i as f32 * 0.4,
                },
                Actor::bundle(art.residents[look].clone()),
                standing_at(playground.x, playground.y).with_scale(Vec3::new(0.76, 0.76, 1.0)),
            ))
            .with_child(shadow(&art, 14.0));
    }

    // Pigeons like water and places where somebody eats.
    let fountains = props(&land).filter(|prop| prop.kind == PropKind::Fountain);
    let mut haunts: Vec<Vec2> = fountains
        .map(|prop| Vec2::from(tile_centre((prop.tile.0, prop.tile.1 - 3))))
        .collect();
    while haunts.len() < FLOCKS {
        haunts.push(spot(1));
    }
    for (i, haunt) in haunts.iter().enumerate().take(FLOCKS) {
        for j in 0..FLOCK {
            let angle = (i + j) as f32 * 2.4;
            let perch = *haunt + Vec2::from_angle(angle) * (7.0 + 4.0 * j as f32);
            if !land.fits(perch.x, perch.y, 2.0) {
                continue;
            }
            commands.spawn((
                scoped(),
                Daylight,
                Pigeon {
                    perch,
                    mood: Mood::Calm,
                    pecks: false,
                    left: j as f32 * 0.5,
                },
                Sprite {
                    flip_x: j % 2 == 0,
                    ..Sprite::from_image(art.pigeon[0].clone())
                },
                Anchor::BOTTOM_CENTER,
                standing_at(perch.x, perch.y),
            ));
        }
    }
}

/// Pigeons peck at the ground until somebody comes too close.
fn flutter(
    time: Res<Time>,
    art: Res<Art>,
    mut dice: ResMut<Dice>,
    player: Single<&Transform, (With<Player>, Without<Pigeon>)>,
    mut pigeons: Query<(&mut Pigeon, &mut Sprite, &mut Transform)>,
) {
    let hero = player.translation.truncate();
    let dt = time.delta_secs();
    for (mut pigeon, mut sprite, mut transform) in &mut pigeons {
        pigeon.left -= dt;
        let at = transform.translation.truncate();
        let beat = (time.elapsed_secs() * 11.0 + pigeon.perch.x) as usize % 2;
        let image = match pigeon.mood {
            Mood::Calm => {
                transform.translation.z = depth(at.y);
                if at.distance(hero) < SHY {
                    let away = (at - hero).normalize_or(Vec2::Y);
                    let away = (away + Vec2::new(dice.range(-0.4, 0.4), 0.9)).normalize_or_zero();
                    pigeon.mood = Mood::Fleeing(away * dice.range(90.0, 130.0));
                    pigeon.left = FLIGHT;
                    sprite.flip_x = away.x < 0.0;
                } else if pigeon.left <= 0.0 {
                    pigeon.left = dice.range(0.3, 1.6);
                    if dice.chance(0.15) {
                        sprite.flip_x = !sprite.flip_x;
                    }
                    pigeon.pecks = dice.chance(0.5);
                }
                &art.pigeon[pigeon.pecks as usize]
            }
            Mood::Fleeing(by) => {
                let moved = at + by * dt;
                transform.translation = moved.extend(IN_THE_AIR);
                sprite.color.set_alpha((pigeon.left * 1.5).clamp(0.0, 1.0));
                if pigeon.left <= 0.0 {
                    pigeon.mood = Mood::Gone;
                    pigeon.left = ABSENCE + dice.range(0.0, 6.0);
                }
                &art.pigeon[2 + beat]
            }
            Mood::Gone => {
                if pigeon.left <= 0.0 && pigeon.perch.distance(hero) > SAFE {
                    let from = pigeon.perch + Vec2::new(dice.range(-70.0, 70.0), 110.0);
                    pigeon.mood = Mood::Landing(from);
                    pigeon.left = FLIGHT;
                    sprite.flip_x = pigeon.perch.x < from.x;
                }
                &art.pigeon[2 + beat]
            }
            Mood::Landing(from) => {
                let share = (1.0 - pigeon.left / FLIGHT).clamp(0.0, 1.0);
                let moved = from.lerp(pigeon.perch, share);
                transform.translation = moved.extend(IN_THE_AIR);
                sprite.color.set_alpha((share * 3.0).min(1.0));
                if share >= 1.0 {
                    pigeon.mood = Mood::Calm;
                }
                &art.pigeon[2 + beat]
            }
        };
        if sprite.image != *image {
            sprite.image = image.clone();
        }
    }
}

/// Children are called in when it gets dark, and birds look for a roof.
fn keep_hours(session: Res<Session>, mut things: Query<&mut Visibility, With<Daylight>>) {
    let wanted = if is_between(session.hour(), PLAYTIME) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut things {
        visibility.set_if_neq(wanted);
    }
}
