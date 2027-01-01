//! Villagers, chests, flowers and everything else the hero can walk up to and use.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberfall_core::hero::BLESSING_POINTS;
use emberfall_core::people::PersonId;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::quest::Deed;
use emberfall_core::world::{distance, tile_at, tile_centre};

use crate::actor::{Actor, shadow, standing_at};
use crate::art::Art;
use crate::controls::{Control, Controls};
use crate::hud::Toasts;
use crate::light::Light;
use crate::menu::{Menu, Page};
use crate::player::Player;
use crate::terrain::Picked;
use crate::{Play, Scene, Session};

const ARMS_LENGTH: f32 = 26.0;
const BLOOM_HEALS: f32 = 8.0;
const DISCOVERY_XP: u32 = 10;

#[derive(Component, Clone, Copy)]
pub enum Interactable {
    Person(PersonId),
    Chest(PlaceId),
    FrostBloom((i32, i32)),
    Shrine(PlaceId),
}

/// What pressing the interaction key would do right now.
#[derive(Resource, Default)]
pub struct Prompt(pub Option<String>);

/// The mark above a villager that has a quest to give or to end.
#[derive(Component)]
struct QuestMark(PersonId);

pub fn plugin(app: &mut App) {
    app.init_resource::<Prompt>()
        .add_systems(OnEnter(Scene::World), settle)
        .add_systems(Update, (interact, discover).chain().in_set(Play::Act))
        .add_systems(Update, mark_quests.in_set(Play::Present));
}

fn settle(mut commands: Commands, art: Res<Art>, session: Res<Session>) {
    for person in PersonId::ALL {
        let (x, y) = tile_centre(person.tile());
        commands
            .spawn((
                DespawnOnExit(Scene::World),
                Interactable::Person(person),
                Actor::bundle(art.people[&person].clone()),
                standing_at(x, y),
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
    for place in PlaceId::ALL {
        if place.treasure().is_none() {
            continue;
        }
        let (x, y) = tile_centre(place.chest_tile());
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
}

fn interact(
    mut commands: Commands,
    controls: Controls,
    art: Res<Art>,
    player: Single<&Transform, With<Player>>,
    mut things: Query<(Entity, &Interactable, &GlobalTransform, &mut Sprite)>,
    mut session: ResMut<Session>,
    mut prompt: ResMut<Prompt>,
    mut menu: ResMut<Menu>,
    mut toasts: ResMut<Toasts>,
    mut picked: ResMut<Picked>,
) {
    let hero = player.translation.truncate();
    let nearest = things
        .iter_mut()
        .map(|(entity, thing, place, sprite)| {
            let distance = place.translation().truncate().distance(hero);
            (distance, entity, *thing, sprite)
        })
        .filter(|(distance, ..)| *distance < ARMS_LENGTH)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, entity, thing, mut sprite)) = nearest else {
        prompt.0 = None;
        return;
    };
    let offer = match thing {
        Interactable::Person(person) => {
            let person = person.info();
            format!("Talk to {}, {}", person.name, person.role)
        }
        Interactable::Chest(_) => "Open chest".into(),
        Interactable::Shrine(_) => "Pray at the altar".into(),
        Interactable::FrostBloom(_) => "Pick frost bloom".into(),
    };
    prompt.0 = Some(format!("[{}]  {offer}", controls.label(Control::Interact)));
    if !controls.just_pressed(Control::Interact) {
        return;
    }
    match thing {
        Interactable::Person(person) => menu.open(Page::Talk(person)),
        Interactable::Chest(place) => {
            sprite.image = art.open_chest.clone();
            commands.entity(entity).remove::<Interactable>();
            if let Some((treasure, ready)) = session.open_chest(place) {
                toasts.push(format!(
                    "Found {} gold, {} health and {} mana potions",
                    treasure.gold, treasure.health_potions, treasure.mana_potions
                ));
                if treasure.heirloom {
                    let heirloom = session.hero.class.heirloom().stats().name;
                    toasts.push(format!("Found a legendary weapon: {heirloom}"));
                }
                toasts.ready(&ready);
            }
        }
        Interactable::Shrine(place) => {
            sprite.image = art.spent_altar.clone();
            commands.entity(entity).remove::<(Interactable, Light)>();
            if let Some(attribute) = session.pray(place) {
                toasts.push(format!(
                    "The shrine blesses you: {} +{}",
                    attribute.label(),
                    attribute.step() * BLESSING_POINTS
                ));
            }
        }
        Interactable::FrostBloom(tile) => {
            commands.entity(entity).despawn();
            picked.0.insert(tile);
            session.hero.heal(BLOOM_HEALS);
            toasts.push("Picked a frost bloom. It soothes your wounds.");
            let ready = session.journal.record(Deed::Gathered);
            toasts.ready(&ready);
        }
    }
}

fn discover(mut session: ResMut<Session>, mut toasts: ResMut<Toasts>) {
    let tile = tile_at(session.position.0, session.position.1);
    for place in PlaceId::ALL {
        let info = place.info();
        if session.journal.is_discovered(place)
            || distance(info.tile, tile) > info.radius as f32 + 1.0
        {
            continue;
        }
        let ready = session.journal.record(Deed::Discovered(place));
        toasts.push(format!("Discovered: {}", info.name));
        if info.kind == PlaceKind::StandingStone {
            toasts.push("The stone whispers a name: Vharnoth...");
        }
        let levels = session.hero.gain_xp(DISCOVERY_XP);
        toasts.levels(levels, session.hero.level);
        toasts.ready(&ready);
    }
}

fn mark_quests(session: Res<Session>, mut marks: Query<(&QuestMark, &mut Text2d)>) {
    for (mark, mut text) in &mut marks {
        let symbol = if session.journal.ready_for(mark.0).next().is_some() {
            "?"
        } else if session.journal.offers_of(mark.0).next().is_some() {
            "!"
        } else {
            ""
        };
        if text.0 != symbol {
            text.0 = symbol.into();
        }
    }
}
