//! Hits, projectiles and their effects, for the hero and foes alike.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::places::PlaceId;
use emberfall_core::quest::{Deed, Outcome};
use emberfall_core::weapon::{Element, WeaponKind};

use emberfall_core::world::{AreaMap, tile_at};

use crate::art::{Art, element_colour};
use crate::foes::Foe;
use crate::hud::Toasts;
use crate::light::Light;
use crate::menu::{Menu, Page};
use crate::player::Player;
use crate::watch::Trouble;
use crate::{Dice, Land, Play, Scene, Session};

const EFFECT_DEPTH: f32 = 32.0;
const BURN_SECONDS: f32 = 3.0;
/// Share of a spell's damage dealt by explosions and lightning leaps.
const SPLASH: f32 = 0.6;
/// Seconds until the light of a spell shines fully.
const KINDLE_SECONDS: f32 = 0.15;
const SPELL_GLOW: f32 = 60.0;
const BLAST_RADIUS: f32 = 34.0;
const LEAP_RANGE: f32 = 75.0;

/// Damage that lands on a foe.
#[derive(Message, Clone, Copy)]
pub struct Strike {
    pub target: Entity,
    pub damage: f32,
    /// Velocity the foe is thrown with.
    pub push: Vec2,
    pub burns: bool,
    /// Whether the hero's own weapon has hit, and not fire or a companion.
    pub by_hero: bool,
}

/// Damage that lands on the hero.
#[derive(Message, Clone, Copy)]
pub struct Wound {
    pub damage: f32,
    pub push: Vec2,
    /// The city whose watch picks up the hero if this is too much for them.
    pub court: Option<PlaceId>,
}

/// A foe that the hero's rope has caught.
#[derive(Message, Clone, Copy)]
pub struct Roped(pub Entity);

#[derive(Clone, Copy, PartialEq)]
pub enum ShotKind {
    Arrow,
    /// Catches beasts instead of hurting them.
    Rope,
    Spell(Element),
}

/// An arrow or spell in flight.
#[derive(Component)]
pub struct Shot {
    kind: ShotKind,
    velocity: Vec2,
    /// Distance left to fly.
    range: f32,
    damage: f32,
    hostile: bool,
    /// Whether it has left the trees that it was shot from.
    is_clear: bool,
    /// Foes a piercing shot has already passed through.
    struck: Vec<Entity>,
}

/// How high above the ground shots fly.
const FLIGHT_HEIGHT: f32 = 9.0;

/// Whether terrain stops a shot. What counts is the ground below it: someone standing right below
/// a cliff on the screen has their chest drawn over the rock, but is not inside it.
pub fn hits_terrain(land: &AreaMap, at: Vec2) -> bool {
    land.blocks_shots(at.x, at.y - FLIGHT_HEIGHT)
}

/// The tile that something in the air is above.
pub fn tile_below(at: Vec2) -> (i32, i32) {
    tile_at(at.x, at.y - FLIGHT_HEIGHT)
}

impl ShotKind {
    /// What a weapon shoots, if it shoots at all.
    pub fn of(weapon: WeaponKind) -> Option<Self> {
        match weapon {
            WeaponKind::Bow => Some(Self::Arrow),
            WeaponKind::Magic(element) => Some(Self::Spell(element)),
            WeaponKind::OneHanded | WeaponKind::TwoHanded | WeaponKind::TwinBlades => None,
        }
    }

    /// Flight speed of the hero's own shots in world units per second.
    pub fn speed(self) -> f32 {
        match self {
            Self::Arrow => 300.0,
            Self::Rope => 220.0,
            Self::Spell(Element::Fire) => 210.0,
            Self::Spell(Element::Lightning) => 380.0,
            Self::Spell(Element::Wind) => 230.0,
        }
    }

    fn light(self) -> Option<Light> {
        match self {
            Self::Arrow | Self::Rope => None,
            Self::Spell(element) => {
                Some(Light::steady(SPELL_GLOW, element_colour(element)).with_strength(0.0))
            }
        }
    }
}

impl Shot {
    pub fn kind(&self) -> ShotKind {
        self.kind
    }

    pub fn spawn(
        commands: &mut Commands,
        art: &Art,
        kind: ShotKind,
        from: Vec2,
        direction: Vec2,
        range: f32,
        damage: f32,
        hostile: bool,
    ) {
        let image = match kind {
            ShotKind::Arrow => &art.arrow,
            ShotKind::Rope => &art.rope,
            ShotKind::Spell(Element::Fire) => &art.fire,
            ShotKind::Spell(Element::Lightning) => &art.lightning,
            ShotKind::Spell(Element::Wind) => &art.wind,
        };
        // Hostile shots are slower so that they can be dodged.
        let speed = kind.speed() * if hostile { 0.6 } else { 1.0 };
        let mut shot = commands.spawn((
            DespawnOnExit(Scene::World),
            Sprite::from_image(image.clone()),
            Transform::from_translation(from.extend(EFFECT_DEPTH))
                .with_rotation(Quat::from_rotation_z(direction.to_angle())),
            Self {
                kind,
                velocity: direction * speed,
                range,
                damage,
                hostile,
                is_clear: false,
                struck: Vec::new(),
            },
        ));
        if let Some(light) = kind.light() {
            shot.insert(light);
        }
    }
}

/// A short-lived picture that fades out.
#[derive(Component)]
pub struct Fading {
    left: f32,
    total: f32,
    drift: Vec2,
}

impl Fading {
    fn over(seconds: f32) -> Self {
        Self {
            left: seconds,
            total: seconds,
            drift: Vec2::ZERO,
        }
    }
}

/// The trace of a blade through the air.
#[derive(Component)]
pub struct Slash;

pub fn plugin(app: &mut App) {
    app.add_message::<Strike>()
        .add_message::<Wound>()
        .add_message::<Roped>()
        .add_systems(
            Update,
            (fly, burn, land_strikes, land_wounds)
                .chain()
                .in_set(Play::Resolve),
        )
        .add_systems(Update, fade.in_set(Play::Present));
}

pub fn spawn_slash(commands: &mut Commands, art: &Art, from: Vec2, direction: Vec2, reach: f32) {
    commands.spawn((
        DespawnOnExit(Scene::World),
        Slash,
        Sprite {
            image: art.slash.clone(),
            custom_size: Some(Vec2::new(reach, reach * 1.5)),
            ..default()
        },
        Anchor::CENTER_LEFT,
        Transform::from_translation(from.extend(EFFECT_DEPTH))
            .with_rotation(Quat::from_rotation_z(direction.to_angle())),
        Fading::over(0.16),
    ));
}

fn spawn_burst(
    commands: &mut Commands,
    art: &Art,
    at: Vec2,
    size: f32,
    element: Element,
    strength: f32,
) {
    let [r, g, b] = element_colour(element);
    commands.spawn((
        DespawnOnExit(Scene::World),
        Sprite {
            image: art.burst.clone(),
            color: Color::srgb_u8(r, g, b),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        },
        Transform::from_translation(at.extend(EFFECT_DEPTH)),
        Fading::over(0.3),
        Light::steady(SPELL_GLOW, [r, g, b]).with_strength(strength),
    ));
}

fn spawn_beam(commands: &mut Commands, from: Vec2, to: Vec2) {
    let [r, g, b] = element_colour(Element::Lightning);
    let along = to - from;
    commands.spawn((
        DespawnOnExit(Scene::World),
        Sprite {
            color: Color::srgb_u8(r, g, b),
            custom_size: Some(Vec2::new(along.length(), 2.0)),
            ..default()
        },
        Transform::from_translation(from.midpoint(to).extend(EFFECT_DEPTH))
            .with_rotation(Quat::from_rotation_z(along.to_angle())),
        Fading::over(0.22),
    ));
}

fn spawn_number(commands: &mut Commands, at: Vec2, amount: f32, colour: Color) {
    commands.spawn((
        DespawnOnExit(Scene::World),
        Text2d::new(format!("{}", amount.round().max(1.0))),
        // Rasterized large and scaled down, so the camera's zoom does not blur it.
        TextFont {
            font_size: FontSize::Px(28.0),
            ..default()
        },
        TextColor(colour),
        Transform::from_translation(at.extend(EFFECT_DEPTH + 1.0)).with_scale(Vec3::splat(0.33)),
        Fading {
            drift: Vec2::new(0.0, 28.0),
            ..Fading::over(0.7)
        },
    ));
}

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    land: Res<Land>,
    art: Res<Art>,
    mut shots: Query<
        (Entity, &mut Shot, &mut Transform, Option<&mut Light>),
        (Without<Foe>, Without<Player>),
    >,
    foes: Query<(Entity, &Foe, &Transform)>,
    player: Single<&Transform, With<Player>>,
    session: Res<Session>,
    mut strikes: MessageWriter<Strike>,
    mut wounds: MessageWriter<Wound>,
    mut roped: MessageWriter<Roped>,
) {
    let heart = player.translation.truncate() + Vec2::Y * 9.0;
    for (entity, mut shot, mut transform, mut light) in &mut shots {
        if let Some(light) = &mut light {
            light.strength = (light.strength + time.delta_secs() / KINDLE_SECONDS).min(1.0);
        }
        let step = shot.velocity * time.delta_secs();
        transform.translation += step.extend(0.0);
        shot.range -= step.length();
        let at = transform.translation.truncate();
        let direction = shot.velocity.normalize_or_zero();
        // Whoever stands among trees can shoot out of them, and can be hit there.
        let tile = tile_below(at);
        let is_wooded = land.is_wooded(tile.0, tile.1);
        shot.is_clear |= !is_wooded;
        let is_there = |body: Vec2| tile_below(body) == tile;
        let passes_tree = is_wooded
            && (!shot.is_clear
                || if shot.hostile {
                    is_there(heart)
                } else {
                    foes.iter().any(|(_, foe, at)| is_there(foe.centre(at)))
                });
        let mut spent = shot.range <= 0.0 || hits_terrain(&land, at) && !passes_tree;

        if shot.hostile {
            if at.distance(heart) < 9.0 {
                wounds.write(Wound {
                    damage: shot.damage,
                    push: direction * 60.0,
                    court: None,
                });
                spent = true;
            }
        } else {
            let reach = match shot.kind {
                ShotKind::Spell(Element::Wind) => 11.0,
                ShotKind::Rope => 7.0,
                _ => 4.0,
            };
            let hit = foes.iter().find(|(foe_entity, foe, foe_transform)| {
                !shot.struck.contains(foe_entity)
                    && foe.centre(foe_transform).distance(at) < foe.stats().radius + reach
            });
            if let Some((target, ..)) = hit
                && shot.kind == ShotKind::Rope
            {
                roped.write(Roped(target));
                spent = true;
            } else if let Some((target, foe, foe_transform)) = hit {
                let push = match shot.kind {
                    ShotKind::Spell(Element::Wind) => 300.0,
                    _ => 70.0,
                };
                strikes.write(Strike {
                    target,
                    damage: shot.damage,
                    push: direction * push,
                    burns: shot.kind == ShotKind::Spell(Element::Fire),
                    by_hero: true,
                });
                shot.struck.push(target);
                match shot.kind {
                    ShotKind::Spell(Element::Wind) => {}
                    ShotKind::Arrow => spent = shot.struck.len() > session.hero.piercing(),
                    ShotKind::Spell(Element::Lightning) => {
                        spent = true;
                        let mut from = foe.centre(foe_transform);
                        for _ in 0..2 {
                            let next = foes
                                .iter()
                                .filter(|(other, ..)| !shot.struck.contains(other))
                                .map(|(other, foe, place)| (other, foe.centre(place)))
                                .filter(|(_, place)| place.distance(from) < LEAP_RANGE)
                                .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)));
                            let Some((next, place)) = next else { break };
                            spawn_beam(&mut commands, from, place);
                            strikes.write(Strike {
                                target: next,
                                damage: shot.damage * SPLASH,
                                push: Vec2::ZERO,
                                burns: false,
                                by_hero: true,
                            });
                            shot.struck.push(next);
                            from = place;
                        }
                    }
                    _ => spent = true,
                }
            }
        }

        if !spent {
            continue;
        }
        commands.entity(entity).despawn();
        if let ShotKind::Spell(element) = shot.kind {
            let size = if element == Element::Fire && !shot.hostile {
                for (target, foe, place) in &foes {
                    let away = foe.centre(place) - at;
                    if away.length() < BLAST_RADIUS && !shot.struck.contains(&target) {
                        strikes.write(Strike {
                            target,
                            damage: shot.damage * SPLASH,
                            push: away.normalize_or_zero() * 90.0,
                            burns: true,
                            by_hero: true,
                        });
                    }
                }
                BLAST_RADIUS * 2.0
            } else {
                22.0
            };
            // The burst takes over the light of the spell and lets it die down.
            let strength = light.map_or(0.0, |light| light.strength);
            spawn_burst(&mut commands, &art, at, size, element, strength);
        }
    }
}

/// Burning foes lose health once per second.
fn burn(
    time: Res<Time>,
    mut foes: Query<(Entity, &mut Foe)>,
    session: Res<Session>,
    mut strikes: MessageWriter<Strike>,
) {
    for (target, mut foe) in &mut foes {
        if foe.burning <= 0.0 {
            continue;
        }
        let before = foe.burning.ceil();
        foe.burning -= time.delta_secs();
        if foe.burning.max(0.0).ceil() < before {
            strikes.write(Strike {
                target,
                damage: 3.0 + session.hero.max_mana() * 0.02,
                push: Vec2::ZERO,
                burns: false,
                by_hero: false,
            });
        }
    }
}

pub fn land_strikes(
    mut commands: Commands,
    mut strikes: MessageReader<Strike>,
    mut foes: Query<(&mut Foe, &Transform)>,
    mut session: ResMut<Session>,
    mut toasts: ResMut<Toasts>,
    mut trouble: ResMut<Trouble>,
    mut dice: ResMut<Dice>,
) {
    for strike in strikes.read() {
        let Ok((mut foe, transform)) = foes.get_mut(strike.target) else {
            continue;
        };
        // The despawn of a foe slain earlier in this loop has not happened yet.
        if foe.health <= 0.0 || foe.running.is_some() {
            continue;
        }
        let stats = foe.stats();
        if strike.by_hero {
            session.hero.landed_hit();
        }
        let is_critical = strike.by_hero && dice.chance(session.hero.critical_chance());
        let mut damage = strike.damage * if is_critical { 2.0 } else { 1.0 };
        if strike.by_hero && !foe.alert {
            damage *= session.hero.surprise();
        }
        if strike.by_hero {
            damage *= session.hero.prowess(foe.kind);
        }
        foe.health -= damage;
        foe.flinch = 0.15;
        foe.alert = true;
        // Heavier foes are harder to move.
        foe.push += strike.push * (7.0 / stats.radius);
        if strike.burns {
            foe.burning = BURN_SECONDS;
        }
        let top = transform.translation.truncate() + Vec2::Y * (stats.radius * 2.0 + 10.0);
        let sway = dice.range(-5.0, 5.0);
        spawn_number(
            &mut commands,
            top + Vec2::X * sway,
            damage,
            if is_critical {
                Color::srgb(1.0, 0.72, 0.2)
            } else {
                Color::srgb(1.0, 0.95, 0.8)
            },
        );
        if foe.kind.is_townsfolk() {
            if foe.health <= 0.0 {
                commands.entity(strike.target).despawn();
                let at = transform.translation.truncate();
                match foe.person {
                    Some(person) => session.knock_out(person, at.into()),
                    None => trouble.beaten.push(at),
                }
                toasts.push(format!("{} goes down", stats.name));
                let levels = session.hero.gain_xp(stats.xp);
                toasts.levels(levels, session.hero.level);
            }
            continue;
        }
        let is_over = match foe.outcome {
            Outcome::Death => foe.health <= 0.0,
            outcome => foe.health <= stats.health * outcome.threshold(),
        };
        if !is_over {
            continue;
        }
        if foe.outcome != Outcome::Death {
            // Nobody dies of the blow that made them think again.
            foe.health = foe.health.max(1.0);
            foe.burning = 0.0;
            foe.windup = None;
            if foe.outcome == Outcome::Flight {
                foe.running = Some(2.5);
                toasts.push(format!("{} runs!", stats.name));
            } else {
                foe.health = 0.0;
                commands.entity(strike.target).despawn();
                toasts.push(format!("{} gives up", stats.name));
            }
            let levels = session.hero.gain_xp(stats.xp);
            toasts.levels(levels, session.hero.level);
            continue;
        }

        commands.entity(strike.target).despawn();
        if strike.by_hero {
            let back = session.hero.bloodthirst();
            session.hero.heal(back);
        }
        let at = transform.translation.truncate().into();
        session.lay_down(foe.kind, foe.person, at, foe.peril, &mut dice.0);
        if foe.kind.is_unique() || foe.person.is_some() {
            toasts.push(format!("{} has fallen", stats.name));
        }
        let levels = session.hero.gain_xp(stats.xp);
        toasts.levels(levels, session.hero.level);
        let progress = session.record(Deed::Killed(foe.kind));
        toasts.progress(&progress, session.hero.level);
    }
}

fn land_wounds(
    mut commands: Commands,
    mut wounds: MessageReader<Wound>,
    mut player: Single<(&mut Player, &Transform)>,
    mut session: ResMut<Session>,
    mut menu: ResMut<Menu>,
    mut toasts: ResMut<Toasts>,
    mut dice: ResMut<Dice>,
) {
    let (player, transform) = &mut *player;
    for wound in wounds.read() {
        if player.is_dashing() || session.hero.is_dead() {
            continue;
        }
        if dice.chance(session.hero.parry_chance()) {
            toasts.push("Parried!");
            continue;
        }
        let had_stood_firm = session.hero.has_stood_firm;
        let damage = session.hero.suffer(wound.damage);
        if session.hero.has_stood_firm != had_stood_firm {
            toasts.push("You refuse to fall");
        }
        player.hurt(wound.push);
        spawn_number(
            &mut commands,
            transform.translation.truncate() + Vec2::Y * 28.0,
            damage,
            Color::srgb(1.0, 0.35, 0.3),
        );
        if session.hero.is_dead() {
            let court = wound.court.filter(|city| session.bounty_in(*city) > 0);
            menu.open(court.map_or(Page::Dead, Page::Beaten));
        }
    }
}

fn fade(
    mut commands: Commands,
    time: Res<Time>,
    mut fading: Query<(
        Entity,
        &mut Fading,
        &mut Transform,
        Option<&mut Sprite>,
        Option<&mut TextColor>,
        Option<&mut Light>,
    )>,
) {
    for (entity, mut fading, mut transform, sprite, text, light) in &mut fading {
        let before = fading.left;
        fading.left -= time.delta_secs();
        if fading.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += (fading.drift * time.delta_secs()).extend(0.0);
        let alpha = (fading.left / fading.total).clamp(0.0, 1.0);
        if let Some(mut sprite) = sprite {
            sprite.color.set_alpha(alpha);
        }
        if let Some(mut text) = text {
            text.0.set_alpha(alpha);
        }
        if let Some(mut light) = light {
            light.strength *= fading.left / before;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::HALF_WIDTH;
    use emberfall_core::world::{AreaId, Ground, TILE, tile_centre};

    #[test]
    fn standing_against_a_cliff_does_not_block_shots() {
        let land = AreaMap::generate(1, AreaId::Outdoors);
        let foot_of_a_cliff = (700..1200)
            .flat_map(|y| (700..1200).map(move |x| (x, y)))
            .find(|(x, y)| {
                land.ground(*x, *y) != Ground::Rock
                    && !land.is_solid(*x, *y)
                    && land.ground(*x, *y + 1) == Ground::Rock
            })
            .unwrap();
        let (x, y) = tile_centre(foot_of_a_cliff);
        // As close to the rock as a hero can stand.
        let feet = Vec2::new(x, y + TILE / 2.0 - HALF_WIDTH - 0.1);
        assert!(land.fits(feet.x, feet.y, HALF_WIDTH));
        assert!(!hits_terrain(&land, feet + Vec2::Y * FLIGHT_HEIGHT));
        assert!(hits_terrain(&land, feet + Vec2::Y * (FLIGHT_HEIGHT + 8.0)));
    }
}
