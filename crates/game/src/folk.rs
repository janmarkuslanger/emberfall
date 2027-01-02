//! Villagers, chests, flowers and everything else the hero can walk up to and use.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::daytime::Bedding;
use emberfall_core::hero::BLESSING_POINTS;
use emberfall_core::horse::Breed;
use emberfall_core::law::Crime;
use emberfall_core::nook::nooks;
use emberfall_core::people::PersonId;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::quest::{Deed, QuestId, Task};
use emberfall_core::skill::SkillId;
use emberfall_core::theft::STRONGBOXES;
use emberfall_core::trade::Trade;
use emberfall_core::wayfarer::Wayfarer;
use emberfall_core::world::peril;
use emberfall_core::world::{AreaId, Portal, chest, distance, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::Art;
use crate::bustle::Pet;
use crate::controls::{Control, Controls};
use crate::foes::Foe;
use crate::hud::Toasts;
use crate::light::Light;
use crate::menu::{Menu, Moment, Page};
use crate::player::{HALF_WIDTH, Player};
use crate::routines::{self, Commute};
use crate::terrain::Picked;
use crate::travel::Journey;
use crate::watch::{Trouble, small_talk};
use crate::{Dice, Land, Play, Scene, Session};

/// Enough to talk across a counter.
const ARMS_LENGTH: f32 = 34.0;
/// Enough to get back into a boat from wherever one has stepped ashore.
const GANGWAY: f32 = 64.0;
/// Nobody sleeps with a foe as near as that.
const TOO_CLOSE: f32 = 220.0;
const STROLL_SPEED: f32 = 16.0;
const STROLL_REACH: f32 = 36.0;
const BLOOM_HEALS: f32 = 8.0;
const APPLES_ON_A_TREE: u32 = 3;
const HEART_LASTS: f32 = 1.4;
/// Seconds after which somebody on their way has thought of something else to say.
const ATTENTION: f32 = 5.0;
/// In the lands where one sets out. More perilous ones teach more.
const DISCOVERY_XP: f32 = 15.0;

#[derive(Component, Clone, Copy)]
pub enum Interactable {
    Person(PersonId),
    /// Somebody who is asleep.
    Sleeper(PersonId),
    Chest(PlaceId),
    /// A locked box in somebody's house.
    Strongbox(PlaceId),
    FrostBloom((i32, i32)),
    AppleTree((i32, i32)),
    Signpost((i32, i32)),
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
    /// Someone who sells things at a stall, and a number that decides what they say.
    Seller(Trade, usize),
    Horse,
    /// The horse that belongs to the hero.
    Steed(Breed),
    /// Whoever sells horses at the stables.
    Groom,
    /// A cat or a dog that has nothing against being stroked.
    Pet(Pet),
    /// A hidden corner of a city, by its number.
    Nook(usize),
    /// Somewhere to lie down.
    Rest(Bedding),
    /// Somebody who was knocked out.
    Unconscious(PersonId),
    /// A guard without a name, and a number that decides what they say.
    Guard(usize),
    /// Somebody on their way, a number that decides what they say, and where they are going.
    Wayfarer(Wayfarer, usize, Option<PlaceId>),
    /// Somebody who lies by the way and cannot get up.
    Wounded,
    /// A guard who fights, and the city they do it for.
    Surrender(PlaceId),
    /// The door of a cell, seen from the inside.
    Cell,
}

/// Rises for the seconds that are left and is gone.
#[derive(Component)]
struct Heart(f32);

/// Ordinary people wander a little around where they belong.
#[derive(Component)]
pub struct Stroller {
    home: Vec2,
    walk: Vec2,
    left: f32,
}

impl Stroller {
    pub fn around(home: Vec2) -> Self {
        Self {
            home,
            walk: Vec2::ZERO,
            left: 0.0,
        }
    }

    /// Makes another spot the one they wander around.
    pub fn settle(&mut self, home: Vec2) {
        *self = Self::around(home);
    }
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
pub struct QuestMark(pub PersonId);

pub fn plugin(app: &mut App) {
    app.init_resource::<Prompt>()
        .add_systems(OnEnter(Scene::World), settle)
        .add_systems(
            Update,
            (interact, discover, stroll)
                .chain()
                .after(routines::gather)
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
    for (i, tile) in land.horses().iter().enumerate() {
        let (x, y) = tile_centre(*tile);
        // At the stables, there is one of every kind.
        let is_for_sale = land.stables().is_some();
        let pick = if is_for_sale { i } else { i + tile.0 as usize };
        let mut horse = commands.spawn((
            DespawnOnExit(Scene::World),
            Interactable::Horse,
            Actor::bundle(art.horses[pick % art.horses.len()].clone()),
            standing_at(x, y),
        ));
        horse.with_child(shadow(&art, 30.0));
        // Those that are for sale are tied to a post.
        if !is_for_sale {
            horse.insert(Stroller::around(Vec2::new(x, y)));
        }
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

fn interact(
    mut commands: Commands,
    controls: Controls,
    art: Res<Art>,
    land: Res<Land>,
    mut player: Single<(&Player, &mut Transform), Without<Interactable>>,
    mut things: Query<(Entity, &Interactable, &GlobalTransform, Option<&mut Sprite>)>,
    foes: Query<(&Foe, &Transform), Without<Player>>,
    mut session: ResMut<Session>,
    mut prompt: ResMut<Prompt>,
    mut menu: ResMut<Menu>,
    mut toasts: ResMut<Toasts>,
    mut picked: ResMut<Picked>,
    mut journey: ResMut<Journey>,
    mut trouble: ResMut<Trouble>,
) {
    let (player, place) = &mut *player;
    let hero = place.translation.truncate();
    let nearest = things
        .iter_mut()
        .map(|(entity, thing, place, sprite)| {
            let distance = place.translation().truncate().distance(hero);
            (distance, entity, *thing, sprite)
        })
        .filter(|(distance, _, thing, _)| match (session.aboard(), thing) {
            (None, Interactable::Boat(_)) => *distance < GANGWAY,
            // Nobody gets off in the middle of a gallop.
            (None, Interactable::Steed(_)) if player.course() != Vec2::ZERO => false,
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
                Interactable::Rest(_) => 4,
                // Getting off comes after everything that can be done from above.
                Interactable::Steed(_) if session.is_riding() => 3,
                Interactable::Resident(_)
                | Interactable::Guard(_)
                | Interactable::Horse
                | Interactable::Pet(_)
                | Interactable::Signpost(_)
                | Interactable::Wayfarer(..) => 2,
                Interactable::Surrender(_) => 1,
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
    let is_locked = match thing {
        Interactable::Door(Portal {
            to: AreaId::Interior(building),
            ..
        }) => session.is_locked(building),
        _ => false,
    };
    let can_pick = session.hero.knows(SkillId::Lockpicking);
    let offer = match thing {
        Interactable::Person(person) => {
            let person = person.info();
            format!("Talk to {}, {}", person.name, person.role)
        }
        Interactable::Sleeper(person) => {
            let person = person.info();
            format!("Look at {}, {}", person.name, person.role)
        }
        Interactable::Rest(Bedding::Fire) => "Rest by the fire".into(),
        Interactable::Rest(Bedding::Hay) => "Sleep in the hay".into(),
        Interactable::Rest(_) => "Lie down".into(),
        Interactable::Chest(_) => "Open chest".into(),
        Interactable::Strongbox(_) if can_pick => "Pick the lock".into(),
        Interactable::Strongbox(_) => "Look at the strongbox".into(),
        Interactable::Shrine(_) => "Pray at the altar".into(),
        Interactable::Boat(_) if session.aboard().is_some() => "Go ashore".into(),
        Interactable::Boat(_) => "Get into the boat".into(),
        Interactable::Door(portal) => match (session.area, portal.to) {
            (AreaId::Outdoors, to @ (AreaId::City(_) | AreaId::Cave(_))) => {
                format!("Enter {}", to.name())
            }
            (AreaId::Interior(_), _) => "Leave".into(),
            // Others find out when they try.
            (_, to) if is_locked && can_pick => format!("Pick the lock of the {}", to.name()),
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
        Interactable::Resident(_) | Interactable::Guard(_) => "Talk".into(),
        Interactable::Wayfarer(who, ..) => format!("Talk: {}", who.label()),
        Interactable::Wounded => "Bend down".into(),
        Interactable::Unconscious(person) => {
            let person = person.info();
            format!("Look at {}, {}", person.name, person.role)
        }
        Interactable::Surrender(_) => "Lower your weapon".into(),
        Interactable::Cell => "Look at the lock".into(),
        Interactable::Seller(trade, _) => {
            format!("Talk to the {}", trade.title().to_lowercase())
        }
        Interactable::Nook(_) => "Look into the niche".into(),
        Interactable::Pet(pet) => format!("Stroke the {}", pet.name()),
        Interactable::FrostBloom(_) => "Pick frost bloom".into(),
        Interactable::AppleTree(_) => "Pick apples".into(),
        Interactable::Signpost(_) => "Read the signpost".into(),
        Interactable::Horse if session.hero.apples > 0 => "Give the horse an apple".into(),
        Interactable::Horse => "Stroke the horse".into(),
        Interactable::Steed(_) if session.is_riding() => "Get off the horse".into(),
        Interactable::Steed(breed) => format!("Get on the {}", breed.name().to_lowercase()),
        Interactable::Groom => "Talk to the groom".into(),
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
        Interactable::Sleeper(person) => menu.open(Page::Asleep(person)),
        Interactable::Door(_) if is_locked && !can_pick => {
            toasts.push("The door is locked. You knock, and nothing stirs");
        }
        Interactable::Door(portal) => {
            if let Some(place) = portal.to.place().filter(|_| is_locked) {
                trouble.crimes.push((Crime::BreakingIn, place));
            }
            journey.begin(portal);
        }
        Interactable::Unconscious(person) => menu.open(Page::Unconscious(person)),
        Interactable::Surrender(city) => menu.open(Page::Arrest(city)),
        Interactable::Cell => menu.open(Page::Cell),
        Interactable::Guard(pick) => {
            toasts.push(format!("Guard: \"{}\"", small_talk(pick)));
        }
        Interactable::Boat(harbour) => {
            if session.aboard().is_some() {
                session.go_ashore(&land);
            } else if session.board(harbour) {
                toasts.push("You push off. Step ashore wherever there is land");
            }
            let (x, y) = session.position;
            place.translation = standing_at(x, y).translation;
        }
        Interactable::Steed(_) => {
            if !session.dismount() && session.mount() {
                let (x, y) = session.position;
                place.translation = standing_at(x, y).translation;
            }
        }
        Interactable::Groom => {
            if let Some(stables) = land.stables() {
                menu.open(Page::Stables(stables.post));
            }
        }
        Interactable::Signpost(tile) => {
            if let Some(signpost) = land.signpost(tile) {
                menu.open(Page::Signpost(signpost.clone()));
            }
        }
        Interactable::Rest(bedding) => {
            let is_near = |at: &Transform| at.translation.truncate().distance(hero) < TOO_CLOSE;
            if foes.iter().any(|(foe, at)| foe.alert || is_near(at)) {
                toasts.push("Something is moving out there. You stay awake");
            } else {
                menu.open(Page::Rest(bedding));
            }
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
        Interactable::Wayfarer(who, pick, goal) => {
            if let Some(region) = land.region(tile_at(hero.x, hero.y)) {
                // Whoever asks again some time later hears something else.
                let pick = pick + (session.clock / ATTENTION) as usize;
                match who {
                    Wayfarer::Pedlar => menu.open(Page::Pedlar(region, pick)),
                    _ => {
                        let line = session.chat(who, region, goal, pick);
                        toasts.push(format!("{}: \"{line}\"", who.label()));
                    }
                }
            }
        }
        Interactable::Wounded => menu.open(Page::Wounded),
        Interactable::Seller(trade, pick) => {
            // Something else every hour.
            let cries = trade.cries();
            let cry = cries[(pick + session.hour() as usize) % cries.len()];
            toasts.push(format!("{}: \"{cry}\"", trade.title()));
        }
        Interactable::Nook(number) => {
            let Some(city) = session.area.place() else {
                return;
            };
            let nooks = nooks(city);
            if let Some(nook) = nooks.get(number) {
                toasts.push(nook.sight);
            }
            if let Some(gift) = session.empty_nook(city, number) {
                toasts.found(gift);
                toasts.push(format!(
                    "Hidden corners of {}: {} of {}",
                    city.info().name,
                    session.nooks_found(city),
                    nooks.len()
                ));
            }
        }
        Interactable::Pet(pet) => {
            commands.entity(entity).with_child(heart(&art, 20.0));
            toasts.push(pet.thanks());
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
                trouble.crimes.push((Crime::Strongbox, place));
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
            commands.entity(entity).with_child(heart(&art, 38.0));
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

/// Begins that far above the ground.
fn heart(art: &Art, height: f32) -> impl Bundle {
    (
        Heart(HEART_LASTS),
        Sprite::from_image(art.heart.clone()),
        Transform::from_xyz(0.0, height, 1.0),
    )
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

pub fn stroll(
    time: Res<Time>,
    land: Res<Land>,
    player: Single<&Transform, With<Player>>,
    mut dice: ResMut<Dice>,
    mut strollers: Query<
        (&mut Stroller, &mut Actor, &mut Transform),
        (Without<Player>, Without<Commute>),
    >,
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
