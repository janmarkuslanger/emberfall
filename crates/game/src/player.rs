//! The hero: movement, aiming and attacking.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberfall_core::belt::Usable;
use emberfall_core::boat::BOAT_SPEED;
use emberfall_core::hero::Class;
use emberfall_core::weapon::WeaponKind;
use emberfall_core::world::{CHUNK, tile_at};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::{Art, Look, Poses};
use crate::combat::{Shot, ShotKind, Strike, hits_terrain, spawn_slash};
use crate::controls::{Control, Controls};
use crate::foes::Foe;
use crate::held::{Armed, SWING_SECONDS, Stance, arm};
use crate::hud::Toasts;
use crate::light::Light;
use crate::steed::Raised;
use crate::{Land, Play, Scene, Session};

pub const HALF_WIDTH: f32 = 4.0;
/// Height of hands and heart above the feet.
pub const CHEST_HEIGHT: f32 = 9.0;
/// Foes this close are targeted even by a mage with a short weapon.
const MIN_TARGET_RANGE: f32 = 120.0;
const DASH_SPEED: f32 = 330.0;
const DASH_SECONDS: f32 = 0.16;
const DASH_COOLDOWN: f32 = 0.9;
const SECOND_STRIKE_DELAY: f32 = 0.14;
/// How long a bow stays raised after a shot.
const AIM_SECONDS: f32 = 0.5;
/// How long the weapon stays in the hand once everything is over.
const WARY_SECONDS: f32 = 4.0;
/// Foes that have noticed the hero make them draw at this distance.
const THREAT: f32 = 170.0;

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
    /// The foe that bows and magic are aimed at.
    target: Option<Entity>,
    attack_cooldown: f32,
    /// Time until the other sword of a pair follows.
    second_strike: Option<f32>,
    /// Time since the last strike.
    since_strike: f32,
    /// Whether that was the other sword of a pair.
    is_second: bool,
    /// Whether the hero keeps attacking.
    attacks: bool,
    /// Time until the weapon is put away.
    wary: f32,
    dash: f32,
    dash_cooldown: f32,
    dash_direction: Vec2,
    push: Vec2,
    flinch: f32,
    /// Where the boat or the horse is heading.
    course: Vec2,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            aim: Vec2::NEG_Y,
            target: None,
            attack_cooldown: 0.0,
            second_strike: None,
            since_strike: f32::MAX,
            is_second: false,
            attacks: false,
            wary: 0.0,
            dash: 0.0,
            dash_cooldown: 0.0,
            dash_direction: Vec2::ZERO,
            push: Vec2::ZERO,
            flinch: 0.0,
            course: Vec2::ZERO,
        }
    }
}

impl Player {
    /// Nothing can touch the hero during a dash.
    pub fn is_dashing(&self) -> bool {
        self.dash > 0.0
    }

    /// Where the hero steers a boat, or how fast and where to they ride; zero while neither moves.
    pub fn course(&self) -> Vec2 {
        self.course
    }

    /// Whether a blow, an arrow or a spell has left the hero in this very moment.
    pub fn has_just_struck(&self) -> bool {
        self.since_strike == 0.0
    }

    pub fn aim(&self) -> Vec2 {
        self.aim
    }

    pub fn target(&self) -> Option<Entity> {
        self.target
    }

    /// What the hero does with the weapon in one of their hands.
    fn stance(&self, kind: WeaponKind, second: bool) -> Stance {
        let lasts = match kind {
            WeaponKind::Bow => AIM_SECONDS,
            _ => SWING_SECONDS,
        };
        if self.since_strike < lasts && self.is_second == second {
            Stance::Striking(self.aim, self.since_strike / lasts)
        } else if self.wary > 0.0 {
            Stance::Ready
        } else {
            Stance::Stowed
        }
    }

    /// Whether the next arrow is already on the string.
    fn draws_bow(&self) -> bool {
        self.attacks && self.since_strike > 0.12
    }

    fn strike(&mut self, is_second: bool) {
        self.since_strike = 0.0;
        self.is_second = is_second;
        self.wary = WARY_SECONDS;
    }

    pub fn hurt(&mut self, push: Vec2) {
        self.push = push;
        self.flinch = 0.2;
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::World), spawn)
        .add_systems(
            Update,
            (use_pack, aim, walk, attack, show_weapon)
                .chain()
                .in_set(Play::Act),
        )
        .add_systems(Update, show_target.in_set(Play::Present));
}

fn spawn(
    mut commands: Commands,
    session: Res<Session>,
    art: Res<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    let hero = &session.hero;
    let look = Look::hero(hero.gender, hero.race, hero.class).wearing(hero.coat);
    let poses = Poses::of(&look, &mut images);
    commands.spawn((
        DespawnOnExit(Scene::World),
        TargetRing,
        Sprite::from_image(art.target_ring.clone()),
        Transform::default(),
        Visibility::Hidden,
    ));
    let mut figure = commands.spawn((
        DespawnOnExit(Scene::World),
        Player::default(),
        // A lantern on the belt.
        Light::flickering(105.0, [255, 196, 130]),
        Actor::bundle(poses),
        Raised::default(),
        standing_at(session.position.0, session.position.1),
    ));
    figure.with_child(shadow(&art, 14.0));
    arm(&mut figure, hero.equipped);
}

fn use_pack(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Controls,
    mut session: ResMut<Session>,
    mut toasts: ResMut<Toasts>,
) {
    let hero = &mut session.hero;
    for usable in controls.just_used(&hero.belt) {
        let is_used = match usable {
            Some(Usable::HealthPotion) => hero.drink_health(),
            Some(Usable::ManaPotion) => hero.drink_mana(),
            Some(Usable::Apple) => hero.eat_apple(),
            // Whoever throws it takes care of that.
            Some(Usable::Rope) => true,
            None => false,
        };
        if is_used {
            continue;
        }
        let is_gone = usable.is_none_or(|usable| hero.supply_of(usable) == 0);
        toasts.push(match (usable, is_gone) {
            (Some(Usable::HealthPotion), true) => "No health potions left",
            (Some(Usable::ManaPotion), true) => "No mana potions left",
            (Some(Usable::ManaPotion), false) => "Your mana is full",
            (Some(Usable::Apple), true) => "No apples left",
            (Some(_), _) => "You are in full health",
            (None, _) => "Nothing is in that slot. You can fill it in the pack",
        });
    }
    if controls.just_pressed(Control::SwitchWeapon) && !hero.switch_weapon() {
        toasts.push("You have no second weapon");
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

/// Bows, magic and mages aim at the nearest foe in sight. Blades aim at the mouse. Without a foe or a mouse, attacks go where the hero is walking.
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
    let shot = ShotKind::of(hero.weapon().kind);
    player.target = None;
    if session.is_riding() {
        return;
    }
    let direction = if hero.class == Class::Mage || shot.is_some() {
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
                // Lead a moving foe by the time the shot needs to get there.
                let flight = shot.map_or(0.0, |shot| distance / shot.speed());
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
pub fn sees(land: &Land, from: Vec2, to: Vec2) -> bool {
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
    player.course = Vec2::ZERO;
    if session.aboard().is_some() {
        player.course = direction;
        player.dash = 0.0;
        let by = (direction * BOAT_SPEED + player.push * 0.3) * dt;
        player.push *= (-10.0 * dt).exp();
        player.flinch -= dt;
        sprite.color = complexion(player);
        let at = transform.translation;
        let (x, y) = land.sail((at.x, at.y), (by.x, by.y));
        transform.translation.x = x;
        transform.translation.y = y;
        session.position = (x, y);
        // Whoever rows does not walk.
        actor.velocity = Vec2::ZERO;
        let looks = if player.wary > 0.0 {
            player.aim
        } else {
            direction
        };
        actor.gaze = (looks != Vec2::ZERO).then_some(looks);
        return;
    }

    player.dash_cooldown -= dt;
    let (x, y) = tile_at(transform.translation.x, transform.translation.y);
    if let Some(speed) = session.riding_speed(land.ground(x, y)) {
        player.dash = 0.0;
        if controls.just_pressed(Control::Dash) {
            // The quickest way down. Whoever has just landed needs a moment.
            session.dismount();
            player.dash_cooldown = DASH_COOLDOWN;
            return;
        }
        player.course = direction * speed;
        let by = (player.course + player.push * 0.3) * dt;
        player.push *= (-10.0 * dt).exp();
        player.flinch -= dt;
        sprite.color = complexion(player);
        let at = transform.translation;
        let (x, y) = land.slide((at.x, at.y), (by.x, by.y), HALF_WIDTH);
        transform.translation.x = x;
        transform.translation.y = y;
        session.position = (x, y);
        // It is the horse that walks.
        actor.velocity = Vec2::ZERO;
        actor.gaze = (direction != Vec2::ZERO).then_some(direction);
        return;
    }

    player.dash -= dt;
    if controls.just_pressed(Control::Dash) && player.dash_cooldown <= 0.0 {
        player.dash = DASH_SECONDS;
        player.dash_cooldown = DASH_COOLDOWN * session.hero.dash_delay();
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
    // Being thrown about does not count, nor does walking against a wall.
    let walked = Vec2::new(x - at.x, y - at.y).length();
    session.hero.walked(walked.min(own.length() * dt));

    actor.velocity = own;
    // With the weapon put away, there is nothing to look at but the way.
    actor.gaze = (player.wary > 0.0).then_some(player.aim);
    player.flinch -= dt;
    sprite.color = complexion(player);
}

fn complexion(player: &Player) -> Color {
    if player.flinch > 0.0 {
        Color::srgb(1.0, 0.45, 0.4)
    } else if player.is_dashing() {
        Color::srgba(1.0, 1.0, 1.0, 0.55)
    } else {
        Color::WHITE
    }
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
    player.since_strike += dt;
    player.wary -= dt;
    let wants_to =
        buttons.just_pressed(MouseButton::Left) || controls.just_pressed(Control::Attack);
    if session.is_riding() {
        (player.attacks, player.second_strike, player.wary) = (false, None, 0.0);
        if wants_to {
            let key = controls.label(Control::Dash);
            toasts.push(format!(
                "Nobody fights from horseback. [{key}] gets you down"
            ));
        }
        return;
    }
    let from = transform.translation.truncate() + Vec2::Y * CHEST_HEIGHT;

    let threatens = |(_, foe, place): (Entity, &Foe, &Transform)| {
        foe.alert && foe.centre(place).distance(from) < THREAT
    };
    if foes.iter().any(threatens) {
        player.wary = WARY_SECONDS;
    }

    let mut swings = false;
    if let Some(delay) = &mut player.second_strike {
        *delay -= dt;
        if *delay <= 0.0 {
            player.second_strike = None;
            // The weapon may have been changed since the first strike.
            swings = session.hero.weapon().kind == WeaponKind::TwinBlades;
            if swings {
                player.strike(true);
            }
        }
    }
    let attacking = buttons.pressed(MouseButton::Left) || controls.pressed(Control::Attack);
    player.attacks = attacking;
    if attacking && player.attack_cooldown <= 0.0 {
        if !session.hero.pay_attack() {
            if wants_to {
                toasts.push("Not enough mana");
            }
            return;
        }
        player.attack_cooldown = session.hero.attack_interval();
        player.strike(false);
        let weapon = session.hero.weapon();
        if let Some(kind) = ShotKind::of(weapon.kind) {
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
                    by_hero: true,
                });
            }
        }
    }
}

fn show_weapon(session: Res<Session>, mut player: Single<(&Player, &mut Armed)>) {
    let (player, armed) = &mut *player;
    let weapon = session.hero.equipped;
    let kind = weapon.stats().kind;
    **armed = Armed {
        weapon,
        stances: [false, true].map(|second| player.stance(kind, second)),
        is_drawn: player.draws_bow(),
    };
}

/// Distance in world units beyond which nothing is ever on screen.
pub const OUT_OF_SIGHT: f32 = CHUNK as f32 * emberfall_core::world::TILE * 1.2;
