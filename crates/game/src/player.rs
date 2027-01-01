//! The hero: movement, aiming and attacking.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::PrimaryWindow;
use emberfall_core::hero::Class;
use emberfall_core::weapon::{WeaponId, WeaponKind};
use emberfall_core::world::CHUNK;

use crate::actor::{Actor, shadow, standing_at};
use crate::art::{Art, Look, Poses};
use crate::combat::{Shot, ShotKind, Strike, hits_terrain, spawn_slash};
use crate::controls::{Control, Controls};
use crate::foes::Foe;
use crate::hud::Toasts;
use crate::light::Light;
use crate::{Land, Play, Scene, Session};

pub const HALF_WIDTH: f32 = 4.0;
/// Height of hands and heart above the feet.
const CHEST_HEIGHT: f32 = 9.0;
/// Foes this close are targeted even by a mage with a short weapon.
const MIN_TARGET_RANGE: f32 = 120.0;
const DASH_SPEED: f32 = 330.0;
const DASH_SECONDS: f32 = 0.16;
const DASH_COOLDOWN: f32 = 0.9;
const SECOND_STRIKE_DELAY: f32 = 0.14;
/// How long a weapon stays swung after a strike.
const SWING_SECONDS: f32 = 0.16;

/// Keys that equip the weapon at the same position in the pack.
const WEAPON_KEYS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

#[derive(Component)]
pub struct Player {
    /// Direction of attacks.
    aim: Vec2,
    /// The foe that magic homes in on.
    target: Option<Entity>,
    attack_cooldown: f32,
    /// Time until the other sword of a pair follows.
    second_strike: Option<f32>,
    swing: f32,
    dash: f32,
    dash_cooldown: f32,
    dash_direction: Vec2,
    push: Vec2,
    flinch: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            aim: Vec2::NEG_Y,
            target: None,
            attack_cooldown: 0.0,
            second_strike: None,
            swing: 0.0,
            dash: 0.0,
            dash_cooldown: 0.0,
            dash_direction: Vec2::ZERO,
            push: Vec2::ZERO,
            flinch: 0.0,
        }
    }
}

impl Player {
    /// Nothing can touch the hero during a dash.
    pub fn is_dashing(&self) -> bool {
        self.dash > 0.0
    }

    pub fn target(&self) -> Option<Entity> {
        self.target
    }

    pub fn hurt(&mut self, push: Vec2) {
        self.push = push;
        self.flinch = 0.2;
    }
}

/// The picture of an equipped weapon. The second hand is only visible with twin swords.
#[derive(Component)]
struct Hand {
    second: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::World), spawn)
        .add_systems(
            Update,
            (use_pack, aim, walk, attack).chain().in_set(Play::Act),
        )
        .add_systems(Update, (hold_weapon, show_target).in_set(Play::Present));
}

fn spawn(
    mut commands: Commands,
    session: Res<Session>,
    art: Res<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    let hero = &session.hero;
    let poses = Poses::of(&Look::hero(hero.gender, hero.race, hero.class), &mut images);
    commands.spawn((
        DespawnOnExit(Scene::World),
        TargetRing,
        Sprite::from_image(art.target_ring.clone()),
        Transform::default(),
        Visibility::Hidden,
    ));
    commands
        .spawn((
            DespawnOnExit(Scene::World),
            Player::default(),
            // A lantern on the belt.
            Light::flickering(105.0, [255, 196, 130]),
            Actor::bundle(poses),
            standing_at(session.position.0, session.position.1),
        ))
        .with_children(|parent| {
            parent.spawn(shadow(&art, 14.0));
            for second in [false, true] {
                parent.spawn((
                    Hand { second },
                    Sprite::default(),
                    Anchor::CENTER_LEFT,
                    Transform::default(),
                ));
            }
        });
}

fn use_pack(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Controls,
    mut session: ResMut<Session>,
    mut toasts: ResMut<Toasts>,
) {
    let hero = &mut session.hero;
    if controls.just_pressed(Control::HealthPotion) && !hero.drink_health() {
        toasts.push(if hero.health_potions == 0 {
            "No health potions left"
        } else {
            "You are in full health"
        });
    }
    if controls.just_pressed(Control::ManaPotion) && !hero.drink_mana() {
        toasts.push(if hero.mana_potions == 0 {
            "No mana potions left"
        } else {
            "Your mana is full"
        });
    }
    for (slot, key) in WEAPON_KEYS.into_iter().enumerate() {
        if keys.just_pressed(key)
            && let Some(weapon) = hero.weapons.get(slot).copied()
            && !hero.equip(weapon)
        {
            toasts.push("Only a samurai can wield two swords");
        }
    }
}

/// Mages, and anyone wielding magic, aim at the nearest foe they can see. Everyone else aims at
/// the mouse. Without a foe or a mouse, attacks go where the hero is walking.
fn aim(
    controls: Controls,
    session: Res<Session>,
    land: Res<Land>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform)>,
    mut player: Single<(&mut Player, &Transform)>,
    foes: Query<(Entity, &Foe, &Actor, &Transform)>,
) {
    let (player, transform) = &mut *player;
    let from = transform.translation.truncate() + Vec2::Y * CHEST_HEIGHT;
    let hero = &session.hero;
    let magic = match hero.weapon().kind {
        WeaponKind::Magic(element) => Some(ShotKind::Spell(element)),
        _ => None,
    };
    player.target = None;
    let direction = if hero.class == Class::Mage || magic.is_some() {
        let reach = hero.weapon().reach.max(MIN_TARGET_RANGE);
        let nearest = foes
            .iter()
            .map(|(entity, foe, actor, place)| {
                let centre = foe.centre(place);
                (centre.distance(from), entity, centre, actor.velocity)
            })
            .filter(|(distance, _, centre, _)| *distance < reach && sees(&land, from, *centre))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest {
            Some((distance, entity, centre, velocity)) => {
                player.target = Some(entity);
                // Lead a moving foe by the time the spell needs to get there.
                let flight = magic.map_or(0.0, |shot| distance / shot.speed());
                centre + velocity * flight - from
            }
            None => controls.walking_direction(),
        }
    } else {
        let pointer = window
            .single()
            .ok()
            .and_then(Window::cursor_position)
            .zip(camera.single().ok())
            .and_then(|(cursor, (camera, place))| camera.viewport_to_world_2d(place, cursor).ok());
        match pointer {
            Some(pointer) => pointer - from,
            None => controls.walking_direction(),
        }
    };
    if let Some(direction) = direction.try_normalize() {
        player.aim = direction;
    }
}

/// Whether a shot between two points would not hit terrain.
fn sees(land: &Land, from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / 6.0).ceil().max(1.0);
    (0..steps as i32).all(|step| {
        let at = from.lerp(to, step as f32 / steps);
        !hits_terrain(land, at)
    })
}

#[derive(Component)]
struct TargetRing;

fn show_target(
    player: Single<&Player>,
    foes: Query<(&Foe, &Transform), Without<TargetRing>>,
    mut ring: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<TargetRing>>,
) {
    let (place, sprite, visibility) = &mut *ring;
    let target = player.target.and_then(|target| foes.get(target).ok());
    visibility.set_if_neq(if target.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if let Some((foe, at)) = target {
        let width = foe.stats().radius * 3.2;
        place.translation = at.translation + Vec3::new(0.0, 1.0, -0.0008);
        sprite.custom_size = Some(Vec2::new(width, width * 0.44));
    }
}

fn walk(
    time: Res<Time>,
    controls: Controls,
    land: Res<Land>,
    mut session: ResMut<Session>,
    mut player: Single<(&mut Player, &mut Actor, &mut Transform, &mut Sprite)>,
) {
    let (player, actor, transform, sprite) = &mut *player;
    let dt = time.delta_secs();
    session.hero.regenerate(dt);
    let direction = controls.walking_direction();

    player.dash -= dt;
    player.dash_cooldown -= dt;
    if controls.just_pressed(Control::Dash) && player.dash_cooldown <= 0.0 {
        player.dash = DASH_SECONDS;
        player.dash_cooldown = DASH_COOLDOWN;
        player.dash_direction = direction.try_normalize().unwrap_or(player.aim);
    }
    let own = if player.is_dashing() {
        player.dash_direction * DASH_SPEED
    } else {
        direction * session.hero.walk_speed()
    };
    let by = (own + player.push) * dt;
    player.push *= (-10.0 * dt).exp();

    let at = transform.translation;
    let (x, y) = land.slide((at.x, at.y), (by.x, by.y), HALF_WIDTH);
    transform.translation.x = x;
    transform.translation.y = y;
    session.position = (x, y);

    actor.velocity = own;
    actor.gaze = Some(player.aim);
    player.flinch -= dt;
    sprite.color = if player.flinch > 0.0 {
        Color::srgb(1.0, 0.45, 0.4)
    } else if player.is_dashing() {
        Color::srgba(1.0, 1.0, 1.0, 0.55)
    } else {
        Color::WHITE
    };
}

fn attack(
    mut commands: Commands,
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    controls: Controls,
    art: Res<Art>,
    mut session: ResMut<Session>,
    mut toasts: ResMut<Toasts>,
    mut player: Single<(&mut Player, &Transform)>,
    foes: Query<(Entity, &Foe, &Transform)>,
    mut strikes: MessageWriter<Strike>,
) {
    let (player, transform) = &mut *player;
    let dt = time.delta_secs();
    player.attack_cooldown -= dt;
    player.swing -= dt;
    let from = transform.translation.truncate() + Vec2::Y * CHEST_HEIGHT;

    let mut swings = false;
    if let Some(delay) = &mut player.second_strike {
        *delay -= dt;
        if *delay <= 0.0 {
            player.second_strike = None;
            // The weapon may have been changed since the first strike.
            swings = session.hero.weapon().kind == WeaponKind::TwinBlades;
        }
    }
    let attacking = buttons.pressed(MouseButton::Left) || controls.pressed(Control::Attack);
    if attacking && player.attack_cooldown <= 0.0 {
        if !session.hero.pay_attack() {
            if buttons.just_pressed(MouseButton::Left) || controls.just_pressed(Control::Attack) {
                toasts.push("Not enough mana");
            }
            return;
        }
        player.attack_cooldown = session.hero.attack_interval();
        player.swing = SWING_SECONDS;
        let weapon = session.hero.weapon();
        let shot = match weapon.kind {
            WeaponKind::Bow => Some(ShotKind::Arrow),
            WeaponKind::Magic(element) => Some(ShotKind::Spell(element)),
            _ => None,
        };
        if let Some(kind) = shot {
            let damage = session.hero.strike_damage(session.hero.equipped);
            let muzzle = from + player.aim * 8.0;
            Shot::spawn(
                &mut commands,
                &art,
                kind,
                muzzle,
                player.aim,
                weapon.reach,
                damage,
                false,
            );
        } else {
            swings = true;
            if weapon.kind == WeaponKind::TwinBlades {
                player.second_strike = Some(SECOND_STRIKE_DELAY);
            }
        }
    }
    if swings {
        player.swing = SWING_SECONDS;
        let weapon = session.hero.weapon();
        // Cosine of the half angle a swing covers, and how hard it throws foes back.
        let (width, push) = match weapon.kind {
            WeaponKind::TwoHanded => (-0.1, 190.0),
            _ => (0.35, 90.0),
        };
        spawn_slash(&mut commands, &art, from, player.aim, weapon.reach);
        for (target, foe, place) in &foes {
            let towards = foe.centre(place) - from;
            let distance = towards.length();
            let radius = foe.stats().radius;
            let in_front = distance < radius || towards.dot(player.aim) >= width * distance;
            if distance < weapon.reach + radius && in_front {
                strikes.write(Strike {
                    target,
                    damage: session.hero.strike_damage(session.hero.equipped),
                    push: player.aim * push,
                    burns: false,
                });
            }
        }
    }
}

fn hold_weapon(
    session: Res<Session>,
    art: Res<Art>,
    player: Single<&Player>,
    mut hands: Query<(&Hand, &mut Sprite, &mut Transform)>,
) {
    let weapon: WeaponId = session.hero.equipped;
    let kind = weapon.stats().kind;
    let angle = player.aim.to_angle();
    let swung = (player.swing.max(0.0) / SWING_SECONDS).min(1.0);
    for (hand, mut sprite, mut transform) in &mut hands {
        let image = &art.weapons[&weapon];
        if sprite.image != *image {
            sprite.image = image.clone();
        }
        let hidden = hand.second && kind != WeaponKind::TwinBlades;
        sprite.color.set_alpha(if hidden { 0.0 } else { 1.0 });
        sprite.flip_y = player.aim.x < 0.0;
        // Aiming north puts the weapon behind the body.
        let layer = if player.aim.y > 0.5 { -0.0002 } else { 0.0002 };
        if let WeaponKind::Magic(_) = kind {
            // A wand stays upright in the hand at the hero's side and only dips towards the
            // target while casting.
            let side = if player.aim.x < 0.0 { -1.0 } else { 1.0 };
            // Dips and rises again within one cast, without a jump at either end.
            let dip = (swung * std::f32::consts::PI).sin();
            let lean = side * (0.3 + 0.5 * dip);
            let grip = Vec2::new(side * 6.5, CHEST_HEIGHT - 4.0);
            *transform = Transform::from_translation(grip.extend(layer))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2 - lean));
            continue;
        }
        // Blades rest raised and sweep through the aim; bows always point at it.
        let side = if hand.second { -1.0 } else { 1.0 };
        let tilt = match kind {
            WeaponKind::Bow => 0.0,
            _ => side * (0.8 - 1.8 * swung) * if player.aim.x < 0.0 { -1.0 } else { 1.0 },
        };
        let across = player.aim.perp()
            * side
            * if kind == WeaponKind::TwinBlades {
                4.0
            } else {
                0.0
            };
        let grip = Vec2::new(0.0, CHEST_HEIGHT - 2.0) + player.aim * 4.0 + across;
        *transform = Transform::from_translation(grip.extend(layer))
            .with_rotation(Quat::from_rotation_z(angle + tilt));
    }
}

/// Distance in world units beyond which nothing is ever on screen.
pub const OUT_OF_SIGHT: f32 = CHUNK as f32 * emberfall_core::world::TILE * 1.2;
