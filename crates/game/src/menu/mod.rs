//! Menus: a page is open or the world runs, never both.

mod dialogue;
mod faces;
mod guilds;
mod law;
mod map;
mod pack;
mod pages;
mod parts;
mod quest_log;
mod rest;
mod roadside;
mod skills;
mod stables;
mod view;

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::hero::{Class, Gender, Hero, Race};
use emberfall_core::law::Crime;
use emberfall_core::places::PlaceId;
use emberfall_core::world::tile_centre;

pub use guilds::promotion;
pub use law::wanted;
pub use map::{cut, fog};
pub use pack::at_hand;
use pages::Draft;
pub use pages::{Action, Moment, Page, Scale, Slotted};
pub use parts::{slot_content, slot_frame};
pub use quest_log::{next_chapter, task as describe_task};

use crate::controls::{Bindings, Control, Controls};
use crate::foes::Foe;
use crate::hud::Toasts;
use crate::settings::Settings;
use crate::terrain::Picked;
use crate::travel::Journey;
use crate::watch::Trouble;
use crate::{Dice, Saves, Scene, Session, Slot};

/// The open page, if any. Gameplay pauses while there is one.
#[derive(Resource, Default)]
pub struct Menu(Option<Page>);

impl Menu {
    pub fn page(&self) -> Option<&Page> {
        self.0.as_ref()
    }

    pub fn open(&mut self, page: Page) {
        self.0 = Some(page);
    }

    pub fn close(&mut self) {
        self.0 = None;
    }
}

#[derive(Resource, Default)]
struct CreatedHero(Draft);

/// The player picked a menu row.
#[derive(Message)]
pub struct Chosen(pub Action);

pub fn is_closed(menu: Res<Menu>) -> bool {
    menu.0.is_none()
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Menu>()
        .init_resource::<CreatedHero>()
        .init_resource::<view::Shown>()
        .add_message::<Chosen>()
        .add_observer(view::hover)
        .add_observer(view::click)
        .add_systems(Startup, (load_keys, load_settings))
        .add_systems(OnEnter(Scene::Title), |mut menu: ResMut<Menu>| {
            menu.open(Page::Title);
        })
        .add_systems(OnEnter(Scene::World), |mut menu: ResMut<Menu>| menu.close())
        .add_systems(
            PreUpdate,
            (
                view::navigate.run_if(not(is_closed)),
                view::type_name,
                take_all.run_if(in_state(Scene::World)),
                shortcuts.run_if(in_state(Scene::World)),
                // Later than the shortcuts, so that a newly assigned key does nothing yet.
                assign_key,
                carry_out,
                conclude.run_if(resource_changed::<Menu>),
                view::draw,
                view::highlight,
                view::follow,
                faces::move_faces,
            )
                .chain()
                .after(bevy::input::InputSystems),
        );
}

fn load_keys(saves: Res<Saves>, mut bindings: ResMut<Bindings>, mut menu: ResMut<Menu>) {
    match saves.read_keys() {
        Ok(Some(saved)) => *bindings = saved,
        Ok(None) => {}
        Err(problem) => notify(
            &mut menu,
            &format!("Your keys could not be loaded, so the defaults apply.\n{problem}"),
        ),
    }
}

fn load_settings(saves: Res<Saves>, mut settings: ResMut<Settings>, mut menu: ResMut<Menu>) {
    match saves.read_settings() {
        Ok(Some(saved)) => *settings = saved,
        Ok(None) => {}
        Err(problem) => notify(
            &mut menu,
            &format!("Your settings could not be loaded, so the defaults apply.\n{problem}"),
        ),
    }
}

/// Assigns the next key pressed while a page waits for it.
fn assign_key(
    mut typed: MessageReader<KeyboardInput>,
    saves: Res<Saves>,
    mut bindings: ResMut<Bindings>,
    mut menu: ResMut<Menu>,
) {
    let Some(&Page::PressKey(control)) = menu.page() else {
        typed.clear();
        return;
    };
    for key in typed.read() {
        if key.state != ButtonState::Pressed || key.repeat {
            continue;
        }
        if key.key_code == KeyCode::Escape {
            menu.open(Page::Keys);
            break;
        }
        if bindings.assign(control, key.key_code, &key.logical_key) {
            menu.open(Page::Keys);
            keep_keys(&saves, &bindings, &mut menu);
            break;
        }
    }
    typed.clear();
}

fn keep_keys(saves: &Saves, bindings: &Bindings, menu: &mut Menu) {
    if let Err(problem) = saves.write_keys(bindings) {
        notify(
            menu,
            &format!("The keys work now but will be forgotten when you quit.\n{problem}"),
        );
    }
}

fn keep_settings(saves: &Saves, settings: &Settings, menu: &mut Menu) {
    if let Err(problem) = saves.write_settings(settings) {
        notify(
            menu,
            &format!("The settings work now but will be forgotten when you quit.\n{problem}"),
        );
    }
}

/// The key that opened a body also empties it. As that can close the page, the key must not go on
/// to whatever stands beside the body.
fn take_all(
    bindings: Res<Bindings>,
    menu: Res<Menu>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut chosen: MessageWriter<Chosen>,
) {
    if let Some(Page::Remains(id)) = menu.page()
        && keys.clear_just_pressed(bindings.code(Control::Interact))
    {
        chosen.write(Chosen(Action::TakeAll(*id)));
    }
}

/// Keys that open and close pages during play.
fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Controls,
    mut menu: ResMut<Menu>,
    mut chosen: MessageWriter<Chosen>,
) {
    // Neither death nor the watch can be waved away, and robbers cannot either.
    if matches!(
        menu.page(),
        Some(Page::Dead | Page::Beaten(_) | Page::Arrest(_) | Page::Robbers(_) | Page::PressKey(_))
    ) {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        if menu.0.is_some() {
            menu.close();
        } else {
            menu.open(Page::Pause);
        }
        return;
    }
    for (control, action) in [
        (Control::Save, Action::Save),
        (Control::Minimap, Action::ToggleMinimap),
        (Control::Quests, Action::ToggleGoal),
    ] {
        if controls.just_pressed(control) && menu.0.is_none() {
            chosen.write(Chosen(action));
            return;
        }
    }
    for (control, page) in [
        (Control::Pack, Page::Pack),
        (Control::Skills, Page::Skills),
        (Control::Journal, Page::Journal),
        (Control::Map, Page::Map(pages::Scale::Surroundings)),
    ] {
        if !controls.just_pressed(control) {
            continue;
        }
        let is_map = |page: &Page| matches!(page, Page::Map(_) | Page::Waylights);
        let is_log = |page: &Page| matches!(page, Page::Journal | Page::FinishedQuests);
        if menu.page().is_some_and(|open| {
            *open == page || is_map(open) && is_map(&page) || is_log(open) && is_log(&page)
        }) {
            menu.close();
        } else if matches!(
            menu.page(),
            None | Some(
                Page::Pack
                    | Page::ChooseWeapon(_)
                    | Page::ChooseUsable(_)
                    | Page::Skills
                    | Page::Skill(_)
                    | Page::Journal
                    | Page::FinishedQuests
                    | Page::Entry(_)
                    | Page::History(_)
                    | Page::Guilds
                    | Page::Guild(_)
                    | Page::Item(_)
                    | Page::Map(_)
                    | Page::Waylights
            )
        ) {
            menu.open(page);
        }
    }
}

fn after<T: Copy + PartialEq, const N: usize>(all: [T; N], current: T) -> T {
    let now = all.iter().position(|item| *item == current).unwrap_or(0);
    all[(now + 1) % N]
}

fn carry_out(
    mut commands: Commands,
    mut chosen: MessageReader<Chosen>,
    mut menu: ResMut<Menu>,
    mut draft: ResMut<CreatedHero>,
    mut session: Option<ResMut<Session>>,
    saves: Res<Saves>,
    mut toasts: ResMut<Toasts>,
    mut scene: ResMut<NextState<Scene>>,
    mut exit: MessageWriter<AppExit>,
    mut settings: ResMut<Settings>,
    mut bindings: ResMut<Bindings>,
    mut dice: Option<ResMut<Dice>>,
    mut journey: ResMut<Journey>,
    mut trouble: ResMut<Trouble>,
    foes: Query<&Foe>,
) {
    for Chosen(action) in chosen.read() {
        // Redraw even if the page stays the same: its contents may have changed.
        menu.set_changed();
        match action {
            Action::Open(page) => {
                if matches!(page, Page::Create(_)) {
                    draft.0 = Draft::default();
                }
                menu.open(page.clone());
            }
            Action::Close => menu.close(),
            Action::NextGender => draft.0.gender = after(Gender::ALL, draft.0.gender),
            Action::NextRace => draft.0.race = after(Race::ALL, draft.0.race),
            Action::NextClass => draft.0.class = after(Class::ALL, draft.0.class),
            Action::Begin(slot) => {
                let Draft {
                    name,
                    gender,
                    race,
                    class,
                } = draft.0.clone();
                let hero = Hero::new(name.trim().into(), gender, race, class);
                // Only the variety of the seed matters, so its low bits are enough.
                let seed = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |elapsed| elapsed.as_nanos() as u64);
                let adventure = Adventure::new(seed, hero);
                // Saved at once, so the slot is taken from the first moment on.
                match saves.write(*slot, &adventure) {
                    Ok(()) => {
                        let next = Scene::Awakening;
                        enter(&mut commands, &mut scene, next, *slot, adventure);
                    }
                    Err(problem) => notify(&mut menu, &problem),
                }
            }
            Action::Load(slot) => load(&mut commands, &mut scene, &mut menu, &saves, *slot),
            Action::Delete(slot) => match saves.delete(*slot) {
                Ok(()) => menu.open(Page::Title),
                Err(problem) => notify(&mut menu, &problem),
            },
            Action::Exit => {
                exit.write(AppExit::Success);
            }
            Action::ChangeMusic => {
                settings.music = settings.music.next();
                keep_settings(&saves, &settings, &mut menu);
            }
            Action::ChangeSounds => {
                settings.sounds = settings.sounds.next();
                keep_settings(&saves, &settings, &mut menu);
            }
            Action::ToggleFullscreen => {
                settings.fullscreen = !settings.fullscreen;
                keep_settings(&saves, &settings, &mut menu);
            }
            Action::ToggleMinimap => {
                settings.minimap = !settings.minimap;
                keep_settings(&saves, &settings, &mut menu);
            }
            Action::ToggleGoal => {
                settings.goal = !settings.goal;
                keep_settings(&saves, &settings, &mut menu);
            }
            Action::ToggleAutosave => {
                settings.autosave = !settings.autosave;
                keep_settings(&saves, &settings, &mut menu);
            }
            Action::ResetKeys => {
                *bindings = Bindings::default();
                keep_keys(&saves, &bindings, &mut menu);
            }
            Action::LeaveToTitle => leave(&mut commands, &mut scene),
            _ => {
                let Some(session) = &mut session else {
                    continue;
                };
                match action {
                    Action::Save => match saves.write(session.slot, session) {
                        Ok(()) => {
                            toasts.push("Saved");
                            menu.close();
                        }
                        Err(problem) => notify(&mut menu, &problem),
                    },
                    // Leaving without a save would lose progress, so a failure keeps us here.
                    Action::SaveAndLeave => match saves.write(session.slot, session) {
                        Ok(()) => leave(&mut commands, &mut scene),
                        Err(problem) => notify(&mut menu, &problem),
                    },
                    Action::Reload => {
                        load(&mut commands, &mut scene, &mut menu, &saves, session.slot);
                    }
                    Action::Revive => {
                        session.revive();
                        scene.set(Scene::Loading);
                    }
                    Action::Rest(bedding, until) => {
                        // The world has moved on while the hero slept, so it is set up anew.
                        if session.rest(*bedding, *until) {
                            menu.close();
                            scene.set(Scene::Loading);
                        }
                    }
                    Action::BuyHorse(breed, post) => {
                        if session.buy_horse(*breed, tile_centre(*post)) {
                            let name = breed.name().to_lowercase();
                            toasts.push(format!("The {name} is yours. It waits at the post"));
                            menu.close();
                        }
                    }
                    Action::FetchHorse(post) => {
                        if session.fetch_horse(tile_centre(*post)) {
                            toasts.push("A boy rides off, and is back before you have sat down");
                            menu.close();
                        }
                    }
                    Action::Accept(quest) => {
                        if session.accept(*quest) {
                            toasts.push(format!("New quest: {}", quest.info().title));
                        }
                        menu.close();
                    }
                    Action::Travel(city) => {
                        let Some(way) = session.way_by_light(*city) else {
                            continue;
                        };
                        // Otherwise it would be a way out of every fight.
                        if foes.iter().any(|foe| foe.alert) {
                            toasts.push("Something is at your heels. It would come along");
                        } else {
                            journey.begin_by_light(way);
                        }
                        menu.close();
                    }
                    Action::Follow(quest) => session.tracked = *quest,
                    Action::Take(id, number) => {
                        if let Some(spoil) = session.loot(*id, *number) {
                            toasts.found(spoil);
                        }
                        leave_if_empty(&mut menu, session, *id);
                    }
                    Action::TakeAll(id) => {
                        for spoil in session.loot_all(*id) {
                            toasts.found(spoil);
                        }
                        leave_if_empty(&mut menu, session, *id);
                    }
                    Action::Buy(ware) => {
                        session.buy(*ware);
                    }
                    Action::Sell(weapon) => {
                        session.hero.sell_weapon(*weapon);
                    }
                    Action::SellTrophies(trophy) => {
                        session.hero.sell_trophies(*trophy);
                    }
                    Action::Improve(weapon) => {
                        session.hero.improve_weapon(*weapon);
                    }
                    Action::OrderCoat => {
                        session.hero.order_coat();
                    }
                    Action::Equip(weapon) => {
                        session.hero.equip(*weapon);
                    }
                    Action::Arm(slot, weapon) => {
                        session.hero.arm(*slot, *weapon);
                        menu.open(Page::Pack);
                    }
                    Action::Put(slot, usable) => {
                        session.hero.belt.put(*slot, *usable);
                        menu.open(Page::Pack);
                    }
                    Action::DrinkHealth => {
                        session.hero.drink_health();
                    }
                    Action::DrinkMana => {
                        session.hero.drink_mana();
                    }
                    Action::EatApple => {
                        session.hero.eat_apple();
                    }
                    Action::Train(trainer) => {
                        session.train(*trainer);
                    }
                    Action::Learn(teacher) => {
                        if let Some(skill) = session.learn(*teacher) {
                            menu.open(skills::learned(*teacher, skill));
                        }
                    }
                    Action::Deepen(skill) => {
                        session.hero.deepen(*skill);
                    }
                    Action::Steal(person) => {
                        let Some(dice) = &mut dice else { continue };
                        let spoils = session.steal(*person, &mut dice.0);
                        menu.open(skills::stolen(*person, spoils.as_deref(), session));
                    }
                    Action::Rob(person) => {
                        let Some(dice) = &mut dice else { continue };
                        for spoil in session.rob(*person, &mut dice.0).unwrap_or_default() {
                            toasts.found(spoil);
                        }
                        let home = person.info().home;
                        trouble.crimes.push((Crime::Pickpocketing, home));
                        menu.close();
                    }
                    Action::Attack(person) => {
                        trouble.attacked.push(*person);
                        menu.close();
                    }
                    Action::PayFine(city) => {
                        if session.pay_fine(*city) {
                            trouble.news.push(off_the_list(*city));
                        }
                        menu.close();
                    }
                    Action::Bribe(city) => {
                        if session.bribe(*city) {
                            trouble.news.push(off_the_list(*city));
                        }
                        menu.close();
                    }
                    Action::Resist(city) => {
                        trouble.charge(session, Crime::Resistance, *city);
                        menu.close();
                    }
                    Action::GoToCell(city) => {
                        session.imprison(*city);
                        scene.set(Scene::Loading);
                    }
                    Action::SitItOut => {
                        if let Some(city) = session.prisoner_of() {
                            session.serve_sentence();
                            trouble.news.push(off_the_list(city));
                            scene.set(Scene::Loading);
                        }
                    }
                    Action::BreakOut => {
                        if let Some(charge) = session.break_out() {
                            trouble.news.push(charge.to_string());
                            scene.set(Scene::Loading);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn off_the_list(city: PlaceId) -> String {
    format!("Your name is off the list in {}", city.info().name)
}

/// There is no point in looking at a body with nothing on it.
fn leave_if_empty(menu: &mut Menu, adventure: &Adventure, id: u32) {
    let body = adventure.body(id);
    if !body.is_some_and(|body| adventure.is_worth_searching(body)) {
        menu.close();
    }
}

/// Finishes a task as soon as the last of it is on screen, so that closing the page early cannot
/// lose it. Doing that again for a redrawn page changes nothing.
fn conclude(menu: Res<Menu>, session: Option<ResMut<Session>>, mut toasts: ResMut<Toasts>) {
    let Some(mut session) = session else { return };
    let Some((moment, reply)) = menu.page().and_then(dialogue::concludes) else {
        return;
    };
    let Moment { quest, stage, task } = moment;
    if session.journal.stage(quest) != Some(stage) {
        return;
    }
    let progress = session.complete(quest, task, reply);
    toasts.progress(&progress, session.hero.level);
}

fn load(
    commands: &mut Commands,
    scene: &mut NextState<Scene>,
    menu: &mut Menu,
    saves: &Saves,
    slot: Slot,
) {
    match saves.read(slot) {
        Ok(Some(adventure)) => enter(commands, scene, Scene::Loading, slot, adventure),
        Ok(None) => notify(menu, "There is no save for this hero."),
        Err(problem) => notify(menu, &problem),
    }
}

fn enter(
    commands: &mut Commands,
    scene: &mut NextState<Scene>,
    next: Scene,
    slot: Slot,
    adventure: Adventure,
) {
    commands.insert_resource(Session { adventure, slot });
    commands.insert_resource(Picked::default());
    commands.insert_resource(Trouble::default());
    scene.set(next);
}

/// Shows a message on top of the current page and returns to it afterwards.
fn notify(menu: &mut Menu, text: &str) {
    let back = menu.0.take().map(Box::new);
    menu.open(Page::Notice(text.into(), back));
}

fn leave(commands: &mut Commands, scene: &mut NextState<Scene>) {
    commands.remove_resource::<Session>();
    scene.set(Scene::Title);
}
