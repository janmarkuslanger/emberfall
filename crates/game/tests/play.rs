//! Plays the real game without a window, through the keyboard and mouse only.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input::{ButtonState, InputPlugin};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use emberfall::{
    Casualty, Control, EmberfallPlugin, Fate, Foe, Guard, Hunted, Menu, Page, Player, Robber,
    Saves, Scene, Session, Slot, Strike, Walker,
};
use emberfall_core::adventure::Adventure;
use emberfall_core::daytime::{Bedding, Daytime, HOUR};
use emberfall_core::foe::FoeKind;
use emberfall_core::hero::Class;
use emberfall_core::horse::Breed;
use emberfall_core::law::Crime;
use emberfall_core::noise::Rng;
use emberfall_core::people::PersonId;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::quest::{Deed, Goal, QuestId, QuestState, Source, Spot, Task};
use emberfall_core::remains::Trophy;
use emberfall_core::skill::SkillId;
use emberfall_core::theft::{Pocket, STRONGBOXES};
use emberfall_core::wayfarer::{Encounter, Wayfarer};
use emberfall_core::weapon::WeaponId;
use emberfall_core::world::distance;
use emberfall_core::world::{
    AreaId, AreaMap, BuildingId, CHUNK, Ground, Harbour, PropKind, Stables, Stall, nearest_village,
    refuge, settlement_area, settlement_centre, tile_centre, wayside,
};

struct Game {
    app: App,
    saves: Saves,
}

impl Game {
    fn start(name: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("emberfall-play-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        Self::start_with(Saves::at(directory))
    }

    fn start_with(saves: Saves) -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            StatesPlugin,
            AssetPlugin::default(),
            InputPlugin,
        ))
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )))
        .insert_resource(saves.clone())
        .add_plugins(EmberfallPlugin);
        let mut game = Self { app, saves };
        game.wait(2);
        game
    }

    fn wait(&mut self, frames: u32) {
        (0..frames).for_each(|_| self.app.update());
    }

    fn key(&mut self, key_code: KeyCode, state: ButtonState) {
        self.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        self.wait(1);
    }

    fn press(&mut self, key_code: KeyCode) {
        self.key(key_code, ButtonState::Pressed);
        self.key(key_code, ButtonState::Released);
        // Scene changes take effect in the following frames.
        self.wait(2);
    }

    fn type_text(&mut self, text: &str) {
        for letter in text.chars() {
            self.app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::F35,
                logical_key: Key::Character(letter.to_string().into()),
                state: ButtonState::Pressed,
                text: Some(letter.to_string().into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            self.wait(1);
        }
    }

    fn mouse(&mut self, state: ButtonState) {
        self.app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window: Entity::PLACEHOLDER,
        });
        self.wait(1);
    }

    /// Creates the default hero, a swordsman, and enters the world after the prologue.
    fn begin(&mut self) {
        self.begin_as(Class::Swordsman);
    }

    fn begin_as(&mut self, class: Class) {
        self.create(class);
        // Nobody is to call out to the hero in the middle of a test, or to rob them.
        let world = self.app.world_mut();
        world.resource_mut::<Session>().skip_prologue();
        world.resource_mut::<Fate>().is_kind = true;
    }

    fn create(&mut self, class: Class) {
        assert_eq!(self.page(), Some(Page::Title));
        // The title lists the slots; move down to the first empty one.
        let slot = Slot::ALL
            .into_iter()
            .position(|slot| self.saves.read(slot).unwrap().is_none())
            .expect("an empty slot");
        (0..slot).for_each(|_| self.press(KeyCode::ArrowDown));
        self.press(KeyCode::Enter);
        assert_eq!(self.page(), Some(Page::Create(Slot::ALL[slot])));
        self.type_text("Liv");
        // Gender, race, class: each press moves on to the next class.
        self.press(KeyCode::ArrowDown);
        self.press(KeyCode::ArrowDown);
        let classes = Class::ALL.iter().cycle();
        let presses = classes
            .skip_while(|c| **c != Class::Swordsman)
            .position(|c| *c == class);
        (0..presses.unwrap()).for_each(|_| self.press(KeyCode::Enter));
        // On to the next row: begin.
        self.press(KeyCode::ArrowDown);
        self.press(KeyCode::Enter);
        assert_eq!(self.scene(), Scene::Awakening);
        self.hear_the_story();
        assert_eq!(self.scene(), Scene::World);
        assert_eq!(self.session().hero.class, class);
        assert_eq!(self.session().hero.name, "Liv");
        assert_eq!(self.page(), None);
    }

    /// Waits until the hero has come back from the dead, in larger steps than usual.
    fn hear_the_story(&mut self) {
        let step = |game: &mut Self, milliseconds| {
            let step = Duration::from_millis(milliseconds);
            let strategy = TimeUpdateStrategy::ManualDuration(step);
            game.app.world_mut().insert_resource(strategy);
        };
        step(self, 200);
        for _ in 0..200 {
            self.wait(1);
            if self.scene() != Scene::Awakening {
                break;
            }
        }
        step(self, 16);
        self.wait(3);
    }

    fn page(&self) -> Option<Page> {
        self.app.world().resource::<Menu>().page().cloned()
    }

    fn scene(&self) -> Scene {
        *self.app.world().resource::<State<Scene>>().get()
    }

    fn session(&self) -> &Session {
        self.app.world().resource::<Session>()
    }

    fn hero_position(&mut self) -> Vec3 {
        let world = self.app.world_mut();
        let mut players = world.query_filtered::<&Transform, With<Player>>();
        players.single(world).unwrap().translation
    }

    fn teleport(&mut self, (x, y): (f32, f32)) {
        let world = self.app.world_mut();
        let mut players = world.query_filtered::<&mut Transform, With<Player>>();
        let mut transform = players.single_mut(world).unwrap();
        transform.translation.x = x;
        transform.translation.y = y;
        self.wait(2);
    }

    /// Stands at the door to an area and walks through it.
    fn pass_door_to(&mut self, area: AreaId) {
        let session = self.session();
        let here = map_of(session.seed, session.area);
        let door = here.portals().iter().find(|portal| portal.to == area);
        let door = door.expect("a door to that area");
        self.teleport(tile_centre(door.tile));
        self.press(KeyCode::KeyE);
        self.wait(30);
        assert_eq!(self.scene(), Scene::World);
        assert_eq!(self.session().area, area);
        let position = self.hero_position().truncate();
        let arrival = Vec2::from(tile_centre(door.arrival));
        assert!(position.distance(arrival) < 2.0, "came out elsewhere");
    }

    /// Puts a wolf right in front of the hero, who faces south, and fights until it is dead.
    fn slay_wolf(&mut self) {
        let at = self.hero_position() - Vec3::Y * 14.0;
        let wolf = Foe::new(FoeKind::Wolf, at.truncate(), 1.0);
        let wolf = self
            .app
            .world_mut()
            .spawn((wolf, Transform::from_translation(at)))
            .id();
        self.mouse(ButtonState::Pressed);
        for _ in 0..600 {
            self.wait(1);
            if self.app.world().get_entity(wolf).is_err() {
                self.mouse(ButtonState::Released);
                return;
            }
        }
        panic!("the wolf survived ten seconds of fighting");
    }
}

#[test]
fn a_quest_can_be_played_from_offer_to_reward_and_survives_a_reload() {
    let mut game = Game::start("quest");
    game.begin();

    let (x, y) = tile_centre(PersonId::Maren.tile());
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Talk(PersonId::Maren)));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Offer(QuestId::WolvesAtTheGate, 0)));
    finish_reading(&mut game);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().tracked, Some(QuestId::WolvesAtTheGate));

    (0..5).for_each(|_| game.slay_wolf());
    let waiting = game.session().journal.matters_for(PersonId::Maren);
    assert_eq!(waiting, [(QuestId::WolvesAtTheGate, 0)]);

    let gold = game.session().hero.gold;
    game.press(KeyCode::KeyE);
    game.press(KeyCode::Enter);
    while matches!(game.page(), Some(Page::Said(..))) {
        game.press(KeyCode::Enter);
    }
    assert_eq!(game.page(), Some(Page::Reward(QuestId::WolvesAtTheGate)));
    assert_eq!(game.session().hero.gold, gold + 50);
    game.press(KeyCode::Escape);

    game.press(KeyCode::KeyP);
    let saved = game.saves.read(Slot::ALL[0]).unwrap().expect("a save file");
    assert_eq!(
        saved.journal.state(QuestId::WolvesAtTheGate),
        Some(QuestState::Done)
    );

    // Pause, then "Load the last save", the third row.
    game.press(KeyCode::Escape);
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::Enter);
    game.wait(3);
    assert_eq!(game.scene(), Scene::World);
    assert_eq!(game.session().hero.gold, saved.hero.gold);
    assert_eq!(game.session().journal, saved.journal);
    let position = game.hero_position();
    assert!(position.truncate().distance(saved.position.into()) < 1.0);
}

#[test]
fn the_first_quest_finds_the_hero_and_ends_with_the_way_to_the_next() {
    let quest = QuestId::TheNightItFlewOver;
    let mut game = Game::start("prologue");
    game.create(Class::Swordsman);
    // Maren calls out without being asked.
    game.wait(90);
    assert_eq!(game.page(), Some(Page::Offer(quest, 0)));
    finish_reading(&mut game);
    assert_eq!(game.session().journal.stage(quest), Some(0));

    travel_to(&mut game, goal_of(PersonId::Tomas));
    talk_to(&mut game, PersonId::Tomas);
    let (_, task) = game.session().journal.open_tasks(quest).next().unwrap();
    let Task::Search(search) = *task else {
        panic!("something to examine")
    };
    travel_to(&mut game, task.goal().unwrap());
    examine(&mut game, search.spot);
    assert_eq!(game.session().journal.stage(quest), Some(2));

    // One of the orcs has stayed behind and comes by himself.
    game.wait(5);
    let world = game.app.world_mut();
    let mut foes = world.query::<&Foe>();
    let orcs = foes
        .iter(world)
        .filter(|foe| foe.kind == FoeKind::Orc)
        .count();
    assert_eq!(orcs, 1);
    travel_to(&mut game, task.goal().unwrap());
    assert_eq!(game.session().journal.stage(quest), Some(3));

    travel_to(&mut game, goal_of(PersonId::Maren));
    talk_to(&mut game, PersonId::Maren);
    assert!(game.session().journal.is_done(quest));
    assert!(game.session().journal.next_chapter().is_some());
}

fn goal_of(person: PersonId) -> Goal {
    Goal {
        place: person.info().home,
        area: person.area(),
        tile: person.tile(),
    }
}

#[test]
fn settings_work_at_once_and_after_a_restart() {
    let mut game = Game::start("settings");
    let choose_first = |game: &mut Game| {
        // The title ends with "Settings" and "Quit".
        (0..2).for_each(|_| game.press(KeyCode::ArrowUp));
        game.press(KeyCode::Enter);
        assert_eq!(game.page(), Some(Page::Settings));
    };
    choose_first(&mut game);
    let file = |game: &Game| {
        let text = std::fs::read_to_string(game.saves.directory().join("settings.json"));
        serde_json::from_str::<serde_json::Value>(&text.unwrap()).unwrap()
    };
    game.press(KeyCode::Enter);
    assert_eq!(file(&game)["music"], 5);
    let mut again = Game::start_with(game.saves.clone());
    choose_first(&mut again);
    again.press(KeyCode::Enter);
    assert_eq!(file(&again)["music"], 0, "one step on from what was saved");
}

#[test]
fn the_small_map_can_be_put_away_for_good() {
    let mut game = Game::start("minimap");
    game.begin();
    let is_shown = |game: &Game| {
        let text = std::fs::read_to_string(game.saves.directory().join("settings.json"));
        let file: serde_json::Value = serde_json::from_str(&text.unwrap()).unwrap();
        file["minimap"].as_bool().unwrap()
    };
    game.press(KeyCode::KeyN);
    assert!(!is_shown(&game));
    let mut again = Game::start_with(game.saves.clone());
    again.begin();
    again.press(KeyCode::KeyN);
    assert!(is_shown(&again), "one step on from what was saved");
}

#[test]
fn the_world_stands_still_while_a_menu_is_open() {
    let mut game = Game::start("pause");
    game.begin();
    game.press(KeyCode::KeyI);
    assert_eq!(game.page(), Some(Page::Pack));
    let (clock, before) = (game.session().clock, game.hero_position());
    game.key(KeyCode::KeyS, ButtonState::Pressed);
    game.wait(30);
    assert_eq!(game.session().clock, clock);
    assert_eq!(game.hero_position(), before);
    game.press(KeyCode::KeyI);
    game.wait(30);
    assert!(game.hero_position().y < before.y);
}

/// Goes on at another hour of the day, in the same place.
fn skip_to_hour(game: &mut Game, hour: f32) {
    let world = game.app.world_mut();
    world.resource_mut::<Session>().clock = hour * HOUR;
    world.resource_mut::<NextState<Scene>>().set(Scene::Loading);
    game.wait(5);
}

#[test]
fn people_go_to_bed_by_night_and_get_up_in_the_morning() {
    let person = PersonId::Maren;
    let mut game = Game::start("bedtime");
    game.begin();
    let (asleep_from, awake_from) = person.sleep().unwrap();
    let (x, y) = tile_centre(person.tile());
    // Shortly before bedtime she is where she always is.
    skip_to_hour(&mut game, asleep_from as f32 - 0.02);
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Talk(person)));
    game.press(KeyCode::Escape);
    // She takes her time to get home, but then she is gone.
    game.wait(1500);
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), None);

    let (area, bed) = person.sleeps_at().expect("a bed");
    assert_ne!(area, AreaId::Outdoors);
    let goal = Goal {
        area,
        tile: bed,
        place: person.info().home,
    };
    travel_to(&mut game, goal);
    skip_to_hour(&mut game, awake_from as f32 - 0.02);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Asleep(person)));
    game.press(KeyCode::Escape);
    // She gets up, and walks out of her own house.
    game.wait(700);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), None);
    game.pass_door_to(AreaId::Outdoors);
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Talk(person)));
}

#[test]
fn doors_are_locked_by_night_unless_one_can_pick_them() {
    let mut game = Game::start("doors");
    game.begin();
    let home = BuildingId::find(PlaceId::Hearthvale, PropKind::House).unwrap();
    let home = AreaId::Interior(home);
    skip_to_hour(&mut game, 23.0);
    game.teleport(tile_centre(home.doorstep()));
    game.press(KeyCode::KeyE);
    game.wait(30);
    assert_eq!(game.session().area, AreaId::Outdoors);
    let mut session = game.app.world_mut().resource_mut::<Session>();
    session.hero.skills.insert(SkillId::Lockpicking, 1);
    game.pass_door_to(home);
    // Nobody is locked in.
    game.pass_door_to(AreaId::Outdoors);
}

#[test]
fn a_bed_at_the_inn_brings_the_morning() {
    let mut game = Game::start("inn");
    game.begin();
    travel_to(&mut game, goal_of(PersonId::Hedda));
    skip_to_hour(&mut game, 23.0);
    let mut session = game.app.world_mut().resource_mut::<Session>();
    (session.hero.gold, session.hero.health) = (100, 1.0);
    game.app
        .world_mut()
        .resource_mut::<Menu>()
        .open(Page::Rest(Bedding::Inn));
    game.wait(2);
    game.press(KeyCode::Enter);
    game.wait(5);
    assert_eq!((game.scene(), game.page()), (Scene::World, None));
    let hour = game.session().hour();
    assert!((6.0..6.1).contains(&hour), "{hour}");
    let hero = &game.session().hero;
    assert!(hero.gold < 100 && hero.health > hero.max_health() * 0.9);
}

#[test]
fn nobody_sleeps_by_a_fire_with_a_wolf_around() {
    let mut game = Game::start("fire");
    game.begin();
    // Roads leave no room for a fire in some villages.
    let map = map_of(game.session().seed, AreaId::Outdoors);
    let settled = PlaceId::ALL.into_iter().filter(|place| {
        let kind = place.info().kind;
        matches!(kind, PlaceKind::Village | PlaceKind::Hamlet)
    });
    let (x, y) = settled
        .flat_map(|place| {
            let (x, y) = place.info().tile;
            let chunk = (x / CHUNK, y / CHUNK);
            let around = (-1..=1).flat_map(move |dx| (-1..=1).map(move |dy| (dx, dy)));
            around.map(move |(dx, dy)| (chunk.0 + dx, chunk.1 + dy))
        })
        .flat_map(|chunk| map.props_in_chunk(chunk))
        .find(|prop| prop.kind == PropKind::Campfire)
        .expect("a fire")
        .tile;
    let fire = tile_centre((x, y - 1));
    game.teleport(fire);
    let at = Vec2::from(fire) - Vec2::Y * 60.0;
    let wolf = Foe::new(FoeKind::Wolf, at, 1.0);
    let place = Transform::from_translation(at.extend(0.0));
    let wolf = game.app.world_mut().spawn((wolf, place)).id();
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), None);
    game.app.world_mut().despawn(wolf);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Rest(Bedding::Fire)));
}

#[test]
fn a_fallen_hero_wakes_up_in_a_village() {
    let mut game = Game::start("death");
    game.begin();
    game.app.world_mut().resource_mut::<Session>().hero.health = 1.0;
    let camp = PlaceId::AshhandCamp.info().tile;
    game.teleport(tile_centre((camp.0, camp.1 + 1)));
    for _ in 0..900 {
        game.wait(1);
        if game.page() == Some(Page::Dead) {
            break;
        }
    }
    assert_eq!(game.page(), Some(Page::Dead));
    game.press(KeyCode::Escape);
    assert_eq!(game.page(), Some(Page::Dead), "death cannot be dismissed");
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert!(!game.session().hero.is_dead());
    let (area, (x, y)) = refuge(nearest_village(tile_centre(camp)));
    assert_eq!(game.session().area, area);
    assert!(game.hero_position().truncate().distance(Vec2::new(x, y)) < 5.0);
}

#[test]
fn a_mage_hits_the_nearest_foe_without_aiming() {
    slay_a_wolf_without_aiming("mage", Class::Mage);
}

#[test]
fn an_archer_hits_the_nearest_foe_without_aiming() {
    slay_a_wolf_without_aiming("archer", Class::Archer);
}

fn slay_a_wolf_without_aiming(name: &str, class: Class) {
    let mut game = Game::start(name);
    game.begin_as(class);
    let den = PlaceId::WolfDen.info().tile;
    game.teleport(tile_centre((den.0, den.1 - 3)));
    let xp = game.session().hero.xp;
    // This is about aiming, not about surviving a pack while standing still.
    game.app
        .world_mut()
        .resource_mut::<Session>()
        .hero
        .attributes
        .health = 1000;
    game.app.world_mut().resource_mut::<Session>().hero.health = 1000.0;
    // Only the attack key: no mouse and no walking, so nothing else could direct the shot.
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    let mut targeted = false;
    for _ in 0..400 {
        game.wait(1);
        let world = game.app.world_mut();
        let player = world.query::<&Player>().single(world).unwrap();
        targeted |= player.target().is_some();
        if game.session().hero.xp > xp + 10 {
            break;
        }
    }
    assert!(targeted, "no wolf was targeted");
    assert!(game.session().hero.xp > xp + 10, "no wolf was slain");
}

#[test]
fn mana_returns_while_walking_around() {
    let mut game = Game::start("mana");
    game.begin_as(Class::Mage);
    game.app.world_mut().resource_mut::<Session>().hero.mana = 0.0;
    game.wait(120);
    assert!(game.session().hero.mana > 10.0);
}

#[test]
fn shrines_and_trainers_make_the_hero_stronger() {
    let mut game = Game::start("growth");
    game.begin();
    let before = game.session().hero.attributes;
    let (x, y) = tile_centre(PlaceId::ShrineOfMight.altar_tile());
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    assert_eq!(game.session().hero.attributes.strength, before.strength + 2);
    game.press(KeyCode::KeyE);
    assert_eq!(
        game.session().hero.attributes.strength,
        before.strength + 2,
        "a shrine gives only once"
    );

    game.app.world_mut().resource_mut::<Session>().hero.gold = 100;
    let (x, y) = tile_centre(PersonId::Aurel.tile());
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    game.press(KeyCode::Enter);
    assert_eq!(game.session().hero.attributes.spirit, before.spirit + 1);
    assert_eq!(game.session().hero.gold, 20);
}

#[test]
fn a_changed_key_works_at_once_and_after_a_restart() {
    fn is_dashing(game: &mut Game, key: KeyCode) -> bool {
        game.key(key, ButtonState::Pressed);
        let world = game.app.world_mut();
        let dashing = world.query::<&Player>().single(world).unwrap().is_dashing();
        game.key(key, ButtonState::Released);
        // Long enough for the next dash.
        game.wait(70);
        dashing
    }

    let mut game = Game::start("keys");
    game.begin();
    assert!(is_dashing(&mut game, KeyCode::ShiftLeft));
    assert!(!is_dashing(&mut game, KeyCode::KeyG));

    game.press(KeyCode::Escape);
    (0..4).for_each(|_| game.press(KeyCode::ArrowDown));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Settings));
    (0..5).for_each(|_| game.press(KeyCode::ArrowDown));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Keys));
    (0..5).for_each(|_| game.press(KeyCode::ArrowDown));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::PressKey(Control::Dash)));
    // Cancelling leads back to the list and not out of the menu.
    game.press(KeyCode::Escape);
    assert_eq!(game.page(), Some(Page::Keys));
    (0..5).for_each(|_| game.press(KeyCode::ArrowDown));
    game.press(KeyCode::Enter);
    game.press(KeyCode::KeyG);
    assert_eq!(game.page(), Some(Page::Keys));
    game.press(KeyCode::Escape);
    assert_eq!(game.page(), None);
    assert!(is_dashing(&mut game, KeyCode::KeyG));
    assert!(!is_dashing(&mut game, KeyCode::ShiftLeft));

    let mut again = Game::start_with(game.saves.clone());
    again.begin();
    assert!(is_dashing(&mut again, KeyCode::KeyG));
}

#[test]
fn the_hand_that_walks_can_also_use_the_menus() {
    let mut game = Game::start("walking-keys");
    // On the page where a hero gets a name, the same keys are letters.
    game.press(KeyCode::KeyE);
    assert!(matches!(game.page(), Some(Page::Create(_))));
    game.press(KeyCode::KeyS);
    game.press(KeyCode::KeyE);
    assert!(matches!(game.page(), Some(Page::Create(_))));
    game.press(KeyCode::Escape);

    let mut game = Game::start("walking-keys-pack");
    game.begin();
    let start = game.session().position;
    let potions = game.session().hero.health_potions;
    game.app.world_mut().resource_mut::<Session>().hero.health = 10.0;
    game.press(KeyCode::KeyI);
    assert_eq!(game.page(), Some(Page::Pack));
    // From the sword to the health potions beside it.
    game.press(KeyCode::KeyD);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Pack));
    assert_eq!(game.session().hero.health_potions, potions - 1);
    assert_eq!(game.session().position, start);
}

#[test]
fn a_skill_is_deepened_on_its_own_page() {
    let mut game = Game::start("skill-page");
    game.begin();
    {
        let hero = &mut game.app.world_mut().resource_mut::<Session>().hero;
        hero.skills.insert(SkillId::Haggling, 1);
        hero.skill_points = 1;
    }
    game.press(KeyCode::KeyK);
    // What the hero knows comes first. Looking at it costs nothing.
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Skill(SkillId::Haggling)));
    assert_eq!(game.session().hero.rank(SkillId::Haggling), 1);
    game.press(KeyCode::Enter);
    assert_eq!(game.session().hero.rank(SkillId::Haggling), 2);
    assert_eq!(game.session().hero.skill_points, 0);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Skills));
}

#[test]
fn apples_can_be_picked_once_and_given_to_a_horse() {
    let mut game = Game::start("apples");
    game.begin();
    let farm = PlaceId::GoldenfieldFarm.info().tile;
    let land = map_of(game.session().seed, AreaId::Outdoors);
    let chunks = (-2..=2).flat_map(|y| (-2..=2).map(move |x| (x, y)));
    let trees = chunks.flat_map(|(x, y)| {
        let chunk = ((farm.0).div_euclid(16) + x, (farm.1).div_euclid(16) + y);
        land.props_in_chunk(chunk).to_vec()
    });
    let tree = trees
        .filter(|prop| prop.kind == PropKind::AppleTree)
        .find(|prop| land.ground(prop.tile.0, prop.tile.1 - 1) != Ground::Water)
        .expect("an orchard")
        .tile;
    game.teleport(tile_centre((tree.0, tree.1 - 1)));
    game.press(KeyCode::KeyE);
    assert_eq!(game.session().hero.apples, 3);
    game.press(KeyCode::KeyE);
    assert_eq!(game.session().hero.apples, 3, "the tree is bare");

    let horse = land
        .horses()
        .iter()
        .copied()
        .min_by(|a, b| distance(*a, farm).total_cmp(&distance(*b, farm)))
        .unwrap();
    game.teleport(tile_centre((horse.0 + 1, horse.1)));
    for left in [2, 1, 0, 0] {
        game.press(KeyCode::KeyE);
        assert_eq!(game.session().hero.apples, left);
    }
}

#[test]
fn signposts_can_be_read_and_nobody_is_stuck_in_one() {
    let mut game = Game::start("signposts");
    game.begin();
    let land = map_of(game.session().seed, AreaId::Outdoors);
    let (x, y) = PlaceId::Aldermark.info().tile;
    let around = (-60..=60).flat_map(|dy| (-60..=60).map(move |dx| (x + dx, y + dy)));
    let signpost = around.filter_map(|tile| land.signpost(tile)).next();
    let signpost = signpost.expect("one at the gate").clone();
    let (x, y) = signpost.tile;
    game.teleport(tile_centre((x, y - 1)));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Signpost(signpost)));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);

    // It is solid, but may have been put up where somebody has saved.
    let post = Vec2::from(tile_centre((x, y)));
    game.key(KeyCode::KeyW, ButtonState::Pressed);
    game.wait(30);
    game.key(KeyCode::KeyW, ButtonState::Released);
    assert!(game.hero_position().y < post.y);
    game.teleport(post.into());
    let world = game.app.world_mut();
    world.resource_mut::<NextState<Scene>>().set(Scene::Loading);
    game.wait(5);
    let away = game.hero_position().truncate().distance(post);
    assert!((8.0..40.0).contains(&away), "{away} from it");
}

#[test]
fn a_boat_takes_the_hero_to_an_island_and_waits_there() {
    let mut game = Game::start("boat");
    game.begin();
    let quay = PlaceId::SaltmereQuay;
    let mooring = Harbour::of(quay).unwrap().mooring();
    game.teleport(tile_centre((mooring.0, mooring.1 + 1)));
    game.press(KeyCode::KeyE);
    assert_eq!(game.session().aboard(), Some(quay));
    assert_eq!(game.session().position, tile_centre(mooring));

    // Nothing but water: there is no getting out, and no walking on it either.
    let isle = PlaceId::HeronIsle.info().tile;
    let land = map_of(game.session().seed, AreaId::Outdoors);
    let steer = |game: &mut Game, key, is_there: &dyn Fn((f32, f32)) -> bool| {
        game.key(key, ButtonState::Pressed);
        for _ in 0..1500 {
            if is_there(game.session().position) {
                break;
            }
            game.wait(1);
        }
        game.key(key, ButtonState::Released);
        assert!(
            is_there(game.session().position),
            "{:?}",
            game.session().position
        );
    };
    let speed = game.session().hero.attributes.speed;
    steer(&mut game, KeyCode::KeyD, &|(x, _)| {
        x > tile_centre((mooring.0 + 20, 0)).0
    });
    assert_eq!(land.shore_near(game.session().position), None);
    game.press(KeyCode::KeyE);
    assert_eq!(game.session().aboard(), Some(quay));
    assert_eq!(game.session().hero.attributes.speed, speed);

    // The rest of the way to the waters west of the island, then eastwards until there is a beach.
    let floats = |x: &i32| {
        let (x, y) = tile_centre((*x, isle.1));
        land.floats(x, y)
    };
    let off_shore = (0..isle.0).rev().find(floats).expect("water") - 8;
    assert!(floats(&off_shore));
    game.teleport(tile_centre((off_shore, isle.1)));
    steer(&mut game, KeyCode::KeyD, &|at| {
        land.shore_near(at).is_some()
    });
    game.press(KeyCode::KeyE);
    assert_eq!(game.session().aboard(), None);
    let (x, y) = game.session().position;
    assert!(land.fits(x, y, 4.0));
    let (_, boat) = game
        .session()
        .boats()
        .find(|(place, _)| *place == quay)
        .unwrap();
    assert!(land.floats(boat.0, boat.1));
    assert!(Vec2::from(boat).distance(Vec2::new(x, y)) < 60.0);
    assert!(distance(isle, emberfall_core::world::tile_at(x, y)) < 40.0);

    // It is still there after a break, also in the middle of the water.
    game.press(KeyCode::KeyE);
    assert_eq!(game.session().aboard(), Some(quay));
    game.press(KeyCode::KeyP);
    let mut game = Game::start_with(game.saves.clone());
    game.press(KeyCode::Enter);
    game.press(KeyCode::Enter);
    game.wait(5);
    assert_eq!(game.scene(), Scene::World);
    assert_eq!(game.session().aboard(), Some(quay));
    assert!(Vec2::from(game.session().position).distance(boat.into()) < 4.0);
}

/// Brings the hero to the groom of a city at noon.
fn visit_stables(game: &mut Game, city: PlaceId) -> Stables {
    let area = AreaId::City(city);
    let land = map_of(game.session().seed, area);
    let stables = land.stables().expect("stables");
    let (x, y) = stables.groom;
    let tile = (x, y - 1);
    let place = city;
    travel_to(game, Goal { place, area, tile });
    skip_to_hour(game, 12.0);
    game.teleport(tile_centre(tile));
    stables
}

/// How far the hero gets to the north within a second, over the same ground every time.
fn run_north(game: &mut Game, from: (i32, i32)) -> f32 {
    game.teleport(tile_centre(from));
    let before = game.hero_position();
    game.key(KeyCode::KeyW, ButtonState::Pressed);
    game.wait(60);
    game.key(KeyCode::KeyW, ButtonState::Released);
    game.hero_position().y - before.y
}

#[test]
fn a_horse_can_be_bought_ridden_and_left_where_it_is() {
    let mut game = Game::start("horse");
    game.begin();
    let city = PlaceId::Saltmere;
    let Stables { post, .. } = visit_stables(&mut game, city);
    session_of(&mut game).hero.gold = 200;
    assert!(can_read(&mut game, "Talk to the groom"));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Stables(post)));
    let price = game.session().price_of_horse(Breed::Cob);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().hero.gold, 200 - price);
    let bought = Some((Breed::Cob, AreaId::City(city), tile_centre(post)));
    assert_eq!(game.session().horse(), bought);

    // It is closer than anything else, and carries the hero through the gate.
    game.teleport(tile_centre(post));
    assert!(can_read(&mut game, "Get on the brown cob"));
    game.press(KeyCode::KeyE);
    assert!(game.session().is_riding());
    game.pass_door_to(AreaId::Outdoors);
    assert!(game.session().is_riding());

    // Between trees, a horse has to look where it steps.
    let rider = game.session().adventure.clone();
    let is_slow = |ground| rider.riding_speed(ground) < rider.riding_speed(Ground::Grass);
    let (x, y) = open_country_on(&mut game, is_slow);
    let in_the_woods = run_north(&mut game, (x, y - 8));
    let (x, y) = open_country_on(&mut game, |ground| !is_slow(ground));
    let start = (x, y - 8);
    let ridden = run_north(&mut game, start);
    // Nobody swings a sword up there.
    game.press(KeyCode::KeyJ);
    assert!(can_read(&mut game, "Nobody fights from horseback"));
    assert!(can_read(&mut game, "Get off the horse"));
    game.press(KeyCode::KeyE);
    assert!(!game.session().is_riding());
    let left = game.session().horse();
    let walked = run_north(&mut game, start);
    assert!(walked > 30.0, "{walked}");
    assert!(
        ridden > 1.6 * walked,
        "{ridden} on horseback, {walked} on foot"
    );
    let between = 1.2 * walked..0.9 * ridden;
    assert!(
        between.contains(&in_the_woods),
        "{in_the_woods} in the woods"
    );
    assert_eq!(game.session().horse(), left, "it has not stayed there");

    // Neither does it go anywhere while nobody plays.
    game.press(KeyCode::KeyP);
    let mut game = Game::start_with(game.saves.clone());
    game.press(KeyCode::Enter);
    game.press(KeyCode::Enter);
    game.wait(5);
    assert_eq!(game.scene(), Scene::World);
    assert_eq!(game.session().horse(), left);
    game.teleport(left.unwrap().2);
    game.press(KeyCode::KeyE);
    assert!(game.session().is_riding());
    // The fastest way down is the one that helps in a fight.
    game.press(KeyCode::ShiftLeft);
    assert!(!game.session().is_riding());
}

#[test]
fn a_horse_waits_in_front_of_a_house_and_is_brought_to_any_stable() {
    let mut game = Game::start("groom");
    game.begin();
    let Stables { post, .. } = visit_stables(&mut game, PlaceId::Ironmoor);
    session_of(&mut game).hero.gold = 1000;
    assert!(session_of(&mut game).buy_horse(Breed::Palfrey, tile_centre(post)));
    game.teleport(tile_centre(post));
    game.press(KeyCode::KeyE);
    assert!(game.session().is_riding());
    let tavern = BuildingId::find(PlaceId::Ironmoor, PropKind::Tavern).expect("a tavern");
    game.pass_door_to(AreaId::Interior(tavern));
    assert!(!game.session().is_riding(), "on horseback in the taproom");
    let (_, area, at) = game.session().horse().unwrap();
    assert_eq!(area, AreaId::City(PlaceId::Ironmoor));
    let door = game.session().position;
    game.pass_door_to(area);
    assert_ne!(game.session().position, door);
    let hero = Vec2::from(game.session().position);
    assert!(hero.distance(at.into()) < 40.0, "it has gone for a walk");

    let Stables { post, .. } = visit_stables(&mut game, PlaceId::Frosthold);
    let gold = game.session().hero.gold;
    let price = game.session().price_of_fetching(tile_centre(post));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Stables(post)));
    // The last but one thing on the list.
    game.press(KeyCode::ArrowUp);
    game.press(KeyCode::ArrowUp);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().hero.gold, gold - price.unwrap());
    let here = AreaId::City(PlaceId::Frosthold);
    let fetched = Some((Breed::Palfrey, here, tile_centre(post)));
    assert_eq!(game.session().horse(), fetched);

    // By night, there is nobody to talk to.
    skip_to_hour(&mut game, 23.0);
    game.wait(2);
    assert!(!can_read(&mut game, "Talk to the groom"));
}

#[test]
fn a_permit_takes_the_hero_to_cities_they_have_entered_and_out_of_no_fight() {
    let mut game = Game::start("waylight");
    game.begin();
    let travel = |game: &mut Game| {
        game.press(KeyCode::KeyM);
        // The scale of the map comes first.
        game.press(KeyCode::ArrowDown);
        game.press(KeyCode::Enter);
    };
    // Without a permit, the map has nothing of the sort.
    travel(&mut game);
    assert_eq!(game.page(), None);

    for quest in [
        QuestId::TheOfficeOfWays,
        QuestId::BackForSupper,
        QuestId::PermitNumberOne,
    ] {
        let mut session = game.app.world_mut().resource_mut::<Session>();
        session.hero.level = 9;
        assert!(session.accept(quest));
        while !session.journal.is_done(quest) {
            skip_task(&mut session, quest, 0);
        }
    }
    // Nobody has been anywhere yet, so the only row leads back.
    travel(&mut game);
    assert_eq!(game.page(), Some(Page::Waylights));
    assert!(game.session().waylights().is_empty());
    game.press(KeyCode::Escape);

    let (city, village) = (PlaceId::Aldermark, game.session().area);
    game.pass_door_to(AreaId::City(city));
    game.pass_door_to(village);
    assert_eq!(game.session().waylights(), [city]);

    // A wolf that has seen the hero keeps them where they are.
    let at = game.hero_position().truncate() + Vec2::new(60.0, 0.0);
    let mut wolf = Foe::new(FoeKind::Wolf, at, 1.0);
    wolf.alert = true;
    let wolf = game.app.world_mut().spawn(wolf).id();
    travel(&mut game);
    game.press(KeyCode::Enter);
    game.wait(30);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().area, village);

    game.app.world_mut().despawn(wolf);
    travel(&mut game);
    game.press(KeyCode::Enter);
    game.wait(30);
    assert_eq!(game.scene(), Scene::World);
    assert_eq!((game.session().area, game.session().position), refuge(city));
    let position = game.hero_position().truncate();
    assert!(position.distance(Vec2::from(refuge(city).1)) < 2.0);
}

#[test]
fn every_hero_has_a_run_of_their_own() {
    let mut game = Game::start("heroes");
    let [first, second, ..] = Slot::ALL;
    let gold = |game: &Game, slot| game.saves.read(slot).unwrap().map(|saved| saved.hero.gold);
    let leave = |game: &mut Game| {
        game.press(KeyCode::Escape);
        // "Save and leave to title" is the last row.
        game.press(KeyCode::ArrowUp);
        game.press(KeyCode::Enter);
        assert_eq!(game.page(), Some(Page::Title));
    };

    game.begin_as(Class::Mage);
    game.app.world_mut().resource_mut::<Session>().hero.gold = 111;
    leave(&mut game);
    game.begin_as(Class::Archer);
    game.app.world_mut().resource_mut::<Session>().hero.gold = 222;
    leave(&mut game);
    assert_eq!(gold(&game, first), Some(111));
    assert_eq!(gold(&game, second), Some(222));

    // Continue with the first hero.
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Hero(first)));
    game.press(KeyCode::Enter);
    assert_eq!(game.scene(), Scene::World);
    assert_eq!(game.session().hero.class, Class::Mage);
    assert_eq!(game.session().hero.gold, 111);
    leave(&mut game);

    // Delete them: the second row, then confirm. The other hero stays.
    game.press(KeyCode::Enter);
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::ConfirmDelete(first)));
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Title));
    assert_eq!(gold(&game, first), None);
    assert_eq!(gold(&game, second), Some(222));

    // The title also leads there: "Delete a hero" is the third row from the bottom.
    for _ in 0..3 {
        game.press(KeyCode::ArrowUp);
    }
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::ChooseDelete));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::ConfirmDelete(second)));
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Title));
    assert_eq!(gold(&game, second), None);
}

#[test]
fn cities_and_their_buildings_can_be_entered_saved_in_and_left() {
    let mut game = Game::start("doors");
    game.begin();
    let city = AreaId::City(PlaceId::Aldermark);
    let tavern = BuildingId::find(PlaceId::Aldermark, PropKind::Tavern).unwrap();
    let tavern = AreaId::Interior(tavern);
    game.pass_door_to(city);
    game.pass_door_to(tavern);

    // The innkeeper lives in here, and the save remembers the room.
    // She stands behind the counter.
    let (x, y) = PersonId::Hedda.tile();
    game.teleport(tile_centre((x, y - 2)));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Talk(PersonId::Hedda)));
    game.press(KeyCode::Escape);
    game.press(KeyCode::KeyP);
    let saved = game.saves.read(Slot::ALL[0]).unwrap().expect("a save file");
    assert_eq!(saved.area, tavern);
    game.press(KeyCode::Escape);
    (0..2).for_each(|_| game.press(KeyCode::ArrowDown));
    game.press(KeyCode::Enter);
    game.wait(3);
    assert_eq!(game.session().area, tavern);

    game.pass_door_to(city);
    game.pass_door_to(AreaId::Outdoors);
}

/// Whether these words stand anywhere on the screen.
fn can_read(game: &mut Game, words: &str) -> bool {
    let world = game.app.world_mut();
    let is_there = |text: &str| text.contains(words);
    let mut texts = world.query::<&Text>();
    let mut in_the_world = world.query::<&Text2d>();
    texts.iter(world).any(|text| is_there(text))
        || in_the_world.iter(world).any(|text| is_there(text))
}

/// The first stall of a city where somebody without a name sells things, by its number.
fn open_stall(land: &AreaMap) -> (usize, Stall) {
    let stalls = land.stalls().iter().copied().enumerate();
    let mut strangers = stalls.filter(|(_, stall)| stall.keeper.is_none());
    strangers.next().expect("a stall")
}

#[test]
fn sellers_praise_their_wares_by_day_and_go_home_by_night() {
    let mut game = Game::start("market");
    game.begin();
    for city in [PlaceId::Aldermark, PlaceId::Qaresh, PlaceId::Greywater] {
        let land = map_of(game.session().seed, AreaId::City(city));
        let (number, stall) = open_stall(&land);
        let in_front = (stall.tile.0, stall.tile.1 - 1);
        travel_to(
            &mut game,
            Goal {
                place: city,
                area: AreaId::City(city),
                tile: in_front,
            },
        );
        skip_to_hour(&mut game, 12.0);
        game.teleport(tile_centre(in_front));
        game.wait(2);
        let offer = format!("Talk to the {}", stall.trade.title().to_lowercase());
        assert!(can_read(&mut game, &offer), "{city:?}: {offer}");
        // They shout without being asked, sooner or later.
        let mut is_heard = false;
        for _ in 0..40 {
            game.wait(10);
            let cries = land.stalls().iter().flat_map(|stall| stall.trade.cries());
            is_heard |= cries.into_iter().any(|cry| can_read(&mut game, cry));
        }
        assert!(is_heard, "{city:?} is silent");
        game.teleport(tile_centre(in_front));
        game.press(KeyCode::KeyE);
        game.wait(2);
        let answer = format!("{}: ", stall.trade.title());
        assert!(can_read(&mut game, &answer), "{city:?}: {answer}");

        let (_, closes) = stall.trade.hours(number);
        skip_to_hour(&mut game, closes as f32 + 0.5);
        game.teleport(tile_centre(in_front));
        game.wait(2);
        assert!(!can_read(&mut game, &offer), "{city:?}: {offer} by night");
    }
}

#[test]
fn hidden_corners_give_what_they_hold_once_even_after_a_reload() {
    let mut game = Game::start("nooks");
    game.begin();
    let city = PlaceId::Elarion;
    let area = AreaId::City(city);
    let land = map_of(game.session().seed, area);
    let (width, height) = land.size();
    let chunks = (0..=height / CHUNK).flat_map(|y| (0..=width / CHUNK).map(move |x| (x, y)));
    let mut nooks: Vec<_> = chunks
        .flat_map(|chunk| land.props_in_chunk(chunk))
        .filter_map(|prop| Some((land.nook_at(prop)?, prop.tile)))
        .collect();
    nooks.sort();
    assert_eq!(nooks.len(), 3);
    for (number, (x, y)) in nooks {
        travel_to(
            &mut game,
            Goal {
                place: city,
                area,
                tile: (x, y - 1),
            },
        );
        game.teleport(tile_centre((x, y - 1)));
        let of = |game: &Game| {
            let hero = &game.session().hero;
            (hero.gold, hero.health_potions, hero.mana_potions, hero.ore)
        };
        let before = of(&game);
        game.press(KeyCode::KeyE);
        let after = of(&game);
        assert_ne!(before, after, "nook {number} is empty");
        assert_eq!(game.session().nooks_found(city), number + 1);
        game.press(KeyCode::KeyE);
        assert_eq!(of(&game), after, "nook {number} gives twice");
    }
    game.press(KeyCode::KeyP);
    assert_eq!(saved(&game.saves).nooks_found(city), 3);
}

#[test]
fn people_go_about_their_business_by_day_and_few_of_them_by_night() {
    let mut game = Game::start("errands");
    game.begin();
    let city = PlaceId::Saltmere;
    let centre = Goal {
        place: city,
        area: AreaId::City(city),
        tile: settlement_centre(city),
    };
    travel_to(&mut game, centre);
    // How many figures are somewhere else half a minute later, in steps that are still small.
    let mut travellers = |hour: f32| {
        skip_to_hour(&mut game, hour);
        let places = |game: &mut Game| -> BTreeMap<Entity, Vec2> {
            let world = game.app.world_mut();
            let mut figures = world.query_filtered::<(Entity, &Transform), With<Sprite>>();
            let on_foot = figures.iter(world).filter(|(_, at)| {
                // What stands on the ground is sorted by how far in the north it is.
                let depth = 28.0 - at.translation.y * 0.00045;
                (at.translation.z - depth).abs() < 0.001
            });
            on_foot
                .map(|(entity, at)| (entity, at.translation.truncate()))
                .collect()
        };
        let before = places(&mut game);
        game.wait(1200);
        let after = places(&mut game);
        let far = |(entity, from): (&Entity, &Vec2)| {
            after
                .get(entity)
                .is_some_and(|to| to.distance(*from) > 80.0)
        };
        before.iter().filter(|figure| far(*figure)).count()
    };
    let (by_day, by_night) = (travellers(11.0), travellers(2.0));
    assert!(by_day >= 8, "only {by_day} people have somewhere to go");
    assert!(
        by_night < by_day / 2,
        "{by_night} by night, {by_day} by day"
    );
}

#[test]
fn a_farmhouse_opens_to_the_country() {
    let mut game = Game::start("farm");
    game.begin();
    let house = BuildingId::find(PlaceId::GoldenfieldFarm, PropKind::House).unwrap();
    game.pass_door_to(AreaId::Interior(house));
    game.pass_door_to(AreaId::Outdoors);
}

/// What the first slot holds.
fn saved(saves: &Saves) -> Adventure {
    saves.read(Slot::ALL[0]).unwrap().expect("a save file")
}

#[test]
fn the_game_saves_on_arriving_and_now_and_then_but_not_in_a_fight() {
    let mut game = Game::start("autosave");
    game.begin();
    // A farmhouse, where nobody calls out and opens a page, which would stop the world.
    let house = BuildingId::find(PlaceId::GoldenfieldFarm, PropKind::House).unwrap();
    let house = AreaId::Interior(house);
    game.pass_door_to(house);
    assert_eq!(saved(&game.saves).area, house);

    let mut foe = Foe::new(FoeKind::Wolf, Vec2::ZERO, 1.0);
    foe.alert = true;
    let foe = game.app.world_mut().spawn((foe, Transform::default())).id();
    game.app.world_mut().resource_mut::<Session>().hero.gold = 123;
    // Well over a minute, in the largest steps that the clock of the game takes.
    let step = TimeUpdateStrategy::ManualDuration(Duration::from_millis(250));
    game.app.world_mut().insert_resource(step);
    game.wait(300);
    assert_eq!(game.page(), None);
    assert_ne!(saved(&game.saves).hero.gold, 123);

    game.app.world_mut().despawn(foe);
    game.wait(2);
    assert_eq!(saved(&game.saves).hero.gold, 123);

    game.app.world_mut().resource_mut::<Session>().hero.gold = 456;
    game.wait(300);
    assert_eq!(saved(&game.saves).hero.gold, 456);
}

#[test]
fn quitting_keeps_the_hero_unless_autosave_is_off() {
    for is_on in [true, false] {
        let mut game = Game::start(if is_on { "quit" } else { "quit-off" });
        game.begin();
        if !is_on {
            game.press(KeyCode::Escape);
            (0..4).for_each(|_| game.press(KeyCode::ArrowDown));
            game.press(KeyCode::Enter);
            // The last row but one.
            (0..2).for_each(|_| game.press(KeyCode::ArrowUp));
            game.press(KeyCode::Enter);
            game.press(KeyCode::Escape);
        }
        game.app.world_mut().resource_mut::<Session>().hero.gold = 123;
        game.wait(1);
        let Game { app, saves } = game;
        drop(app);
        assert_eq!(saved(&saves).hero.gold == 123, is_on);
    }
}

/// Walks up to somebody and says everything there is to say, always with the first answer.
fn talk_to(game: &mut Game, person: PersonId) {
    let (x, y) = person.tile();
    let map = map_of(game.session().seed, game.session().area);
    // Whether one can get there on foot is tested with the world.
    let beside = [
        (0, -1),
        (0, 1),
        (-1, 0),
        (1, 0),
        (0, -2),
        (0, 2),
        (-2, 0),
        (2, 0),
    ]
    .map(|(dx, dy)| (x + dx, y + dy))
    .into_iter()
    .filter(|tile| map.free_near(*tile) == *tile)
    // Not at the door, which would be just as close.
    .find(|tile| {
        let mut doors = map.portals().iter();
        doors.all(|door| distance(door.tile, *tile) > distance((x, y), *tile))
    });
    let (x, y) = tile_centre(beside.expect("room to stand"));
    game.teleport((x, y));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Talk(person)));
    finish_reading(game);
}

/// Confirms the highlighted row until the page closes.
fn finish_reading(game: &mut Game) {
    for _ in 0..30 {
        match game.page() {
            None => return,
            // Back at the greeting: nothing is left to say.
            Some(Page::Talk(person)) if game.session().journal.matters_for(person).is_empty() => {
                return game.press(KeyCode::Escape);
            }
            _ => game.press(KeyCode::Enter),
        }
    }
    panic!("the conversation does not end: {:?}", game.page());
}

fn examine(game: &mut Game, spot: Spot) {
    let map = map_of(game.session().seed, game.session().area);
    game.teleport(tile_centre(map.free_near(spot.tile())));
    game.press(KeyCode::KeyE);
    assert!(matches!(game.page(), Some(Page::Found(_))), "{spot:?}");
    finish_reading(game);
}

#[test]
fn the_story_of_a_new_hero_cannot_be_skipped_and_is_told_only_once() {
    let mut game = Game::start("awakening");
    game.press(KeyCode::Enter);
    game.type_text("Liv");
    (0..3).for_each(|_| game.press(KeyCode::ArrowDown));
    game.press(KeyCode::Enter);
    for key in [
        KeyCode::Enter,
        KeyCode::Escape,
        KeyCode::KeyE,
        KeyCode::KeyI,
    ] {
        game.press(key);
        game.mouse(ButtonState::Pressed);
        game.mouse(ButtonState::Released);
        assert_eq!((game.scene(), game.page()), (Scene::Awakening, None));
    }
    // It is still told after twenty seconds, and over soon after.
    game.wait(20 * 60);
    assert_eq!(game.scene(), Scene::Awakening);
    game.wait(12 * 60);
    assert_eq!(game.scene(), Scene::World);

    // The slot, then to go on with it.
    let mut game = Game::start_with(game.saves.clone());
    game.press(KeyCode::Enter);
    game.press(KeyCode::Enter);
    game.wait(3);
    assert_eq!(game.scene(), Scene::World);
}

#[test]
fn the_quest_log_changes_what_the_hero_follows_and_keeps_what_was_said() {
    let quest = QuestId::WolvesAtTheGate;
    let other = QuestId::LetterToTheNorth;
    let mut game = Game::start("log");
    game.begin();
    let (x, y) = tile_centre(PersonId::Maren.tile());
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    game.press(KeyCode::Enter);
    finish_reading(&mut game);
    assert_eq!(game.session().tracked, Some(quest));
    assert!(session_of(&mut game).accept(other));
    assert_eq!(game.session().tracked, Some(other));

    // The pause menu leads to the log as well as its key.
    game.press(KeyCode::Escape);
    (0..3).for_each(|_| game.press(KeyCode::ArrowDown));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Journal));
    game.press(KeyCode::KeyL);
    assert_eq!(game.page(), None);
    game.press(KeyCode::KeyL);
    assert_eq!(game.page(), Some(Page::Journal));
    // It opens at the quest that is followed.
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Entry(other)));
    game.press(KeyCode::KeyL);

    // Quests are in the order of the tables, so the other one is next to it.
    let active: Vec<_> = game.session().journal.active().collect();
    let down = active.iter().position(|q| *q == quest) > active.iter().position(|q| *q == other);
    let towards = if down {
        KeyCode::ArrowDown
    } else {
        KeyCode::ArrowUp
    };
    game.press(towards);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Entry(quest)));
    game.press(KeyCode::Enter);
    assert_eq!(game.session().tracked, Some(quest));
    assert_eq!(game.page(), Some(Page::Entry(quest)));
    game.press(KeyCode::Enter);
    assert!(matches!(game.page(), Some(Page::Map(_))));
    game.press(KeyCode::KeyL);

    // Right and left lead to the other side of the log and back.
    game.press(KeyCode::ArrowRight);
    assert_eq!(game.page(), Some(Page::FinishedQuests));
    game.press(KeyCode::ArrowLeft);
    assert_eq!(game.page(), Some(Page::Journal));
    game.press(KeyCode::Escape);

    let said = game.session().journal.episodes(quest);
    assert_eq!(said.len(), 1, "{said:?}");
    game.press(KeyCode::KeyP);
    assert_eq!(saved(&game.saves).journal.episodes(quest), said);
}

#[test]
fn the_followed_quest_and_the_way_to_it_are_shown_until_they_are_put_away() {
    let mut game = Game::start("goal");
    game.begin();
    let shown = |game: &mut Game| -> Vec<String> {
        game.wait(2);
        let world = game.app.world_mut();
        let mut texts = world.query::<(&Text, &Visibility)>();
        let seen = texts
            .iter(world)
            .filter(|(_, seen)| **seen != Visibility::Hidden);
        seen.map(|(text, _)| text.0.clone()).collect()
    };
    let names = |texts: &[String], quest: QuestId| {
        let title = quest.info().title;
        texts.iter().any(|text| text.starts_with(title))
    };
    let (followed, other) = (QuestId::WolvesAtTheGate, QuestId::LetterToTheNorth);
    let mut session = game.app.world_mut().resource_mut::<Session>();
    assert!(session.accept(other) && session.accept(followed));
    assert_eq!(session.tracked, Some(followed));
    let texts = shown(&mut game);
    assert!(names(&texts, followed) && !names(&texts, other));
    // What there is to do is a matter for the quest log.
    let counts = |texts: &[String]| texts.iter().any(|text| text.contains("Kill: "));
    assert!(!counts(&texts));
    game.press(KeyCode::KeyT);
    assert!(!names(&shown(&mut game), followed));
    game.press(KeyCode::KeyT);
    assert!(names(&shown(&mut game), followed));
    // But it is told for a moment how many are still missing.
    let mut session = game.app.world_mut().resource_mut::<Session>();
    session.record(Deed::Killed(FoeKind::Wolf));
    assert!(counts(&shown(&mut game)));
    game.wait(400);
    assert!(!counts(&shown(&mut game)));
}

#[test]
fn two_weapons_and_four_things_to_use_are_at_hand() {
    let mut game = Game::start("at-hand");
    game.begin();
    let equipped = |game: &Game| game.session().hero.equipped;
    game.press(KeyCode::KeyX);
    assert_eq!(equipped(&game), WeaponId::RustySword, "there is no other");
    let hero = &mut game.app.world_mut().resource_mut::<Session>().hero;
    hero.receive_weapon(WeaponId::SteelSword);
    hero.receive_weapon(WeaponId::HuntingBow);
    for weapon in [WeaponId::SteelSword, WeaponId::RustySword] {
        game.press(KeyCode::KeyX);
        assert_eq!(equipped(&game), weapon);
    }

    // The slots lie below everything in the pack. The bow is to be the secondary weapon.
    game.press(KeyCode::KeyI);
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::ArrowRight);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::ChooseWeapon(1)));
    (0..2).for_each(|_| game.press(KeyCode::ArrowRight));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Pack));
    // And apples are to be where the health potions are.
    game.press(KeyCode::ArrowDown);
    (0..2).for_each(|_| game.press(KeyCode::ArrowRight));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::ChooseUsable(0)));
    (0..2).for_each(|_| game.press(KeyCode::ArrowRight));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Pack));
    game.press(KeyCode::KeyI);
    assert_eq!(game.page(), None);

    game.press(KeyCode::KeyX);
    assert_eq!(equipped(&game), WeaponId::HuntingBow);
    let hero = &mut game.app.world_mut().resource_mut::<Session>().hero;
    (hero.health, hero.apples, hero.health_potions) = (10.0, 2, 2);
    game.press(KeyCode::KeyQ);
    let hero = &game.session().hero;
    assert_eq!((hero.apples, hero.health_potions), (1, 2));
    game.press(KeyCode::KeyC);
    let hero = &game.session().hero;
    assert_eq!((hero.apples, hero.health_potions), (1, 1));

    game.press(KeyCode::KeyP);
    let saved = game.saves.read(Slot::ALL[0]).unwrap().expect("a save file");
    assert_eq!(saved.hero.belt, game.session().hero.belt);
    assert_eq!(saved.hero.arms(), game.session().hero.arms());
}

#[test]
fn a_murder_in_the_city_can_be_solved() {
    let quest = QuestId::BloodOnTheCobbles;
    let mut game = Game::start("murder");
    game.begin();
    let city = AreaId::City(PlaceId::Aldermark);
    game.pass_door_to(city);

    // The sergeant does not wait to be spoken to.
    game.wait(80);
    assert_eq!(game.page(), Some(Page::Offer(quest, 0)));
    for line in 1..quest.info().offer.len() {
        game.press(KeyCode::Enter);
        assert_eq!(game.page(), Some(Page::Offer(quest, line)));
    }
    game.press(KeyCode::Enter);
    assert_eq!(game.session().journal.stage(quest), Some(0));

    // The same evidence again and again, until the case is closed.
    let mut read_letter = false;
    for _ in 0..30 {
        let Some((_, task)) = game.session().journal.open_tasks(quest).next() else {
            break;
        };
        let goal = task.goal().unwrap();
        while game.session().area != goal.area {
            let here = game.session().area;
            let next = if here == AreaId::Outdoors {
                let mut area = goal.area;
                while let Some(outer) = area.parent().filter(|outer| *outer != here) {
                    area = outer;
                }
                area
            } else if goal.area.parent() == Some(here) {
                goal.area
            } else {
                here.parent().unwrap()
            };
            game.pass_door_to(next);
        }
        match task {
            Task::Search(search) => {
                examine(&mut game, search.spot);
                if let Some(letter) = search.item {
                    assert!(game.session().journal.items().any(|item| item == letter));
                    read_letter = true;
                }
            }
            _ => talk_to(&mut game, task.conversation().unwrap().0),
        }
    }
    assert!(read_letter);
    assert!(game.session().journal.is_done(quest));
    assert_eq!(game.session().journal.ending_of(quest), Some(0));

    // The letters stay in the pack.
    game.press(KeyCode::KeyI);
    assert_eq!(game.page(), Some(Page::Pack));
    for _ in 0..8 {
        game.press(KeyCode::ArrowRight);
        game.press(KeyCode::Enter);
        if matches!(game.page(), Some(Page::Item(_))) {
            return;
        }
    }
    panic!("no letter in the pack");
}

#[test]
fn an_ambush_ends_a_task_once_everyone_is_dead() {
    let quest = QuestId::SheepAndTeeth;
    let mut game = Game::start("ambush");
    game.begin();
    game.app.world_mut().resource_mut::<Session>().accept(quest);
    game.pass_door_to(AreaId::Cave(PlaceId::HollowrootCave));
    let foes = |game: &mut Game| {
        let world = game.app.world_mut();
        world.query::<&Foe>().iter(world).count()
    };
    let garrison = PlaceId::HollowrootCave.garrison().len();
    assert_eq!(foes(&mut game), garrison + 4);
    assert_eq!(game.session().journal.stage(quest), Some(0));
    let world = game.app.world_mut();
    let all: Vec<_> = world
        .query_filtered::<Entity, With<Foe>>()
        .iter(world)
        .collect();
    for foe in all {
        world.despawn(foe);
    }
    game.wait(2);
    assert_eq!(game.session().journal.stage(quest), Some(1));
}

/// Puts the hero next to a goal without the long way there, and clears the area of foes.
/// The open country takes long to generate and is the same for every goal in a world.
fn map_of(seed: u64, area: AreaId) -> Arc<AreaMap> {
    static COUNTRIES: Mutex<BTreeMap<u64, Arc<AreaMap>>> = Mutex::new(BTreeMap::new());
    if area != AreaId::Outdoors {
        return Arc::new(AreaMap::generate(seed, area));
    }
    let mut countries = COUNTRIES.lock().unwrap();
    let country = countries.entry(seed);
    country
        .or_insert_with(|| Arc::new(AreaMap::generate(seed, area)))
        .clone()
}

fn travel_to(game: &mut Game, goal: Goal) {
    let map = map_of(game.session().seed, goal.area);
    let world = game.app.world_mut();
    let mut session = world.resource_mut::<Session>();
    session.area = goal.area;
    session.position = tile_centre(map.free_near(goal.tile));
    session.hero.health = 1.0e6;
    // Everybody is up at that hour, and every door is open.
    session.clock = 17.0 * HOUR;
    world.resource_mut::<NextState<Scene>>().set(Scene::Loading);
    game.wait(5);
    let world = game.app.world_mut();
    let foes = world
        .query_filtered::<Entity, With<Foe>>()
        .iter(world)
        .collect::<Vec<_>>();
    for foe in foes {
        world.despawn(foe);
    }
    game.wait(2);
}

/// Begins a quest the way it is meant to if it begins with a find, and at once otherwise.
fn begin_quest(game: &mut Game, quest: QuestId) {
    let Some(find) = quest.info().find else {
        game.app.world_mut().resource_mut::<Session>().accept(quest);
        return;
    };
    let goal = |area, tile| Goal {
        place: find.place(),
        area,
        tile,
    };
    if let Source::Carried(foe, place) = find.source {
        travel_to(game, goal(settlement_area(place), settlement_centre(place)));
        let mut session = game.app.world_mut().resource_mut::<Session>();
        let at = session.position;
        session.lay_down(foe, None, at, 1.0, &mut Rng::new(1));
        game.wait(2);
        game.press(KeyCode::KeyE);
        assert!(matches!(game.page(), Some(Page::Remains(_))), "{quest:?}");
        game.press(KeyCode::Enter);
    } else {
        let (area, tile) = find.lies_at(game.session().seed).unwrap();
        travel_to(game, goal(area, tile));
        game.press(KeyCode::KeyE);
    }
    assert_eq!(game.page(), Some(Page::Find(quest)));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Read(quest)));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().journal.stage(quest), Some(0), "{quest:?}");
}

#[test]
fn the_fallen_keep_what_they_have_until_the_hero_takes_it() {
    let mut game = Game::start("remains");
    game.begin();
    let tile = open_country(&mut game);
    game.teleport(tile_centre(tile));
    let before = game.session().hero.clone();
    game.slay_wolf();
    game.wait(2);
    let wolf = game.session().remains().next().expect("a body").id;
    assert!(game.session().hero.trophies.is_empty());
    assert_eq!(game.session().hero.gold, before.gold);

    // Looking is not taking.
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Remains(wolf)));
    game.press(KeyCode::Escape);
    assert!(game.session().hero.trophies.is_empty());
    game.press(KeyCode::KeyE);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), None);
    assert!(game.session().hero.trophies[&Trophy::WolfPelt] > 0);
    // Nothing is left to search for.
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), None);
}

#[test]
fn the_hero_takes_one_thing_and_leaves_another() {
    let mut game = Game::start("selective");
    game.begin();
    let tile = open_country(&mut game);
    game.teleport(tile_centre(tile));
    let mut session = game.app.world_mut().resource_mut::<Session>();
    let (at, mut dice) = (session.position, Rng::new(4));
    let has_more = |session: &Session, id| session.body(id).unwrap().spoils.len() == 2;
    // The others lie too far away to be in the way.
    let id = loop {
        let id = session.lay_down(FoeKind::Bandit, None, at, 1.0, &mut dice);
        if has_more(&session, id) {
            break id;
        }
        session.loot_all(id);
    };
    let spoils = session.body(id).unwrap().spoils.clone();
    let gold = session.hero.gold;
    game.wait(2);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Remains(id)));
    // Below "Take everything" is the gold, and then the other thing.
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Remains(id)));
    assert_eq!(game.session().body(id).unwrap().spoils, spoils[..1]);
    assert_eq!(game.session().hero.gold, gold);
    game.press(KeyCode::Escape);
    game.press(KeyCode::KeyP);
    let saved = game.saves.read(Slot::ALL[0]).unwrap().expect("a save file");
    assert_eq!(saved.body(id).unwrap().spoils, spoils[..1]);
}

#[test]
fn a_fallen_traitor_lies_there_under_their_own_name() {
    let (quest, kianoush) = (QuestId::NumberFortyOne, PersonId::KianoushAtNest);
    let mut game = Game::start("fallen");
    game.begin();
    skip_to(&mut game, quest, 5, &[0]);
    let (_, task) = game.session().journal.open_tasks(quest).next().unwrap();
    let goal = task.goal().unwrap();
    let map = map_of(game.session().seed, goal.area);
    let world = game.app.world_mut();
    let mut session = world.resource_mut::<Session>();
    session.area = goal.area;
    session.position = tile_centre(map.free_near(goal.tile));
    session.hero.health = 1.0e6;
    world.resource_mut::<NextState<Scene>>().set(Scene::Loading);
    game.wait(6);
    let (him, health, _) = foes_named(&mut game, kianoush)[0];
    game.app.world_mut().write_message(Strike {
        target: him,
        damage: health * 2.0,
        push: Vec2::ZERO,
        burns: false,
        by_hero: true,
    });
    game.wait(3);
    let mut bodies = game.session().remains();
    let body = bodies.find(|body| body.person == Some(kianoush)).unwrap();
    assert_eq!(body.name(), "Kianoush");
}

mod every_quest_can_be_played_through_people_clues_and_fights {
    use super::play_quarter_of_the_quests;

    #[test]
    fn first_quarter() {
        play_quarter_of_the_quests(0);
    }

    #[test]
    fn second_quarter() {
        play_quarter_of_the_quests(1);
    }

    #[test]
    fn third_quarter() {
        play_quarter_of_the_quests(2);
    }

    #[test]
    fn last_quarter() {
        play_quarter_of_the_quests(3);
    }
}

/// Plays every fourth quest. The others are only finished, as some quests follow from them.
fn play_quarter_of_the_quests(quarter: usize) {
    let mut game = Game::start(&format!("all-quests-{quarter}"));
    game.begin();
    game.app.world_mut().resource_mut::<Session>().hero.level = 99;
    while let Some(quest) = QuestId::ALL
        .into_iter()
        .find(|quest| game.session().journal.is_available(*quest, 99))
    {
        if quest as usize % 4 != quarter {
            let mut session = game.app.world_mut().resource_mut::<Session>();
            session.accept(quest);
            while !session.journal.is_done(quest) {
                skip_task(&mut session, quest, 0);
            }
            continue;
        }
        begin_quest(&mut game, quest);
        while let Some((number, task)) = game.session().journal.open_tasks(quest).next() {
            play_task(&mut game, quest, number, task);
        }
    }
    let journal = &game.session().journal;
    assert!(QuestId::ALL.into_iter().all(|quest| journal.is_done(quest)));
}

/// Goes to where a task can be done and does it, with the first answer if there is a choice.
fn play_task(game: &mut Game, quest: QuestId, number: usize, task: &Task) {
    let stage = game.session().journal.stage(quest);
    match *task {
        Task::Talk(person, _)
        | Task::Receive(person, ..)
        | Task::Hand(person, ..)
        | Task::Decide(person, ..) => {
            travel_to(game, task.goal().unwrap());
            talk_to(game, person);
        }
        Task::Search(search) | Task::Choose(search, _) => {
            travel_to(game, task.goal().unwrap());
            examine(game, search.spot);
        }
        Task::Fight(..) | Task::Betrayal(..) => travel_to(game, task.goal().unwrap()),
        // Foes, flowers, chests and places have tests of their own.
        _ => {
            let mut session = game.app.world_mut().resource_mut::<Session>();
            return skip_task(&mut session, quest, 0);
        }
    }
    let journal = &game.session().journal;
    let is_open =
        journal.stage(quest) == stage && journal.open_tasks(quest).any(|(open, _)| open == number);
    assert!(!is_open, "{quest:?}, stage {stage:?}, task {number}");
}

#[test]
fn quests_of_the_islands_go_on_after_the_other_answer_too() {
    let mut game = Game::start("other-answers");
    game.begin();
    game.app.world_mut().resource_mut::<Session>().hero.level = 99;
    for quest in [
        QuestId::FortyOneHerons,
        QuestId::SomebodyRowsThemHome,
        QuestId::WhoPutOutTheLight,
        QuestId::AnHonestPirate,
        QuestId::WhatTheTideTook,
        QuestId::CaptainNobody,
        QuestId::TheyAreStillRowing,
        QuestId::TheSeventhRobber,
    ] {
        let mut session = game.app.world_mut().resource_mut::<Session>();
        session.accept(quest);
        // Up to the decision. What comes before it is played by the tests above.
        while let Some((_, task)) = session.journal.open_tasks(quest).next() {
            skip_task(&mut session, quest, 1);
            if !task.replies().is_empty() {
                break;
            }
        }
        while let Some((number, task)) = game.session().journal.open_tasks(quest).next() {
            play_task(&mut game, quest, number, task);
        }
        assert_eq!(
            game.session().journal.ending_of(quest),
            Some(1),
            "{quest:?}"
        );
    }
}

#[test]
fn somebody_the_hero_trusted_becomes_a_foe_where_they_stood() {
    let quest = QuestId::SixBadges;
    let mut game = Game::start("betrayal");
    game.begin();
    game.app.world_mut().resource_mut::<Session>().hero.level = 3;
    game.app.world_mut().resource_mut::<Session>().accept(quest);
    // Up to the supper in the cave, without the way there.
    while game.session().journal.stage(quest) != Some(4) {
        let mut session = game.app.world_mut().resource_mut::<Session>();
        let (number, _) = session.journal.open_tasks(quest).next().unwrap();
        session.complete(quest, number, None);
    }
    let voss = PersonId::VossInCave;
    let (_, task) = game.session().journal.open_tasks(quest).next().unwrap();
    travel_to(&mut game, task.goal().unwrap());
    talk_to(&mut game, voss);
    assert_eq!(game.session().journal.stage(quest), Some(5));
    game.wait(3);

    let world = game.app.world_mut();
    let mut foes = world.query::<(Entity, &Foe)>();
    let (him, foe) = foes
        .iter(world)
        .find(|(_, foe)| foe.person == Some(voss))
        .expect("Voss as a foe");
    assert_eq!(foe.stats().name, "Voss");
    // He gives up before he dies, and has something to say where he stood.
    let health = foe.stats().health;
    game.app.world_mut().write_message(Strike {
        target: him,
        damage: health * 2.0,
        push: Vec2::ZERO,
        burns: false,
        by_hero: true,
    });
    game.wait(4);
    assert_eq!(game.session().journal.stage(quest), Some(11));
    assert!(matches!(game.page(), Some(Page::Said(moment, 0)) if moment.stage == 11));
}

/// Finishes the next task of a quest without the way there.
fn skip_task(session: &mut Session, quest: QuestId, reply: usize) {
    let (number, task) = session.journal.open_tasks(quest).next().unwrap();
    let Some(deed) = deed_for(task) else {
        let reply = (!task.replies().is_empty()).then_some(reply);
        session.complete(quest, number, reply);
        return;
    };
    for _ in 0..task.count().unwrap_or(1) {
        session.record(deed);
    }
}

/// What a task asks for that is neither talking nor searching nor a fight at a spot.
fn deed_for(task: &Task) -> Option<Deed> {
    match *task {
        Task::Kill(foe, _) | Task::Defeat(foe) => Some(Deed::Killed(foe)),
        Task::Visit(place) => Some(Deed::Discovered(place)),
        Task::Loot(place) => Some(Deed::Opened(place)),
        Task::Gather(..) => Some(Deed::Gathered),
        _ => None,
    }
}

/// Brings a quest to a stage, always with the same answer, without the way there.
fn skip_to(game: &mut Game, quest: QuestId, stage: usize, replies: &[usize]) {
    let mut replies = replies.iter().copied();
    let mut session = game.app.world_mut().resource_mut::<Session>();
    session.hero.level = quest.info().level;
    session.accept(quest);
    while session.journal.stage(quest) != Some(stage) {
        let (_, task) = session.journal.open_tasks(quest).next().unwrap();
        let asks = !task.replies().is_empty();
        let reply = if asks { replies.next().unwrap_or(0) } else { 0 };
        skip_task(&mut session, quest, reply);
    }
}

fn foes_named(game: &mut Game, person: PersonId) -> Vec<(Entity, f32, Option<f32>)> {
    let world = game.app.world_mut();
    let mut foes = world.query::<(Entity, &Foe)>();
    foes.iter(world)
        .filter(|(_, foe)| foe.person == Some(person))
        .map(|(entity, foe)| (entity, foe.health, foe.running))
        .collect()
}

#[test]
fn a_beaten_traitor_can_run_and_is_met_again_elsewhere() {
    let (quest, isgrim) = (QuestId::TheManWithTheWhiteDog, PersonId::IsgrimInCave);
    let mut game = Game::start("flight");
    game.begin();
    skip_to(&mut game, quest, 5, &[]);
    let (_, task) = game.session().journal.open_tasks(quest).next().unwrap();
    let goal = task.goal().unwrap();
    let map = map_of(game.session().seed, goal.area);
    let world = game.app.world_mut();
    let mut session = world.resource_mut::<Session>();
    session.area = goal.area;
    session.position = tile_centre(map.free_near(goal.tile));
    session.hero.health = 1.0e6;
    world.resource_mut::<NextState<Scene>>().set(Scene::Loading);
    game.wait(6);
    let (him, health, _) = foes_named(&mut game, isgrim)[0];
    game.app.world_mut().write_message(Strike {
        target: him,
        damage: health * 0.7,
        push: Vec2::ZERO,
        burns: false,
        by_hero: true,
    });
    game.wait(3);
    let (_, health, running) = foes_named(&mut game, isgrim)[0];
    assert!(health > 0.0 && running.is_some());
    assert_eq!(
        game.session().journal.stage(quest),
        Some(5),
        "he is still in sight"
    );
    game.wait(200);
    assert!(foes_named(&mut game, isgrim).is_empty());
    let journal = &game.session().journal;
    assert_eq!(journal.stage(quest), Some(10));
    assert!(PersonId::IsgrimAtCrowsRest.is_present(journal));
    assert!(!isgrim.is_present(journal) && !PersonId::Isgrim.is_present(journal));
}

/// Walks the hero back and forth in the open country until something has happened.
fn walk_until(game: &mut Game, happened: impl Fn(&mut Game) -> bool) {
    for _ in 0..12 {
        for key in [KeyCode::KeyW, KeyCode::KeyS] {
            game.key(key, ButtonState::Pressed);
            for _ in 0..120 {
                game.wait(1);
                game.app.world_mut().resource_mut::<Session>().hero.health = 1.0e6;
                if happened(game) {
                    game.key(key, ButtonState::Released);
                    return;
                }
            }
            game.key(key, ButtonState::Released);
        }
    }
    panic!("nothing has happened");
}

/// Somewhere without people, doors or lairs, and with room to walk.
fn open_country(game: &mut Game) -> (i32, i32) {
    open_country_on(game, |_| true)
}

/// The same, where the ground is of a certain kind.
fn open_country_on(game: &mut Game, is_right: impl Fn(Ground) -> bool) -> (i32, i32) {
    let map = map_of(game.session().seed, AreaId::Outdoors);
    let is_free = |(x, y): (i32, i32)| {
        (-9..=9).all(|dy| is_right(map.ground(x, y + dy)))
            && map.roaming_foe((x, y), 0.5, Daytime::Day).is_some()
            && (-1..=1).all(|dx| (-9..=9).all(|dy| !map.is_solid(x + dx, y + dy)))
            && PlaceId::ALL.into_iter().all(|place| {
                let (px, py) = place.info().tile;
                (px - x).abs().max((py - y).abs()) > 45
            })
    };
    (612..1912)
        .step_by(7)
        .flat_map(|x| (612..1912).step_by(7).map(move |y| (x, y)))
        .find(|tile| is_free(*tile))
        .expect("open country")
}

/// Lets something happen to the hero in the open country.
fn bring(game: &mut Game, encounter: Encounter) {
    let tile = open_country(game);
    game.teleport(tile_centre(tile));
    game.app.world_mut().resource_mut::<Fate>().bring(encounter);
    game.wait(1);
}

/// Lets time pass until something has happened, without any foe except those that belong to it.
fn wait_until(game: &mut Game, happened: impl Fn(&mut Game) -> bool) {
    for _ in 0..1500 {
        if happened(game) {
            return;
        }
        game.app.world_mut().resource_mut::<Session>().hero.health = 1.0e6;
        game.wait(1);
    }
    panic!("nothing has happened");
}

fn count<T: Component>(game: &mut Game) -> usize {
    let world = game.app.world_mut();
    world.query::<&T>().iter(world).count()
}

fn slay(game: &mut Game, is_meant: impl Fn(&Foe) -> bool) -> usize {
    let world = game.app.world_mut();
    let mut foes = world.query::<(Entity, &Foe)>();
    let all: Vec<_> = foes.iter(world).filter(|(_, foe)| is_meant(foe)).collect();
    let all: Vec<_> = all.into_iter().map(|(entity, _)| entity).collect();
    for foe in &all {
        world.despawn(*foe);
    }
    all.len()
}

#[test]
fn robbers_can_be_paid_and_leave() {
    let mut game = Game::start("toll");
    game.begin();
    session_of(&mut game).hero.gold = 100;
    bring(&mut game, Encounter::Robbers);
    assert!(count::<Robber>(&mut game) >= 3);
    wait_until(&mut game, |game| {
        slay(game, |_| true);
        matches!(game.page(), Some(Page::Robbers(_)))
    });
    // They do not go away by themselves.
    game.press(KeyCode::Escape);
    assert!(matches!(game.page(), Some(Page::Robbers(_))));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().hero.gold, 75);
    assert_eq!(slay(&mut game, |foe| foe.hunting), 0, "nobody attacks");
    wait_until(&mut game, |game| {
        slay(game, |_| true);
        count::<Robber>(game) == 0
    });
    assert_eq!(game.session().hero.gold, 75);
}

#[test]
fn robbers_who_hear_no_attack_or_think_better_of_it() {
    let mut game = Game::start("robbers");
    game.begin();
    session_of(&mut game).hero.gold = 100;
    // The second row refuses, and the third draws a weapon, after which they always fight.
    for row in [1, 2] {
        bring(&mut game, Encounter::Robbers);
        let band = count::<Robber>(&mut game);
        wait_until(&mut game, |game| {
            slay(game, |_| true);
            matches!(game.page(), Some(Page::Robbers(_)))
        });
        game.wait(1);
        (0..row).for_each(|_| game.press(KeyCode::ArrowDown));
        game.press(KeyCode::Enter);
        assert_eq!(game.page(), None);
        assert_eq!(game.session().hero.gold, 100);
        let attackers = slay(&mut game, |foe| {
            matches!(foe.kind, FoeKind::Bandit | FoeKind::BanditArcher) && foe.hunting
        });
        assert!(attackers == band || row == 1 && attackers == 0);
        wait_until(&mut game, |game| {
            slay(game, |_| true);
            count::<Robber>(game) == 0
        });
    }
}

#[test]
fn whoever_is_saved_from_their_pursuers_is_grateful() {
    let mut game = Game::start("hunted");
    game.begin();
    bring(&mut game, Encounter::Hunted);
    assert_eq!(count::<Hunted>(&mut game), 1);
    let gold = game.session().hero.gold;
    game.wait(30);
    assert_eq!(game.session().hero.gold, gold, "it is not over yet");
    assert!(slay(&mut game, |foe| foe.hunting) > 0);
    game.wait(2);
    assert!(game.session().hero.gold > gold);
    assert_eq!(count::<Hunted>(&mut game), 0);
    assert!(count::<Walker>(&mut game) > 0, "they go on");
}

/// Goes up to whoever lies by the way.
fn bend_down(game: &mut Game) {
    let world = game.app.world_mut();
    let mut lying = world.query_filtered::<&Transform, With<Casualty>>();
    let at = lying.single(world).expect("somebody").translation;
    game.teleport((at.x + 6.0, at.y - 6.0));
}

#[test]
fn the_wounded_can_be_helped() {
    let mut game = Game::start("wounded");
    game.begin();
    bring(&mut game, Encounter::Wounded);
    bend_down(&mut game);
    slay(&mut game, |_| true);
    let (xp, potions) = (game.session().hero.xp, game.session().hero.health_potions);
    assert!(potions > 0);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Wounded));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().hero.health_potions, potions - 1);
    assert!(game.session().hero.xp > xp);
    assert_eq!(count::<Casualty>(&mut game), 0);
    assert!(count::<Walker>(&mut game) > 0, "they stand up");
}

#[test]
fn not_everybody_who_lies_by_the_way_is_wounded() {
    let mut game = Game::start("bait");
    game.begin();
    bring(&mut game, Encounter::Bait);
    assert_eq!(count::<Robber>(&mut game), 0);
    bend_down(&mut game);
    assert_eq!(count::<Casualty>(&mut game), 0);
    assert!(count::<Robber>(&mut game) >= 3);
}

#[test]
fn people_are_met_on_the_road_and_hunters_in_the_woods() {
    let mut game = Game::start("travellers");
    game.begin();
    skip_to_hour(&mut game, 10.0);
    let land = map_of(game.session().seed, AreaId::Outdoors);
    let seed = game.session().seed;
    let road = wayside(seed, PlaceId::Aldermark, PlaceId::SaltmeadowFarm, 50);
    let wood = (600..2000)
        .step_by(9)
        .flat_map(|x| (600..2000).step_by(9).map(move |y| (x, y)))
        .find(|(x, y)| {
            let is_wood = |dx, dy| {
                let who = Wayfarer::in_the_wilds(&land, (x + dx, y + dy), Daytime::Day);
                who == Some(Wayfarer::Hunter)
            };
            let all_around = (-28..=28).step_by(7);
            let count = all_around
                .clone()
                .flat_map(|dx| all_around.clone().map(move |dy| (dx, dy)))
                .filter(|(dx, dy)| is_wood(*dx, *dy))
                .count();
            !land.is_solid(*x, *y) && count > 60
        })
        .expect("a wood");
    for (place, is_meant) in [
        (
            road,
            (|who| who != Wayfarer::Hunter) as fn(Wayfarer) -> bool,
        ),
        (wood, |who| who == Wayfarer::Hunter),
    ] {
        game.teleport(tile_centre(place));
        // Two minutes, in larger steps.
        let step = TimeUpdateStrategy::ManualDuration(Duration::from_millis(100));
        game.app.world_mut().insert_resource(step);
        let mut met = None;
        for _ in 0..1200 {
            game.wait(1);
            slay(&mut game, |_| true);
            session_of(&mut game).hero.health = 1.0e6;
            let world = game.app.world_mut();
            let mut walkers = world.query::<(Entity, &Walker, &Transform)>();
            let is_in_sight = |at: &Transform| {
                let (x, y) = tile_centre(place);
                at.translation.truncate().distance(Vec2::new(x, y)) < 12.0 * 16.0
            };
            let walker = walkers
                .iter(world)
                .find(|(_, walker, at)| is_meant(walker.who) && is_in_sight(at));
            met = walker.map(|(entity, walker, at)| (entity, walker.who, at.translation));
            if met.is_some() {
                break;
            }
        }
        let (walker, who, start) = met.expect("somebody on their way");
        // They get on.
        game.wait(20);
        let at = |game: &mut Game| {
            game.app
                .world()
                .get::<Transform>(walker)
                .unwrap()
                .translation
        };
        let now = at(&mut game);
        assert!(now.distance(start) > 20.0, "{who:?} stands around");
        // They stop for somebody who walks up to them.
        game.teleport((now.x + 8.0, now.y - 8.0));
        let here = at(&mut game);
        game.wait(20);
        assert!(at(&mut game).distance(here) < 1.0, "{who:?} walks away");
        game.press(KeyCode::KeyE);
        let is_trading = matches!(game.page(), Some(Page::Pedlar(..)));
        assert_eq!(is_trading, who == Wayfarer::Pedlar);
        if is_trading {
            game.press(KeyCode::Escape);
        }
    }
}

#[test]
fn a_messenger_runs_after_the_hero_once() {
    let quest = QuestId::OneOfThemIsLying;
    let mut game = Game::start("messenger");
    game.begin();
    skip_to(&mut game, quest, 3, &[]);
    let tile = open_country(&mut game);
    let goal = Goal {
        area: AreaId::Outdoors,
        tile,
        place: PlaceId::Ironmoor,
    };
    travel_to(&mut game, goal);
    walk_until(&mut game, |game| game.page().is_some());
    assert_eq!(game.page(), Some(Page::Runner(quest, 0, 0)));
    assert_eq!(game.session().journal.encounters().count(), 0);
    finish_reading(&mut game);
    assert_eq!(game.page(), None);
}

#[test]
fn attackers_on_the_road_come_for_the_hero() {
    let quest = QuestId::TheSealAndTheCandle;
    let mut game = Game::start("road");
    game.begin();
    skip_to(&mut game, quest, 4, &[]);
    let tile = open_country(&mut game);
    let goal = Goal {
        area: AreaId::Outdoors,
        tile,
        place: PlaceId::Ironmoor,
    };
    travel_to(&mut game, goal);
    walk_until(&mut game, |game| {
        game.session().journal.encounters().count() == 0
    });
    game.wait(2);
    let world = game.app.world_mut();
    let kinds: Vec<_> = world
        .query::<&Foe>()
        .iter(world)
        .filter(|foe| foe.alert)
        .map(|foe| foe.kind)
        .collect();
    assert!(kinds.contains(&FoeKind::Bandit) && kinds.contains(&FoeKind::BanditArcher));
}

/// Walks up and down on the spot until orcs come, or until they should have.
fn is_raided(game: &mut Game) -> bool {
    let orcs = [
        FoeKind::Orc,
        FoeKind::OrcArcher,
        FoeKind::OrcShaman,
        FoeKind::OrcBerserker,
    ];
    let start = game.hero_position();
    for step in 0..1700 {
        let world = game.app.world_mut();
        let mut foes = world.query::<(Entity, &Foe)>();
        let all: Vec<_> = foes.iter(world).map(|(foe, is)| (foe, is.kind)).collect();
        if all.iter().any(|(_, kind)| orcs.contains(kind)) {
            return true;
        }
        // Nothing else that lives here gets in the way.
        for (foe, _) in all {
            world.despawn(foe);
        }
        let mut players = world.query_filtered::<&mut Transform, With<Player>>();
        let mut at = players.single_mut(world).unwrap();
        at.translation = start + Vec3::Y * 1.8 * emberfall_core::world::TILE * (step % 2) as f32;
        game.wait(1);
    }
    false
}

#[test]
fn orcs_keep_coming_over_the_sea_until_their_warlord_is_dead() {
    let mut game = Game::start("raid");
    game.begin();
    assert!(game.session().is_at_war());
    let goal = Goal {
        area: AreaId::Outdoors,
        tile: open_country(&mut game),
        place: PlaceId::Ironmoor,
    };
    travel_to(&mut game, goal);
    assert!(is_raided(&mut game), "nobody comes");
    let mut session = game.app.world_mut().resource_mut::<Session>();
    session.hero.level = 99;
    while let Some(chapter) = session.journal.next_chapter() {
        assert!(session.accept(chapter));
        while !session.journal.is_done(chapter) {
            skip_task(&mut session, chapter, 0);
        }
    }
    assert!(session.journal.is_done(QuestId::TheOarbreaker));
    session.hero.health = 1.0e6;
    let world = game.app.world_mut();
    let mut foes = world.query_filtered::<Entity, With<Foe>>();
    let foes: Vec<_> = foes.iter(world).collect();
    for foe in foes {
        world.despawn(foe);
    }
    assert!(!is_raided(&mut game), "the war should be over");
}

#[test]
fn companions_follow_the_hero_and_fight() {
    let quest = QuestId::ThreeKeys;
    let mut game = Game::start("company");
    game.begin();
    skip_to(&mut game, quest, 1, &[]);
    let journal = &game.session().journal;
    assert_eq!(journal.company().count(), 2);
    assert!(!PersonId::Hark.is_present(journal) && !PersonId::Tilly.is_present(journal));
    let goal = quest.info().stages[1].tasks[0].goal().unwrap();
    // The pack waits there, and the hero does not lift a finger.
    let map = map_of(game.session().seed, goal.area);
    let world = game.app.world_mut();
    let mut session = world.resource_mut::<Session>();
    session.area = goal.area;
    session.position = tile_centre(map.free_near(goal.tile));
    world.resource_mut::<NextState<Scene>>().set(Scene::Loading);
    let xp = |game: &Game| (game.session().hero.level, game.session().hero.xp);
    let before = xp(&game);
    for _ in 0..3000 {
        game.wait(1);
        game.app.world_mut().resource_mut::<Session>().hero.health = 1.0e6;
        // Only a slain foe earns anything, and the hero has not struck one.
        if xp(&game) != before {
            return;
        }
    }
    panic!("nobody has fought for the hero");
}

#[test]
fn a_hero_learns_to_steal_and_gets_faster_by_walking() {
    let mut game = Game::start("skills");
    game.begin();
    let mut session = game.app.world_mut().resource_mut::<Session>();
    (session.hero.gold, session.hero.skill_points) = (500, 1);
    let teacher = PersonId::Hollis;
    let goal = Goal {
        area: teacher.area(),
        tile: teacher.tile(),
        place: PlaceId::Aldermark,
    };
    travel_to(&mut game, goal);
    game.app
        .world_mut()
        .resource_mut::<Menu>()
        .open(Page::Talk(teacher));
    game.wait(2);
    // The lesson is the last thing before the farewell, and below that one could attack.
    (0..3).for_each(|_| game.press(KeyCode::ArrowUp));
    game.press(KeyCode::Enter);
    assert!(game.session().hero.knows(SkillId::Theft));
    assert!(matches!(game.page(), Some(Page::Notice(..))));
    // Back to the conversation, where the pocket is the last thing before the farewell.
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Talk(teacher)));
    (0..3).for_each(|_| game.press(KeyCode::ArrowUp));
    game.press(KeyCode::Enter);
    assert!(matches!(
        game.page(),
        Some(Page::Notice(..) | Page::Taken(..))
    ));
    let pocket = game.session().pocket_of(teacher);
    assert!(matches!(pocket, Some(Pocket::Empty | Pocket::Guarded)));
    game.press(KeyCode::Escape);
    game.press(KeyCode::KeyK);
    assert_eq!(game.page(), Some(Page::Skills));
    game.press(KeyCode::KeyK);
    assert_eq!(game.page(), None);

    let tile = open_country(&mut game);
    let goal = Goal {
        area: AreaId::Outdoors,
        tile,
        place: PlaceId::Ironmoor,
    };
    travel_to(&mut game, goal);
    let speed = game.session().hero.attributes.speed;
    // Nearly there already, so that the test does not walk for minutes.
    let mut session = game.app.world_mut().resource_mut::<Session>();
    session.hero.walked(24_500.0);
    assert_eq!(session.hero.attributes.speed, speed);
    walk_until(&mut game, |game| {
        game.session().hero.attributes.speed > speed
    });
}

#[test]
fn a_strongbox_needs_somebody_who_can_pick_locks() {
    let mut game = Game::start("strongbox");
    game.begin();
    let spot = STRONGBOXES[0];
    let goal = Goal {
        area: spot.area(),
        tile: spot.tile(),
        place: spot.place(),
    };
    travel_to(&mut game, goal);
    game.press(KeyCode::KeyE);
    assert!(!game.session().is_cracked(spot.place()));
    let mut session = game.app.world_mut().resource_mut::<Session>();
    session.hero.skills.insert(SkillId::Lockpicking, 1);
    let gold = session.hero.gold;
    game.wait(2);
    game.press(KeyCode::KeyE);
    assert!(game.session().is_cracked(spot.place()));
    assert!(game.session().hero.gold > gold);
    // What was inside is shown before the world goes on.
    assert!(matches!(game.page(), Some(Page::Taken(_, spoils, None)) if spoils.len() == 3));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
}

#[test]
fn a_roped_wolf_can_become_a_companion_that_fights() {
    let mut game = Game::start("taming");
    game.begin();
    let tile = open_country(&mut game);
    game.teleport(tile_centre(tile));
    let session = &mut **game.app.world_mut().resource_mut::<Session>();
    let at = session.position;
    session.hero.skills.insert(SkillId::Taming, 1);
    let spawn = |game: &mut Game, peril: f32| {
        let at = Vec2::new(at.0, at.1 - 30.0);
        let mut wolf = Foe::new(FoeKind::Wolf, at, peril);
        wolf.alert = true;
        let place = Transform::from_translation(at.extend(0.0));
        game.app.world_mut().spawn((wolf, place)).id()
    };
    let wolf = spawn(&mut game, 1.0);
    // It may take a few throws, and every one takes time.
    for _ in 0..60 {
        game.press(KeyCode::KeyF);
        game.wait(130);
        game.app.world_mut().resource_mut::<Session>().hero.health = 1.0e6;
        if game.session().pet.is_some() {
            break;
        }
    }
    assert_eq!(game.session().pet, Some(FoeKind::Wolf));
    assert!(game.app.world().get_entity(wolf).is_err());

    let other = spawn(&mut game, 1.0);
    game.wait(1500);
    assert!(
        game.app.world().get_entity(other).is_err(),
        "the tamed wolf has not fought for the hero"
    );
}

fn session_of(game: &mut Game) -> Mut<'_, Session> {
    game.app.world_mut().resource_mut::<Session>()
}

/// Goes up to a guard on their round in a city.
fn meet_a_guard(game: &mut Game, city: PlaceId) {
    let goal = Goal {
        place: city,
        area: AreaId::City(city),
        tile: settlement_centre(city),
    };
    travel_to(game, goal);
    let world = game.app.world_mut();
    let mut guards = world.query_filtered::<&Transform, With<Guard>>();
    let at = guards.iter(world).next().expect("a guard").translation;
    game.teleport((at.x, at.y));
}

fn wait_for(game: &mut Game, page: &Page) {
    for _ in 0..600 {
        if game.page().as_ref() == Some(page) {
            // It can be answered once it is on screen.
            return game.wait(1);
        }
        game.wait(1);
    }
    panic!("{:?} instead of {page:?}", game.page());
}

#[test]
fn guards_leave_an_honest_hero_alone_and_a_thief_pays_or_sits() {
    let city = PlaceId::Saltmere;
    let mut game = Game::start("arrest");
    game.begin();
    meet_a_guard(&mut game, city);
    game.wait(60);
    assert_eq!(game.page(), None);

    session_of(&mut game).commit(Crime::BreakingIn, city);
    session_of(&mut game).hero.gold = 100;
    wait_for(&mut game, &Page::Arrest(city));
    game.press(KeyCode::Escape);
    assert_eq!(
        game.page(),
        Some(Page::Arrest(city)),
        "nobody waves it away"
    );
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().hero.gold, 70);
    assert_eq!(game.session().bounty_in(city), 0);

    // Too much for that purse, so what is left is the cell.
    session_of(&mut game).commit(Crime::Strongbox, city);
    meet_a_guard(&mut game, city);
    wait_for(&mut game, &Page::Arrest(city));
    game.press(KeyCode::Enter);
    wait_for(&mut game, &Page::Cell);
    assert_eq!(game.session().prisoner_of(), Some(city));
    assert_eq!(game.session().area, AreaId::Interior(city.gaol().unwrap()));
    // The world goes on behind the bars, and the guard has no more questions.
    game.press(KeyCode::Escape);
    game.wait(120);
    assert_eq!(game.page(), None);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Cell));
    game.press(KeyCode::Enter);
    game.wait(5);
    assert_eq!(game.scene(), Scene::World);
    assert_eq!(game.session().area, AreaId::City(city));
    assert_eq!(game.session().prisoner_of(), None);
    assert_eq!(game.session().bounty_in(city), 0);
    assert_eq!(game.session().hero.gold, 70);
}

#[test]
fn whoever_resists_wakes_up_in_the_cell_and_may_pick_its_lock() {
    let city = PlaceId::Ironmoor;
    let mut game = Game::start("resistance");
    game.begin();
    session_of(&mut game).commit(Crime::BreakingIn, city);
    meet_a_guard(&mut game, city);
    wait_for(&mut game, &Page::Arrest(city));
    game.press(KeyCode::ArrowUp);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert!(game.session().is_hunted_in(city));
    session_of(&mut game).hero.health = 5.0;
    wait_for(&mut game, &Page::Beaten(city));
    game.press(KeyCode::Enter);
    wait_for(&mut game, &Page::Cell);
    assert!(!game.session().hero.is_dead());

    session_of(&mut game)
        .hero
        .skills
        .insert(SkillId::Lockpicking, 1);
    let bounty = game.session().bounty_in(city);
    game.press(KeyCode::Escape);
    game.press(KeyCode::KeyE);
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::Enter);
    game.wait(5);
    assert_eq!(game.session().prisoner_of(), None);
    assert!(game.session().bounty_in(city) > bounty);
    assert_eq!(game.session().area, AreaId::Interior(city.gaol().unwrap()));
}

#[test]
fn nobody_is_attacked_by_accident_and_whoever_is_gets_up_again() {
    let person = PersonId::Bram;
    let city = person.info().home.court().unwrap();
    let mut game = Game::start("brawl");
    game.begin();
    travel_to(&mut game, goal_of(person));
    let talk = Page::Talk(person);
    let open = |game: &mut Game| {
        game.app
            .world_mut()
            .resource_mut::<Menu>()
            .open(Page::Talk(person));
        game.wait(2);
        game.press(KeyCode::ArrowUp);
        game.press(KeyCode::Enter);
        assert_eq!(game.page(), Some(Page::Attack(person)));
    };
    // A sword goes right through them, and a hasty answer is a no.
    game.mouse(ButtonState::Pressed);
    game.wait(60);
    game.mouse(ButtonState::Released);
    open(&mut game);
    game.press(KeyCode::Enter);
    game.wait(5);
    assert!(foes_named(&mut game, person).is_empty());
    assert_eq!(game.session().bounties().count(), 0);

    let xp = game.session().hero.xp;
    open(&mut game);
    game.press(KeyCode::ArrowUp);
    game.press(KeyCode::Enter);
    game.wait(3);
    assert_eq!(foes_named(&mut game, person).len(), 1);
    assert!(game.session().bounty_in(city) > 0);
    for _ in 0..40 {
        let Some((foe, ..)) = foes_named(&mut game, person).first().copied() else {
            break;
        };
        game.app.world_mut().write_message(Strike {
            target: foe,
            damage: 10.0,
            push: Vec2::ZERO,
            burns: false,
            by_hero: true,
        });
        game.wait(10);
    }
    assert!(game.session().is_knocked_out(person));
    let gained = game.session().hero.xp - xp;
    assert!((1..5).contains(&gained), "{gained}");

    let (_, at) = game.session().unconscious().next().unwrap();
    game.teleport(at);
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(Page::Unconscious(person)));
    let gold = game.session().hero.gold;
    game.press(KeyCode::Enter);
    assert!(game.session().hero.gold > gold);
    assert!(matches!(game.page(), Some(Page::Taken(..))));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);

    // Nobody has to run from the guards for the rest of this.
    session_of(&mut game).hero.gold = 1000;
    assert!(session_of(&mut game).pay_fine(city));
    // Two minutes, in larger steps than usual.
    let step = TimeUpdateStrategy::ManualDuration(Duration::from_millis(200));
    game.app.insert_resource(step);
    game.wait(560);
    assert!(game.session().is_knocked_out(person));
    game.wait(45);
    assert_eq!(game.page(), None);
    assert!(!game.session().is_knocked_out(person));
    game.wait(60);
    let step = TimeUpdateStrategy::ManualDuration(Duration::from_millis(16));
    game.app.insert_resource(step);
    let (x, y) = tile_centre(person.tile());
    game.teleport((x, y - 12.0));
    game.press(KeyCode::KeyE);
    assert_eq!(game.page(), Some(talk));
}

#[test]
fn whoever_pays_for_a_fight_is_forgiven() {
    let person = PersonId::Bram;
    let city = person.info().home.court().unwrap();
    let mut game = Game::start("forgiven");
    game.begin();
    travel_to(&mut game, goal_of(person));
    let mut menu = game.app.world_mut().resource_mut::<Menu>();
    menu.open(Page::Attack(person));
    game.wait(1);
    game.press(KeyCode::ArrowDown);
    game.press(KeyCode::Enter);
    game.wait(3);
    assert_eq!(foes_named(&mut game, person).len(), 1);
    session_of(&mut game).hero.gold = 1000;
    assert!(session_of(&mut game).pay_fine(city));
    game.wait(3);
    assert!(foes_named(&mut game, person).is_empty());
    assert!(!game.session().is_knocked_out(person));
}

#[test]
fn a_broken_lock_only_counts_when_somebody_is_awake_to_see_it() {
    let spot = STRONGBOXES[1];
    let city = spot.place().court().expect("a law");
    for (hour, is_seen) in [(3.0, false), (12.0, true)] {
        let mut game = Game::start(if is_seen { "seen" } else { "unseen" });
        game.begin();
        let mut session = session_of(&mut game);
        session.hero.skills.insert(SkillId::Lockpicking, 1);
        let goal = Goal {
            area: spot.area(),
            tile: spot.tile(),
            place: spot.place(),
        };
        travel_to(&mut game, goal);
        skip_to_hour(&mut game, hour);
        game.press(KeyCode::KeyE);
        assert!(game.session().is_cracked(spot.place()));
        // Whoever stands by speaks up as soon as the hero looks up from the box.
        game.press(KeyCode::Enter);
        let bounty = game.session().bounty_in(city);
        assert_eq!(bounty > 0, is_seen, "at {hour}");
    }
}
