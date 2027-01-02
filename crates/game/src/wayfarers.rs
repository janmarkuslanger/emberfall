//! People without a name who are on their way: along the roads, and through the woods.

use bevy::prelude::*;
use emberfall_core::daytime::Daytime;
use emberfall_core::places::PlaceId;
use emberfall_core::wayfarer::Wayfarer;
use emberfall_core::weapon::WeaponId;
use emberfall_core::world::{AreaId, Ground, TILE, Waypoint, distance, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::Art;
use crate::folk::{Interactable, Stroller};
use crate::held::arm;
use crate::player::{HALF_WIDTH, OUT_OF_SIGHT};
use crate::{Dice, Land, Play, Scene, Session};

/// How many of them are about at most, how many of those hunt, and the seconds until somebody else may
/// come along.
const COMPANY: usize = 4;
const HUNTERS: usize = 2;
const PAUSE: f32 = 4.0;
/// Where they come from, and from where on nobody remembers them.
const ARRIVAL: f32 = OUT_OF_SIGHT * 1.4;
const FORGOTTEN: f32 = OUT_OF_SIGHT * 1.9;
/// How many come towards the hero instead of walking ahead.
const FACING: f32 = 0.75;
/// They stand still for somebody who is as close as that, for so many seconds.
const TALKING: f32 = 34.0;
const LEISURE: f32 = 10.0;
/// Tiles that they look ahead on a road.
const AHEAD: f32 = 2.5;
/// Seconds after which somebody who is stuck pushes through whatever it is, or turns aside where one
/// cannot walk, and how far.
const PATIENCE: f32 = 0.3;
const DETOUR: f32 = 1.1;

#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    /// Along a road, to its end or back to its beginning.
    Road(Waypoint, bool),
    /// Straight on, whatever grows there.
    Country(Vec2),
    /// Where they wanted to be.
    Arrived,
}

impl Way {
    /// The place at the end of it, if there is one.
    fn goal(self) -> Option<PlaceId> {
        match self {
            Self::Road(at, true) => Some(at.to),
            Self::Road(at, false) => Some(at.from),
            _ => None,
        }
    }
}

/// Somebody who is on their way.
#[derive(Component)]
pub struct Walker {
    pub who: Wayfarer,
    way: Way,
    /// Seconds without getting any further.
    stuck: f32,
    /// Seconds spent on the hero.
    stood: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (send, walk).chain().in_set(Play::Act));
}

/// Puts somebody into the world who goes their way.
pub fn set_out(
    commands: &mut Commands,
    art: &Art,
    who: Wayfarer,
    pick: usize,
    at: Vec2,
    way: Way,
) -> Entity {
    let mut figure = commands.spawn((
        DespawnOnExit(Scene::World),
        Walker {
            who,
            way,
            stuck: 0.0,
            stood: 0.0,
        },
        Interactable::Wayfarer(who, pick, way.goal()),
        Actor::bundle(art.wayfarers[&who][pick % 2].clone()),
        standing_at(at.x, at.y),
    ));
    figure.with_child(shadow(art, 14.0));
    if who == Wayfarer::Hunter {
        arm(&mut figure, WeaponId::HuntingBow);
    }
    figure.id()
}

/// A number to tell people without a name apart by.
pub fn pick(dice: &mut Dice) -> usize {
    (dice.unit() * 1000.0) as usize
}

/// Lets somebody come along now and then, from where the hero cannot see it, and forgets those who
/// have gone.
fn send(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    land: Res<Land>,
    session: Res<Session>,
    mut dice: ResMut<Dice>,
    mut wait: Local<f32>,
    walkers: Query<(Entity, &Walker, &Transform)>,
) {
    let hero = Vec2::from(session.position);
    let (mut count, mut hunters) = (0, 0);
    for (entity, walker, transform) in &walkers {
        if transform.translation.truncate().distance(hero) > FORGOTTEN {
            commands.entity(entity).despawn();
        } else {
            count += 1;
            hunters += (walker.who == Wayfarer::Hunter) as usize;
        }
    }
    *wait -= time.delta_secs();
    if session.area != AreaId::Outdoors || *wait > 0.0 || count >= COMPANY {
        return;
    }
    *wait = PAUSE;
    let daytime = session.daytime();
    let mut coming = None;
    if hunters < HUNTERS && dice.chance(0.5) {
        coming = in_the_wilds(&land, &mut dice, hero, daytime);
    }
    if let Some((who, at, way)) = coming.or_else(|| on_the_road(&land, &mut dice, hero, daytime)) {
        let pick = pick(&mut dice);
        set_out(&mut commands, &art, who, pick, at, way);
    }
}

fn on_the_road(
    land: &Land,
    dice: &mut Dice,
    hero: Vec2,
    daytime: Daytime,
) -> Option<(Wayfarer, Vec2, Way)> {
    let seed = land.seed();
    let here = tile_at(hero.x, hero.y);
    let points = Waypoint::around(seed, here, OUT_OF_SIGHT / TILE, ARRIVAL / TILE);
    let point = *points.get((dice.unit() * points.len() as f32) as usize)?;
    let tile = point.tile(seed);
    let who = Wayfarer::on_the_road(land.region(tile)?, daytime, dice.unit())?;
    if land.is_solid(tile.0, tile.1) {
        return None;
    }
    let away = |tiles: f32| distance(point.onward(tiles).tile(seed), here);
    let forth = (away(8.0) < away(-8.0)) == dice.chance(FACING);
    Some((who, tile_centre(tile).into(), Way::Road(point, forth)))
}

fn in_the_wilds(
    land: &Land,
    dice: &mut Dice,
    hero: Vec2,
    daytime: Daytime,
) -> Option<(Wayfarer, Vec2, Way)> {
    let side = Vec2::from_angle(dice.range(0.0, std::f32::consts::TAU));
    let at = hero + side * dice.range(OUT_OF_SIGHT, ARRIVAL);
    let tile = tile_at(at.x, at.y);
    let who = Wayfarer::in_the_wilds(land, tile, daytime)?;
    if land.is_solid(tile.0, tile.1) {
        return None;
    }
    // Past the hero, but not through them.
    let goal = hero + side.perp() * dice.range(-5.0, 5.0) * TILE - side * FORGOTTEN * 2.0;
    Some((who, at, Way::Country(goal)))
}

fn walk(
    mut commands: Commands,
    time: Res<Time>,
    land: Res<Land>,
    session: Res<Session>,
    mut walkers: Query<(Entity, &mut Walker, &mut Actor, &mut Transform), Without<Stroller>>,
) {
    let dt = time.delta_secs();
    let hero = Vec2::from(session.position);
    for (entity, mut walker, mut actor, mut transform) in &mut walkers {
        let at = transform.translation.truncate();
        if at.distance(hero) < TALKING && walker.stood < LEISURE {
            walker.stood += dt;
            actor.velocity = Vec2::ZERO;
            actor.gaze = Some(hero - at);
            continue;
        }
        actor.gaze = None;
        let goal = match walker.way {
            Way::Road(point, forth) => {
                let on = |tiles: f32| point.onward(if forth { tiles } else { -tiles });
                let place = if forth { point.to } else { point.from };
                let info = place.info();
                if distance(info.tile, tile_at(at.x, at.y)) < info.radius as f32 + 2.0 {
                    walker.way = Way::Arrived;
                    continue;
                }
                let next = Vec2::from(tile_centre(on(AHEAD).tile(land.seed())));
                if next.distance(at) < (AHEAD - 0.5) * TILE {
                    walker.way = Way::Road(on(0.5), forth);
                }
                next
            }
            Way::Country(goal) if goal.distance(at) > TILE => goal,
            _ => {
                walker.way = Way::Arrived;
                commands.entity(entity).insert(Stroller::around(at));
                continue;
            }
        };
        let velocity = (goal - at).normalize_or_zero() * walker.who.pace();
        let by = velocity * dt;
        let (x, y) = land.slide((at.x, at.y), (by.x, by.y), HALF_WIDTH);
        let went = Vec2::new(x, y).distance(at);
        walker.stuck = if went < 0.4 * by.length() {
            walker.stuck + dt
        } else {
            (walker.stuck - dt).max(0.0)
        };
        let ahead = at + velocity.normalize_or_zero() * TILE;
        let ahead = tile_at(ahead.x, ahead.y);
        let to = match walker.way {
            _ if walker.stuck < PATIENCE => Vec2::new(x, y),
            Way::Country(_)
                if matches!(land.ground(ahead.0, ahead.1), Ground::Water | Ground::Rock) =>
            {
                walker.stuck = 0.0;
                walker.way = Way::Country(at + (goal - at).rotate(Vec2::from_angle(DETOUR)));
                at
            }
            // Nobody gives up a road because something has fallen on it, and no hunter minds a thicket.
            _ => at + by,
        };
        transform.translation.x = to.x;
        transform.translation.y = to.y;
        actor.velocity = velocity;
    }
}
