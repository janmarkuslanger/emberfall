//! Plays the real game without a window, through the keyboard and mouse only.

use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input::{ButtonState, InputPlugin};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use emberfall::{Control, EmberfallPlugin, Foe, Menu, Page, Player, Saves, Scene, Session, Slot};
use emberfall_core::foe::FoeKind;
use emberfall_core::hero::Class;
use emberfall_core::people::PersonId;
use emberfall_core::places::PlaceId;
use emberfall_core::quest::{QuestId, QuestState};
use emberfall_core::world::{
    AreaId, AreaMap, BuildingId, PropKind, nearest_village, refuge, tile_centre,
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

    fn mouse(&mut self, state: ButtonState) {
        self.app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window: Entity::PLACEHOLDER,
        });
        self.wait(1);
    }

    /// Creates the default hero, a swordsman, and enters the world.
    fn begin(&mut self) {
        self.begin_as(Class::Swordsman);
    }

    fn begin_as(&mut self, class: Class) {
        assert_eq!(self.page(), Some(Page::Title));
        // The title lists the slots; move down to the first empty one.
        let slot = Slot::ALL
            .into_iter()
            .position(|slot| self.saves.read(slot).unwrap().is_none())
            .expect("an empty slot");
        (0..slot).for_each(|_| self.press(KeyCode::ArrowDown));
        self.press(KeyCode::Enter);
        assert_eq!(self.page(), Some(Page::Create(Slot::ALL[slot])));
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
        assert_eq!(self.scene(), Scene::World);
        assert_eq!(self.session().hero.class, class);
        assert_eq!(self.page(), None);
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
        let here = AreaMap::generate(session.seed, session.area);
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
        let wolf = Foe::new(FoeKind::Wolf, at.truncate());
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
    assert_eq!(game.page(), Some(Page::Offer(QuestId::WolvesAtTheGate)));
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), None);
    assert_eq!(game.session().tracked, Some(QuestId::WolvesAtTheGate));

    (0..5).for_each(|_| game.slay_wolf());
    assert!(game.session().journal.is_ready(QuestId::WolvesAtTheGate));

    let gold = game.session().hero.gold;
    game.press(KeyCode::KeyE);
    game.press(KeyCode::Enter);
    assert_eq!(game.page(), Some(Page::Thanks(QuestId::WolvesAtTheGate)));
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
    game.app.world_mut().resource_mut::<Session>().hero.health = 80.0;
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
    assert!(!is_dashing(&mut game, KeyCode::KeyK));

    game.press(KeyCode::Escape);
    (0..3).for_each(|_| game.press(KeyCode::ArrowDown));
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
    game.press(KeyCode::KeyK);
    assert_eq!(game.page(), Some(Page::Keys));
    game.press(KeyCode::Escape);
    assert_eq!(game.page(), None);
    assert!(is_dashing(&mut game, KeyCode::KeyK));
    assert!(!is_dashing(&mut game, KeyCode::ShiftLeft));

    let mut again = Game::start_with(game.saves.clone());
    again.begin();
    assert!(is_dashing(&mut again, KeyCode::KeyK));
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

#[test]
fn a_farmhouse_opens_to_the_country() {
    let mut game = Game::start("farm");
    game.begin();
    let house = BuildingId::find(PlaceId::GoldenfieldFarm, PropKind::House).unwrap();
    game.pass_door_to(AreaId::Interior(house));
    game.pass_door_to(AreaId::Outdoors);
}
