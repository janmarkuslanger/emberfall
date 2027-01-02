//! Villagers, chests, flowers and everything else the hero can walk up to and use.

use std::collections::HashSet;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::hero::BLESSING_POINTS;
use emberfall_core::people::PersonId;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::quest::{Deed, QuestId, Task};
use emberfall_core::skill::SkillId;
use emberfall_core::theft::STRONGBOXES;
use emberfall_core::world::peril;
use emberfall_core::world::{AreaId, Portal, chest, distance, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::Art;
use crate::controls::{Control, Controls};
use crate::hud::Toasts;
use crate::light::Light;
use crate::menu::{Menu, Moment, Page};
use crate::player::{HALF_WIDTH, Player};
use crate::terrain::Picked;
use crate::travel::Journey;
use crate::{Dice, Land, Play, Scene, Session};

/// Enough to talk across a counter.
const ARMS_LENGTH: f32 = 34.0;
/// Enough to get back into a boat from wherever one has stepped ashore.
const GANGWAY: f32 = 64.0;
const STROLL_SPEED: f32 = 16.0;
const STROLL_REACH: f32 = 36.0;
const BLOOM_HEALS: f32 = 8.0;
const APPLES_ON_A_TREE: u32 = 3;
const HEART_LASTS: f32 = 1.4;
/// In the lands where one sets out. More perilous ones teach more.
const DISCOVERY_XP: f32 = 15.0;

#[derive(Component, Clone, Copy)]
pub enum Interactable {
    Person(PersonId),
    Chest(PlaceId),
    /// A locked box in somebody's house.
    Strongbox(PlaceId),
    FrostBloom((i32, i32)),
    AppleTree((i32, i32)),
    Shrine(PlaceId),
    /// The boat of a harbour.
    Boat(PlaceId),
    Door(Portal),
    /// Something to examine for a quest.
    Trace(Moment),
    /// Something that a quest begins with.
    Find(QuestId),
    /// A body, by its number.
    Remains(u32),
    /// Someone without a name, and a number that decides what they say.
    Resident(usize),
    Horse,
}

/// Rises for the seconds that are left and is gone.
#[derive(Component)]
struct Heart(f32);

/// Ordinary people wander a little around where they belong.
#[derive(Component)]
struct Stroller {
    home: Vec2,
    walk: Vec2,
    left: f32,
}

/// What pressing the interaction key would do right now.
#[derive(Resource, Default)]
pub struct Prompt(pub Option<Offer>);

pub struct Offer {
    pub text: String,
    /// What it would be done to.
    pub thing: Entity,
}

/// The mark above a villager that has a quest to give or to end.
#[derive(Component)]
struct QuestMark(PersonId);

pub fn plugin(app: &mut App) {
    app.init_resource::<Prompt>()
        .add_systems(OnEnter(Scene::World), settle)
        .add_systems(
            Update,
            (gather, interact, discover, stroll)
                .chain()
                .in_set(Play::Act),
        )
        .add_systems(Update, (mark_quests, raise_hearts).in_set(Play::Present));
}

fn settle(mut commands: Commands, art: Res<Art>, session: Res<Session>, land: Res<Land>) {
    for portal in land.portals() {
        let (x, y) = tile_centre(portal.tile);
        commands.spawn((
            DespawnOnExit(Scene::World),
            Interactable::Door(*portal),
            Transform::from_xyz(x, y, 0.0),
        ));
    }
    for (i, tile) in land.residents().iter().enumerate() {
        let (x, y) = tile_centre(*tile);
        let pick = i + tile.0 as usize;
        commands
            .spawn((
                DespawnOnExit(Scene::World),
                Interactable::Resident(pick),
                Stroller {
                    home: Vec2::new(x, y),
                    walk: Vec2::ZERO,
                    left: 0.0,
                },
                Actor::bundle(art.residents[pick % art.residents.len()].clone()),
                standing_at(x, y),
            ))
            .with_child(shadow(&art, 14.0));
    }
    for (i, tile) in land.horses().iter().enumerate() {
        let (x, y) = tile_centre(*tile);
        let pick = i + tile.0 as usize;
        commands
            .spawn((
                DespawnOnExit(Scene::World),
                Interactable::Horse,
                Stroller {
                    home: Vec2::new(x, y),
                    walk: Vec2::ZERO,
                    left: 0.0,
                },
                Actor::bundle(art.horses[pick % art.horses.len()].clone()),
                standing_at(x, y),
            ))
            .with_child(shadow(&art, 30.0));
    }
    for place in PlaceId::ALL {
        let (area, tile) = chest(place);
        if place.treasure().is_none() || area != land.id() {
            continue;
        }
        let (x, y) = tile_centre(tile);
        let opened = session.journal.is_opened(place);
        let image = if opened { &art.open_chest } else { &art.chest };
        let mut chest = commands.spawn((
            DespawnOnExit(Scene::World),
            Sprite::from_image(image.clone()),
            Anchor::BOTTOM_CENTER,
            standing_at(x, y),
        ));
        if !opened {
            chest.insert(Interactable::Chest(place));
        }
    }
    for spot in STRONGBOXES.iter().filter(|spot| spot.area() == land.id()) {
        let (x, y) = tile_centre(spot.tile());
        let cracked = session.is_cracked(spot.place());
        let image = if cracked { &art.open_chest } else { &art.chest };
        let mut strongbox = commands.spawn((
            DespawnOnExit(Scene::World),
            // Darker than what anybody may open.
            Sprite {
                color: Color::srgb(0.6, 0.66, 0.8),
                ..Sprite::from_image(image.clone())
            },
            Anchor::BOTTOM_CENTER,
            standing_at(x, y),
        ));
        if !cracked {
            strongbox.insert(Interactable::Strongbox(spot.place()));
        }
    }
    if land.id() != AreaId::Outdoors {
        return;
    }
    for place in PlaceId::ALL {
        if place.blessing().is_none() {
            continue;
        }
        let (x, y) = tile_centre(place.altar_tile());
        let spent = session.journal.is_opened(place);
        let image = if spent { &art.spent_altar } else { &art.altar };
        let mut altar = commands.spawn((
            DespawnOnExit(Scene::World),
            Sprite::from_image(image.clone()),
            Anchor::BOTTOM_CENTER,
            standing_at(x, y),
        ));
        if !spent {
            altar.insert((
                Interactable::Shrine(place),
                Light::flickering(120.0, [120, 176, 255]),
            ));
        }
    }
}

/// People come and go with the quests they belong to.
fn gather(
    mut commands: Commands,
    art: Res<Art>,
    session: Res<Session>,
    land: Res<Land>,
    present: Query<(Entity, &Interactable)>,
) {
    let wanted = |person: PersonId| {
        let travels = session
            .journal
            .company()
            .any(|(_, companion)| companion.person == person);
        person.area() == land.id() && person.is_present(&session.journal) && !travels
    };
    let mut met = HashSet::new();
    for (entity, thing) in &present {
        if let Interactable::Person(person) = thing {
            met.insert(*person);
            if !wanted(*person) {
                commands.entity(entity).despawn();
            }
        }
    }
    for person in PersonId::ALL {
        if met.contains(&person) || !wanted(person) {
            continue;
        }
        let (x, y) = tile_centre(person.tile());
        let size = if person.info().is_child { 0.78 } else { 1.0 };
        commands
            .spawn((
                DespawnOnExit(Scene::World),
                Interactable::Person(person),
                Actor::bundle(art.people[&person].clone()),
                standing_at(x, y).with_scale(Vec2::splat(size).extend(1.0)),
            ))
            .with_children(|parent| {
                parent.spawn(shadow(&art, 14.0));
                parent.spawn((
                    QuestMark(person),
                    Text2d::default(),
                    TextFont {
                        font_size: FontSize::Px(48.0),
                        weight: FontWeight::BOLD,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.82, 0.3)),
                    Transform::from_xyz(0.0, 33.0, 1.0).with_scale(Vec3::splat(0.3)),
                ));
            });
    }
}

fn interact(
    mut commands: Commands,
    controls: Controls,
    art: Res<Art>,
    land: Res<Land>,
    mut player: Single<&mut Transform, (With<Player>, Without<Interactable>)>,
    mut things: Query<(Entity, &Interactable, &GlobalTransform, Option<&mut Sprite>)>,
    mut session: ResMut<Session>,
    mut prompt: ResMut<Prompt>,
    mut menu: ResMut<Menu>,
    mut toasts: ResMut<Toasts>,
    mut picked: ResMut<Picked>,
    mut journey: ResMut<Journey>,
) {
    let hero = player.translation.truncate();
    let nearest = things
        .iter_mut()
        .map(|(entity, thing, place, sprite)| {
            let distance = place.translation().truncate().distance(hero);
            (distance, entity, *thing, sprite)
        })
        .filter(|(distance, _, thing, _)| match (session.aboard(), thing) {
            (None, Interactable::Boat(_)) => *distance < GANGWAY,
            (None, _) => *distance < ARMS_LENGTH,
            // From a boat one can only step out of it, and not into the water.
            (Some(boat), Interactable::Boat(other)) => {
                boat == *other && land.shore_near(session.position).is_some()
            }
            (Some(_), _) => false,
        })
        // Passers-by must not come between the hero and somebody who matters, and neither must
        // what the hero has left behind on purpose.
        .min_by(|a, b| {
            let rank = |thing: &Interactable| match thing {
                Interactable::Resident(_) | Interactable::Horse => 2,
                Interactable::Remains(id) => {
                    session.body(*id).is_some_and(|body| body.is_searched) as u8
                }
                _ => 0,
            };
            let order = rank(&a.2).cmp(&rank(&b.2));
            order.then(a.0.total_cmp(&b.0))
        });
    let Some((_, entity, thing, sprite)) = nearest else {
        prompt.0 = None;
        return;
    };
    let offer = match thing {
        Interactable::Person(person) => {
            let person = person.info();
            format!("Talk to {}, {}", person.name, person.role)
        }
        Interactable::Chest(_) => "Open chest".into(),
        Interactable::Strongbox(_) if session.hero.knows(SkillId::Lockpicking) => {
            "Pick the lock".into()
        }
        Interactable::Strongbox(_) => "Look at the strongbox".into(),
        Interactable::Shrine(_) => "Pray at the altar".into(),
        Interactable::Boat(_) if session.aboard().is_some() => "Go ashore".into(),
        Interactable::Boat(_) => "Get into the boat".into(),
        Interactable::Door(portal) => match (session.area, portal.to) {
            (AreaId::Outdoors, to @ (AreaId::City(_) | AreaId::Cave(_))) => {
                format!("Enter {}", to.name())
            }
            (AreaId::Interior(_), _) => "Leave".into(),
            (from, AreaId::Outdoors) => format!("Leave {}", from.name()),
            (_, to) => format!("Enter the {}", to.name()),
        },
        Interactable::Trace(moment) => moment
            .task()
            .and_then(Task::search)
            .map_or("Examine", |search| search.what)
            .into(),
        Interactable::Find(quest) => {
            let find = quest.info().find;
            format!("Look at: {}", find.map_or("", |find| find.what))
        }
        Interactable::Remains(id) => {
            format!(
                "Search: {}",
                session.body(id).map_or("", |body| body.name())
            )
        }
        Interactable::Resident(_) => "Talk".into(),
        Interactable::FrostBloom(_) => "Pick frost bloom".into(),
        Interactable::AppleTree(_) => "Pick apples".into(),
        Interactable::Horse if session.hero.apples > 0 => "Give the horse an apple".into(),
        Interactable::Horse => "Stroke the horse".into(),
    };
    prompt.0 = Some(Offer {
        text: format!("[{}]  {offer}", controls.label(Control::Interact)),
        thing: entity,
    });
    if !controls.just_pressed(Control::Interact) {
        return;
    }
    let show = |image: &Handle<Image>| {
        if let Some(mut sprite) = sprite {
            sprite.image = image.clone();
        }
    };
    match thing {
        Interactable::Person(person) => menu.open(Page::Talk(person)),
        Interactable::Door(portal) => journey.begin(portal),
        Interactable::Boat(harbour) => {
            if session.aboard().is_some() {
                session.go_ashore(&land);
            } else if session.board(harbour) {
                toasts.push("You push off. Step ashore wherever there is land");
            }
            let (x, y) = session.position;
            player.translation = standing_at(x, y).translation;
        }
        Interactable::Trace(moment) => menu.open(Page::Found(moment)),
        Interactable::Find(quest) => menu.open(Page::Find(quest)),
        Interactable::Remains(id) => {
            session.search(id);
            menu.open(Page::Remains(id));
        }
        Interactable::Resident(pick) => {
            toasts.push(format!("Stranger: \"{}\"", session.hearsay(pick)));
        }
        Interactable::Chest(place) => {
            show(&art.open_chest);
            commands.entity(entity).remove::<Interactable>();
            if let Some((spoils, progress)) = session.open_chest(place) {
                for spoil in spoils {
                    toasts.found(spoil);
                }
                toasts.progress(&progress, session.hero.level);
            }
        }
        Interactable::Strongbox(place) => match session.crack(place) {
            Some(spoils) => {
                show(&art.open_chest);
                commands.entity(entity).remove::<Interactable>();
                for spoil in spoils {
                    toasts.found(spoil);
                }
            }
            None => toasts.push("Locked. Somebody could teach you how to open this"),
        },
        Interactable::Shrine(place) => {
            show(&art.spent_altar);
            commands.entity(entity).remove::<(Interactable, Light)>();
            if let Some(attribute) = session.pray(place) {
                toasts.push(format!(
                    "The shrine blesses you: {} +{}",
                    attribute.label(),
                    attribute.step() * BLESSING_POINTS
                ));
            }
        }
        Interactable::AppleTree(tile) => {
            show(&art.picked_tree);
            commands.entity(entity).remove::<Interactable>();
            picked.0.insert(tile);
            session.hero.apples += APPLES_ON_A_TREE;
            toasts.push(format!("Picked {APPLES_ON_A_TREE} apples"));
        }
        Interactable::Horse if session.hero.give_apple() => {
            commands.entity(entity).with_child((
                Heart(HEART_LASTS),
                Sprite::from_image(art.heart.clone()),
                Transform::from_xyz(0.0, 38.0, 1.0),
            ));
            toasts.push("The horse eats the apple from your hand and blows warm air at you.");
        }
        Interactable::Horse => {
            toasts.push("The horse sniffs at your empty hands. It would like an apple.");
        }
        Interactable::FrostBloom(tile) => {
            commands.entity(entity).despawn();
            picked.0.insert(tile);
            session.hero.heal(BLOOM_HEALS);
            toasts.push("Picked a frost bloom. It soothes your wounds.");
            let progress = session.record(Deed::Gathered);
            toasts.progress(&progress, session.hero.level);
        }
    }
}

fn raise_hearts(
    mut commands: Commands,
    time: Res<Time>,
    mut hearts: Query<(Entity, &mut Heart, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut heart, mut transform, mut sprite) in &mut hearts {
        heart.0 -= time.delta_secs();
        transform.translation.y += 9.0 * time.delta_secs();
        sprite.color.set_alpha((heart.0 * 2.0).clamp(0.0, 1.0));
        if heart.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn stroll(
    time: Res<Time>,
    land: Res<Land>,
    player: Single<&Transform, With<Player>>,
    mut dice: ResMut<Dice>,
    mut strollers: Query<(&mut Stroller, &mut Actor, &mut Transform), Without<Player>>,
) {
    let hero = player.translation.truncate();
    for (mut stroller, mut actor, mut transform) in &mut strollers {
        let at = transform.translation.truncate();
        // They stop and look up when the hero comes close.
        if at.distance(hero) < ARMS_LENGTH {
            actor.velocity = Vec2::ZERO;
            actor.gaze = Some(hero - at);
            continue;
        }
        actor.gaze = None;
        stroller.left -= time.delta_secs();
        if stroller.left <= 0.0 {
            stroller.left = dice.range(1.0, 4.0);
            stroller.walk = if at.distance(stroller.home) > STROLL_REACH {
                (stroller.home - at).normalize_or_zero()
            } else if dice.chance(0.6) {
                Vec2::ZERO
            } else {
                Vec2::from_angle(dice.range(0.0, std::f32::consts::TAU))
            };
        }
        let by = stroller.walk * STROLL_SPEED * time.delta_secs();
        let (x, y) = land.slide((at.x, at.y), (by.x, by.y), HALF_WIDTH);
        actor.velocity = if (x, y) == (at.x, at.y) {
            Vec2::ZERO
        } else {
            stroller.walk * STROLL_SPEED
        };
        transform.translation.x = x;
        transform.translation.y = y;
    }
}

fn discover(mut session: ResMut<Session>, mut toasts: ResMut<Toasts>) {
    if session.area != AreaId::Outdoors {
        return;
    }
    let tile = tile_at(session.position.0, session.position.1);
    session.look_around(tile);
    for place in PlaceId::ALL {
        let info = place.info();
        if session.journal.is_discovered(place)
            || distance(info.tile, tile) > info.radius as f32 + 1.0
        {
            continue;
        }
        let progress = session.record(Deed::Discovered(place));
        toasts.push(format!("Discovered: {}", info.name));
        if info.kind == PlaceKind::StandingStone {
            toasts.push("The stone whispers a name: Vharnoth...");
        }
        let peril = peril(session.seed, session.area, session.position);
        let levels = session.hero.gain_xp((DISCOVERY_XP * peril) as u32);
        toasts.levels(levels, session.hero.level);
        toasts.progress(&progress, session.hero.level);
    }
}

fn mark_quests(session: Res<Session>, mut marks: Query<(&QuestMark, &mut Text2d)>) {
    for (mark, mut text) in &mut marks {
        let symbol = if !session.journal.matters_for(mark.0).is_empty() {
            "?"
        } else if session
            .journal
            .offers_of(mark.0, session.hero.level)
            .next()
            .is_some()
        {
            "!"
        } else {
            ""
        };
        if text.0 != symbol {
            text.0 = symbol.into();
        }
    }
}
