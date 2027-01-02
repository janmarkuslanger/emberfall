//! What each menu page says and offers, as plain data.

use std::iter;

use emberfall_core::adventure::{Adventure, Spoil, Ware};
use emberfall_core::belt::Usable;
use emberfall_core::daytime::Bedding;
use emberfall_core::guild::GuildId;
use emberfall_core::hero::{Attributes, Class, Gender, Hero, Race};
use emberfall_core::horse::Breed;
use emberfall_core::items::{Icon, ItemId};
use emberfall_core::people::PersonId;
use emberfall_core::places::PlaceId;
use emberfall_core::quest::{Clue, QuestId, Task};
use emberfall_core::remains::Trophy;
use emberfall_core::skill::SkillId;
use emberfall_core::weapon::WeaponId;
use emberfall_core::world::{Region, Signpost};

use super::{dialogue, guilds, law, pack, quest_log, rest, roadside, skills, stables};
use crate::controls::{Bindings, Control};
use crate::hud::next_step;
use crate::settings::Settings;
use crate::storage::Slot;

pub const SLOTS_IN_A_ROW: usize = 9;

/// What was found in a slot: a hero, nothing, or a file that cannot be read.
pub type Saved = Result<Option<Adventure>, String>;

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Title,
    /// Creates the hero for an empty slot.
    Create(Slot),
    /// Shows who is in a slot.
    Hero(Slot),
    /// Asks which hero to delete.
    ChooseDelete,
    ConfirmDelete(Slot),
    Pause,
    Dead,
    /// The hero has lost against people from a town. The watch of a city takes over.
    Beaten(PlaceId),
    /// The watch of a city wants something from the hero.
    Arrest(PlaceId),
    /// Locked up.
    Cell,
    /// Robbers want something from the hero, in some part of the country.
    Robbers(Region),
    /// Somebody who sells things on the way, and a number that decides what they say.
    Pedlar(Region, usize),
    /// Somebody who lies by the way.
    Wounded,
    /// Asks whether the hero really wants to attack somebody.
    Attack(PersonId),
    /// Somebody who was knocked out.
    Unconscious(PersonId),
    Pack,
    /// What belongs into one of the two slots for weapons, by its number.
    ChooseWeapon(usize),
    /// What belongs into one of the four slots for things to use, by its number.
    ChooseUsable(usize),
    Skills,
    /// One skill, with everything it can become.
    Skill(SkillId),
    /// The quests that are under way.
    Journal,
    /// Those that are over.
    FinishedQuests,
    /// One quest of the log in full.
    Entry(QuestId),
    /// What was said in the course of a quest.
    History(QuestId),
    /// Every guild the hero has heard of.
    Guilds,
    /// The ranks of one guild.
    Guild(GuildId),
    Map(Scale),
    /// The cities that the hero can travel to by waylight.
    Waylights,
    Talk(PersonId),
    /// Somebody who is asleep.
    Asleep(PersonId),
    Signpost(Signpost),
    /// How long to sleep or wait.
    Rest(Bedding),
    /// A quest on offer, from a line of the conversation on.
    Offer(QuestId, usize),
    /// A conversation about a quest, from a line on.
    Said(Moment, usize),
    /// Somebody who has run after the hero, from a line on.
    Runner(QuestId, usize, usize),
    /// The answer to a reply of the hero.
    Answer(Moment, usize),
    /// The result of examining something.
    Found(Moment),
    /// Something that a quest begins with.
    Find(QuestId),
    /// What is written on it.
    Read(QuestId),
    /// A body to take things from, by its number.
    Remains(u32),
    Reward(QuestId),
    /// Something from the pack, to look at or to read.
    Item(ItemId),
    Shop(PersonId),
    /// Improving weapons with someone who knows about them.
    Forge(PersonId),
    /// What the hero has taken from somebody, and the page to show after that.
    Taken(Loser, Vec<Spoil>, Option<Box<Page>>),
    /// Buying a horse, and the tile where it is going to wait.
    Stables((i32, i32)),
    /// A message that has to be acknowledged, and the page to show after that.
    Notice(String, Option<Box<Page>>),
    /// Sound, window and keys.
    Settings,
    /// Lists the controls and their keys.
    Keys,
    /// Waits for the key to assign.
    PressKey(Control),
}

/// Whose things the hero has taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loser {
    Person(PersonId),
    /// Whoever locks their things up in the strongbox of a place.
    Strongbox(PlaceId),
}

/// How much of the country the map shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Surroundings,
    World,
}

/// A task of a quest at the stage it belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Moment {
    pub quest: QuestId,
    pub stage: usize,
    pub task: usize,
}

impl Moment {
    pub fn task(self) -> Option<&'static Task> {
        self.quest
            .info()
            .stages
            .get(self.stage)?
            .tasks
            .get(self.task)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Open(Page),
    Close,
    NextGender,
    NextRace,
    NextClass,
    Begin(Slot),
    Load(Slot),
    /// Goes back to the last save of the running adventure.
    Reload,
    Delete(Slot),
    Save,
    SaveAndLeave,
    LeaveToTitle,
    Exit,
    Revive,
    /// Sleeps until an hour of the day.
    Rest(Bedding, u32),
    Accept(QuestId),
    /// Goes to a city by waylight.
    Travel(PlaceId),
    /// Follows a quest, or else the main story, wherever that goes on.
    Follow(Option<QuestId>),
    /// One thing on a body: the number of the body, and that of the thing.
    Take(u32, usize),
    TakeAll(u32),
    Buy(Ware),
    Sell(WeaponId),
    /// Everything of a kind.
    SellTrophies(Trophy),
    Improve(WeaponId),
    OrderCoat,
    /// Pays for a horse, or for having one's own brought, to a tile.
    BuyHorse(Breed, (i32, i32)),
    FetchHorse((i32, i32)),
    Equip(WeaponId),
    /// Puts a weapon into one of the two slots for them.
    Arm(usize, WeaponId),
    /// Fills one of the slots for things to use, or empties it.
    Put(usize, Option<Usable>),
    DrinkHealth,
    DrinkMana,
    EatApple,
    /// Learns the skill a person teaches.
    Learn(PersonId),
    Deepen(SkillId),
    Steal(PersonId),
    /// Empties the pockets of somebody who was knocked out.
    Rob(PersonId),
    Attack(PersonId),
    /// Pays the watch of a city what the hero owes.
    PayFine(PlaceId),
    /// Lets the thieves' guild take care of it.
    Bribe(PlaceId),
    /// Raises a hand against the watch of a city.
    Resist(PlaceId),
    GoToCell(PlaceId),
    PayRobbers,
    RefuseRobbers,
    FightRobbers,
    /// Helps whoever lies by the way.
    Tend,
    SitItOut,
    BreakOut,
    Train(PersonId),
    ChangeMusic,
    ChangeSounds,
    ToggleFullscreen,
    ToggleMinimap,
    ToggleGoal,
    ToggleAutosave,
    ResetKeys,
}

/// The hero being created.
#[derive(Clone, Debug)]
pub struct Draft {
    pub name: String,
    pub gender: Gender,
    pub race: Race,
    pub class: Class,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            name: String::new(),
            gender: Gender::Female,
            race: Race::Human,
            class: Class::Swordsman,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Picture {
    Hero(Gender, Race, Class),
    Map(Scale),
    Clue(Clue),
    Item(Icon),
    Skill(SkillId),
    Guild(GuildId),
}

/// Something said aloud, shown with the face and name of whoever says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Speech {
    pub speaker: Speaker,
    pub name: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Speaker {
    Person(PersonId),
    Hero(Gender, Race, Class),
}

/// Something to read, paragraph by paragraph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prose {
    /// Says what the following paragraphs are about.
    Heading,
    Told,
    /// The words of somebody with a name.
    Said(&'static str),
    /// The words of the hero.
    Answered,
}

/// One line of a menu. Without an action it is only information.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub text: String,
    /// More about it in small letters.
    pub detail: String,
    /// Whether the point in front of the text is filled, where only one of several lines can be
    /// chosen.
    pub point: Option<bool>,
    pub prose: Option<Prose>,
    /// A picture in front of the text.
    pub icon: Option<Thing>,
    pub action: Option<Action>,
    /// Drawn as a slot of the pack instead of a line. The text is shown while it is selected.
    pub slot: Option<Slotted>,
    /// Stands out from other information.
    pub is_bright: bool,
}

impl Row {
    /// Whether the cursor stops here. Things in the pack say what they are, even if there is
    /// nothing to do with them, and so do the things of other people. Paragraphs are scrolled
    /// through one by one.
    pub fn can_be_selected(&self) -> bool {
        self.action.is_some()
            || self.slot.is_some() && !self.text.is_empty()
            || self.icon.is_some()
            || self.prose.is_some_and(|prose| prose != Prose::Heading)
    }
}

/// What a slot of the pack holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slotted {
    pub thing: Thing,
    /// Shown when there can be several.
    pub count: Option<u32>,
    /// In use right now, or worth a look.
    pub is_marked: bool,
    /// Not there yet.
    pub is_faint: bool,
    /// The key that uses it.
    pub key: Option<Control>,
    /// Belongs to the slots that can be reached without opening the pack.
    pub is_at_hand: bool,
}

impl Slotted {
    pub fn new(thing: Thing) -> Self {
        Self {
            thing,
            count: None,
            is_marked: false,
            is_faint: false,
            key: None,
            is_at_hand: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    Nothing,
    Weapon(WeaponId),
    HealthPotion,
    ManaPotion,
    Apple,
    Rope,
    Item(Icon),
    Trophy(Trophy),
    Skill(SkillId),
    Gold,
    EmberOre,
    Hide,
}

impl From<Spoil> for Thing {
    fn from(spoil: Spoil) -> Self {
        match spoil {
            Spoil::Gold(_) => Self::Gold,
            Spoil::HealthPotions(_) => Self::HealthPotion,
            Spoil::ManaPotions(_) => Self::ManaPotion,
            Spoil::Ore(_) => Self::EmberOre,
            Spoil::Hides(_) => Self::Hide,
            Spoil::Trophies(trophy, _) => Self::Trophy(trophy),
            Spoil::Weapon(weapon) => Self::Weapon(weapon),
        }
    }
}

impl From<Ware> for Thing {
    fn from(ware: Ware) -> Self {
        match ware {
            Ware::HealthPotion => Self::HealthPotion,
            Ware::ManaPotion => Self::ManaPotion,
            Ware::Weapon(weapon) => Self::Weapon(weapon),
        }
    }
}

/// One of several pages that are a step to the side from each other.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub label: String,
    pub page: Page,
    pub is_open: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub title: String,
    pub tabs: Vec<Tab>,
    pub body: String,
    /// A conversation in the order it is spoken. Rows are aligned to the left below it.
    pub speeches: Vec<Speech>,
    /// Who the hero is speaking with, also while only the hero says something.
    pub partner: Option<PersonId>,
    pub rows: Vec<Row>,
    /// The row that is highlighted at first, if it is not the first one.
    pub start: Option<usize>,
    pub picture: Option<Picture>,
    /// Something written, shown on paper.
    pub paper: String,
    /// Whether rows are text to read, aligned to the left.
    pub is_prose: bool,
}

impl View {
    pub(super) fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            ..Self::default()
        }
    }

    /// In a conversation with somebody.
    pub(super) fn with(mut self, person: PersonId) -> Self {
        self.partner = Some(person);
        self
    }

    pub(super) fn person_says(mut self, person: PersonId, text: &str) -> Self {
        self.partner = Some(person);
        let info = person.info();
        self.speeches.push(Speech {
            speaker: Speaker::Person(person),
            name: format!("{}, {}", info.name, info.role),
            text: text.into(),
        });
        self
    }

    pub(super) fn hero_says(mut self, hero: &Hero, text: &str) -> Self {
        self.speeches.push(Speech {
            speaker: Speaker::Hero(hero.gender, hero.race, hero.class),
            name: format!("{} (you)", hero.name),
            text: text.into(),
        });
        self
    }

    pub(super) fn row(mut self, text: impl Into<String>, action: Action) -> Self {
        self.rows.push(Row {
            text: text.into(),
            action: Some(action),
            ..Row::default()
        });
        self
    }

    pub(super) fn slot(
        mut self,
        text: impl Into<String>,
        slot: Slotted,
        action: Option<Action>,
    ) -> Self {
        self.rows.push(Row {
            text: text.into(),
            action,
            slot: Some(slot),
            ..Row::default()
        });
        self
    }

    pub(super) fn highlight(self, text: impl Into<String>) -> Self {
        self.note(text).brightly()
    }

    pub(super) fn note(mut self, text: impl Into<String>) -> Self {
        self.rows.push(Row {
            text: text.into(),
            ..Row::default()
        });
        self
    }

    /// Puts a picture in front of the last row.
    pub(super) fn showing(mut self, thing: impl Into<Thing>) -> Self {
        if let Some(row) = self.rows.last_mut() {
            row.icon = Some(thing.into());
        }
        self
    }

    /// Makes the last row stand out.
    pub(super) fn brightly(mut self) -> Self {
        if let Some(row) = self.rows.last_mut() {
            row.is_bright = true;
        }
        self
    }

    /// A paragraph to read.
    pub(super) fn prose(mut self, prose: Prose, text: impl Into<String>) -> Self {
        self.rows.push(Row {
            text: text.into(),
            prose: Some(prose),
            ..Row::default()
        });
        self
    }
}

/// Pages that belong to the title screen, where no adventure is running.
pub fn front_page(
    page: &Page,
    draft: &Draft,
    read: impl Fn(Slot) -> Saved,
    bindings: &Bindings,
    settings: &Settings,
) -> View {
    match page {
        Page::Create(slot) => create(*slot, draft),
        Page::Hero(slot) => hero(*slot, &read(*slot)),
        Page::ChooseDelete => choose_delete(read),
        Page::ConfirmDelete(slot) => {
            let name = match read(*slot) {
                Ok(Some(saved)) => saved.hero.name,
                _ => "This hero".into(),
            };
            View::new(
                "Farewell?",
                format!("{name} and everything they have achieved will be gone for good."),
            )
            .row("Keep", Action::Open(Page::Hero(*slot)))
            .row("Delete for good", Action::Delete(*slot))
        }
        Page::Notice(text, next) => notice(text, next.as_deref()),
        Page::Settings => choices(settings, Page::Title),
        Page::Keys => keys(bindings),
        Page::PressKey(control) => press_key(*control, bindings),
        _ => title(read),
    }
}

fn title(read: impl Fn(Slot) -> Saved) -> View {
    let view = View::new(
        "EMBERFALL",
        "Snow falls on old stones. Something stirs above them.",
    );
    let mut is_any_taken = false;
    let mut view = Slot::ALL
        .into_iter()
        .fold(view, |view, slot| match occupant(&read(slot)) {
            Some(name) => {
                is_any_taken = true;
                view.row(name, Action::Open(Page::Hero(slot)))
            }
            None => view.row("- New hero -", Action::Open(Page::Create(slot))),
        });
    if is_any_taken {
        view = view.row("Delete a hero", Action::Open(Page::ChooseDelete));
    }
    view.row("Settings", Action::Open(Page::Settings))
        .row("Quit", Action::Exit)
}

fn choose_delete(read: impl Fn(Slot) -> Saved) -> View {
    let view = View::new("Delete a Hero", "Who shall be forgotten?");
    Slot::ALL
        .into_iter()
        .fold(view, |view, slot| match occupant(&read(slot)) {
            Some(name) => view.row(name, Action::Open(Page::ConfirmDelete(slot))),
            None => view,
        })
        .row("Back", Action::Open(Page::Title))
}

/// How a list names what is in a slot, or `None` if the slot is empty.
fn occupant(saved: &Saved) -> Option<String> {
    match saved {
        Ok(Some(saved)) => Some(summary(&saved.hero)),
        Ok(None) => None,
        Err(_) => Some("Unreadable save".into()),
    }
}

fn summary(hero: &Hero) -> String {
    format!(
        "{}, level {} {} {}",
        hero.name,
        hero.level,
        hero.race.label(),
        hero.class.label()
    )
}

fn hero(slot: Slot, saved: &Saved) -> View {
    let view = match saved {
        Ok(Some(saved)) => {
            let hero = &saved.hero;
            let done = QuestId::ALL
                .into_iter()
                .filter(|quest| saved.journal.is_done(*quest))
                .count();
            let body = format!(
                "{}\n{} gold   {done} / {} quests done",
                summary(hero),
                hero.gold,
                QuestId::ALL.len()
            );
            View {
                picture: Some(Picture::Hero(hero.gender, hero.race, hero.class)),
                ..View::new(&hero.name, body)
            }
            .row("Continue", Action::Load(slot))
        }
        Ok(None) => View::new("Empty", "Nobody is here."),
        Err(problem) => View::new("Unreadable Save", problem),
    };
    // Even a damaged file may be worth rescuing, so nothing is deleted without asking.
    let view = match saved {
        Ok(None) => view,
        _ => view.row("Delete", Action::Open(Page::ConfirmDelete(slot))),
    };
    view.row("Back", Action::Open(Page::Title))
}

fn create(slot: Slot, draft: &Draft) -> View {
    let attributes = Attributes::starting(draft.race, draft.class);
    let weapons = Hero::new(String::new(), draft.gender, draft.race, draft.class).weapons;
    let weapons: Vec<_> = weapons.iter().map(|weapon| weapon.stats().name).collect();
    let body = format!(
        "{}\n\nHealth {}   Mana {}   Strength {}   Speed {}   Spirit {}\nStarts with: {}",
        draft.class.summary(),
        attributes.health,
        attributes.mana,
        attributes.strength,
        attributes.speed,
        attributes.spirit,
        weapons.join(", ")
    );
    let view = View {
        picture: Some(Picture::Hero(draft.gender, draft.race, draft.class)),
        ..View::new("Who Are You?", body)
    }
    .highlight(format!("Your name:  {}_", draft.name))
    .row(
        format!("Gender:  {}", draft.gender.label()),
        Action::NextGender,
    )
    .row(format!("Race:  {}", draft.race.label()), Action::NextRace)
    .row(
        format!("Class:  {}", draft.class.label()),
        Action::NextClass,
    );
    let view = if draft.name.trim().is_empty() {
        view.note("Type a name to begin")
    } else {
        view.row("Begin the adventure", Action::Begin(slot))
    };
    view.row("Back", Action::Open(Page::Title))
}

fn notice(text: &str, next: Option<&Page>) -> View {
    let action = next.map_or(Action::Close, |page| Action::Open(page.clone()));
    View::new("Notice", text).row("Continue", action)
}

fn choices(settings: &Settings, back: Page) -> View {
    let on_or_off = |is_on| if is_on { "on" } else { "off" };
    let window = on_or_off(settings.fullscreen);
    View::new("Settings", "Choose a line to change it.")
        .row(
            format!("Music:  {}", settings.music.label()),
            Action::ChangeMusic,
        )
        .row(
            format!("Sounds:  {}", settings.sounds.label()),
            Action::ChangeSounds,
        )
        .row(format!("Full screen:  {window}"), Action::ToggleFullscreen)
        .row(
            format!("Small map:  {}", on_or_off(settings.minimap)),
            Action::ToggleMinimap,
        )
        .row(
            format!("Way to the goal:  {}", on_or_off(settings.goal)),
            Action::ToggleGoal,
        )
        .row("Keys", Action::Open(Page::Keys))
        .row(
            format!("Autosave:  {}", on_or_off(settings.autosave)),
            Action::ToggleAutosave,
        )
        .row("Back", Action::Open(back))
}

fn keys(bindings: &Bindings) -> View {
    let view = View::new(
        "Keys",
        "Choose a line to change its key. The left mouse button always attacks, the arrow keys always walk, the keys for walking also move through menus, 1-9 pick a weapon and Esc opens the menu.",
    );
    Control::ALL
        .into_iter()
        .fold(view, |view, control| {
            let text = format!("{:<20}{:>14}", control.label(), bindings.label(control));
            view.row(text, Action::Open(Page::PressKey(control)))
        })
        .row("Restore the defaults", Action::ResetKeys)
        .row("Back", Action::Open(Page::Settings))
}

fn press_key(control: Control, bindings: &Bindings) -> View {
    View::new(
        control.label(),
        format!(
            "Press the new key. It is {} now.\nIf something else uses the new key, the two are swapped.",
            bindings.label(control)
        ),
    )
    .note("Not available: Enter, arrows, 1-9, Caps Lock, Fn, Cmd / Windows")
    .row("Cancel (Esc)", Action::Open(Page::Keys))
}

fn waylights(adventure: &Adventure) -> View {
    let cities = adventure.waylights();
    let about = if adventure.aboard().is_some() {
        "The light does not like water. Go ashore first."
    } else if cities.is_empty() {
        "The light only leads to cities that you have entered before, and there is no other yet."
    } else {
        "The light leads to every city that you have entered before. Where do you want to go?"
    };
    let view = View::new("Waylights", about);
    cities
        .into_iter()
        .fold(view, |view, city| {
            view.row(city.info().name, Action::Travel(city))
        })
        .row("Back", Action::Open(Page::Map(Scale::World)))
}

/// What is written on a signpost, one place to a line.
fn boards(signpost: &Signpost) -> View {
    let view = View::new(
        "Signpost",
        format!(
            "{}. Next to every name stands how many paces it is.",
            signpost.region.name()
        ),
    );
    let lines = signpost.boards.iter().flat_map(|board| {
        let headings = [board.heading.label()].into_iter().chain(iter::repeat(""));
        headings.zip(&board.places)
    });
    lines
        .fold(view, |view, (heading, (place, paces))| {
            view.highlight(format!("{heading:<14}{:<24}{paces:>6}", place.info().name))
        })
        .row("Go on", Action::Close)
}

/// Pages shown over a running adventure.
pub fn world_page(
    page: &Page,
    adventure: &Adventure,
    bindings: &Bindings,
    settings: &Settings,
) -> View {
    match page {
        Page::Dead => View::new(
            "You Have Fallen",
            "The cold takes you, but not for long. Villagers can carry you home for a tenth of your gold.",
        )
        .row("Wake up in the nearest village", Action::Revive)
        .row("Load the last save", Action::Reload)
        .row("Leave to title", Action::LeaveToTitle),
        Page::Beaten(city) => law::beaten(*city),
        Page::Arrest(city) => law::arrest(*city, adventure),
        Page::Cell => law::locked_up(adventure),
        Page::Robbers(region) => roadside::robbers(*region, adventure),
        Page::Pedlar(region, pick) => roadside::pedlar(*region, *pick, adventure),
        Page::Wounded => roadside::wounded(adventure),
        Page::Attack(person) => law::attack(*person, adventure),
        Page::Unconscious(person) => law::unconscious(*person, adventure),
        Page::Pack => pack::page(adventure),
        Page::ChooseWeapon(slot) => pack::choose_weapon(*slot, adventure, bindings),
        Page::ChooseUsable(slot) => pack::choose_usable(*slot, adventure, bindings),
        Page::Skills => skills::page(adventure),
        Page::Skill(skill) => skills::skill(*skill, adventure),
        Page::Journal => quest_log::under_way(adventure),
        Page::FinishedQuests => quest_log::finished(adventure),
        Page::Entry(quest) => quest_log::entry(*quest, adventure),
        Page::History(quest) => quest_log::history(*quest, adventure),
        Page::Guilds => guilds::list(adventure),
        Page::Guild(guild) => guilds::page(*guild, adventure),
        Page::Map(scale) => {
            let journal = &adventure.journal;
            let found = PlaceId::ALL.into_iter().filter(|p| journal.is_discovered(*p));
            let mut about = format!("{} of {} places found", found.count(), PlaceId::ALL.len());
            if let Some((what, way, _)) = next_step(adventure) {
                about = format!("{about}\nYour goal: {what}  ({way})");
            }
            let (other, label) = match scale {
                Scale::Surroundings => (Scale::World, "Show the whole world"),
                Scale::World => (Scale::Surroundings, "Show the surroundings"),
            };
            let mut view = View::new("Map", about).row(label, Action::Open(Page::Map(other)));
            if adventure.has_waylight_permit() {
                view = view.row("Travel by waylight", Action::Open(Page::Waylights));
            }
            View {
                picture: Some(Picture::Map(*scale)),
                ..view.row("Close", Action::Close)
            }
        }
        Page::Waylights => waylights(adventure),
        Page::Talk(person) => dialogue::talk(*person, adventure),
        Page::Asleep(person) => rest::asleep(*person, adventure),
        Page::Signpost(signpost) => boards(signpost),
        Page::Rest(bedding) => rest::rest(*bedding, adventure),
        Page::Offer(quest, from) => dialogue::offer(*quest, *from, adventure),
        Page::Said(moment, from) => dialogue::said(*moment, *from, adventure),
        Page::Answer(moment, reply) => dialogue::answer(*moment, *reply, adventure),
        Page::Runner(quest, number, from) => dialogue::runner(*quest, *number, *from, adventure),
        Page::Found(moment) => dialogue::found(*moment, adventure),
        Page::Find(quest) => dialogue::find(*quest),
        Page::Read(quest) => dialogue::read(*quest, adventure),
        Page::Remains(id) => pack::remains(*id, adventure, bindings),
        Page::Reward(quest) => dialogue::reward(*quest, adventure),
        Page::Item(item) => dialogue::item(*item),
        Page::Shop(person) => pack::shop(*person, adventure),
        Page::Forge(person) => pack::forge(*person, adventure),
        Page::Taken(loser, spoils, next) => pack::taken(*loser, spoils, next.as_deref(), adventure),
        Page::Stables(post) => stables::page(*post, adventure),
        Page::Notice(text, next) => notice(text, next.as_deref()),
        Page::Settings => choices(settings, Page::Pause),
        Page::Keys => keys(bindings),
        Page::PressKey(control) => press_key(*control, bindings),
        Page::Pause
        | Page::Title
        | Page::Create(_)
        | Page::Hero(_)
        | Page::ChooseDelete
        | Page::ConfirmDelete(_) => View::new(
            "Paused",
            "Bows and magic aim at the nearest foe; the mouse aims blades.\nAttack with the left mouse button or your key for it.",
        )
        .row("Continue", Action::Close)
        .row("Save", Action::Save)
        .row("Load the last save", Action::Reload)
        .row("Quest log", Action::Open(Page::Journal))
        .row("Settings", Action::Open(Page::Settings))
        .row("Save and leave to title", Action::SaveAndLeave),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::daytime::HOUR;
    use emberfall_core::foe::FoeKind;
    use emberfall_core::quest::Deed;
    use emberfall_core::world::{Board, Heading, Region};

    fn adventure() -> Adventure {
        let hero = Hero::new("Test".into(), Gender::Male, Race::Human, Class::Mage);
        Adventure::new(1, hero)
    }

    fn offers(view: &View, action: &Action) -> bool {
        view.rows
            .iter()
            .any(|row| row.action.as_ref() == Some(action))
    }

    fn open(page: &Page, adventure: &Adventure) -> View {
        world_page(page, adventure, &Bindings::default(), &Settings::default())
    }

    fn front(page: Page, saved: Saved) -> View {
        let read = |_| saved.clone();
        front_page(
            &page,
            &Draft::default(),
            read,
            &Bindings::default(),
            &Settings::default(),
        )
    }

    #[test]
    fn traders_put_their_wares_away_in_the_evening_and_say_so() {
        let mut adventure = adventure();
        let wares = Action::Open(Page::Shop(PersonId::Bram));
        for (hour, is_open) in [(12.0, true), (21.0, false)] {
            adventure.clock = hour * HOUR;
            let view = dialogue::talk(PersonId::Bram, &adventure);
            assert_eq!(offers(&view, &wares), is_open, "at {hour}");
            assert_eq!(view.speeches.len(), if is_open { 1 } else { 2 });
        }
    }

    #[test]
    fn nothing_written_gives_away_who_is_asleep() {
        let mut adventure = adventure();
        adventure.skip_prologue();
        adventure.accept(QuestId::WolvesAtTheGate);
        let mut pages_at = |hour: f32| {
            adventure.clock = hour * HOUR;
            let entry = quest_log::entry(QuestId::WolvesAtTheGate, &adventure);
            (quest_log::under_way(&adventure), entry)
        };
        assert_eq!(pages_at(12.0), pages_at(2.0));
    }

    #[test]
    fn only_empty_slots_take_a_new_hero() {
        let slot = Slot::ALL[0];
        let create = Action::Open(Page::Create(slot));
        let look = Action::Open(Page::Hero(slot));
        assert!(offers(&front(Page::Title, Ok(None)), &create));
        for taken in [Ok(Some(adventure())), Err("damaged".into())] {
            let view = front(Page::Title, taken);
            assert!(!offers(&view, &create));
            assert!(offers(&view, &look));
        }
    }

    #[test]
    fn heroes_are_only_deleted_after_asking() {
        let slot = Slot::ALL[0];
        for saved in [Ok(Some(adventure())), Err("damaged".into())] {
            let view = front(Page::Hero(slot), saved.clone());
            assert!(!offers(&view, &Action::Delete(slot)));
            assert!(offers(&view, &Action::Open(Page::ConfirmDelete(slot))));
            assert_eq!(offers(&view, &Action::Load(slot)), saved.is_ok());
            let view = front(Page::ConfirmDelete(slot), saved);
            assert!(offers(&view, &Action::Delete(slot)));
            // The first row is highlighted, so a hasty Enter must be harmless.
            let first = view.rows[0].action.clone();
            assert_eq!(first, Some(Action::Open(Page::Hero(slot))));
        }
    }

    #[test]
    fn the_title_offers_to_delete_whoever_is_there() {
        let choose = Action::Open(Page::ChooseDelete);
        let confirm = Action::Open(Page::ConfirmDelete(Slot::ALL[0]));
        assert!(!offers(&front(Page::Title, Ok(None)), &choose));
        assert!(!offers(&front(Page::ChooseDelete, Ok(None)), &confirm));
        for taken in [Ok(Some(adventure())), Err("damaged".into())] {
            assert!(offers(&front(Page::Title, taken.clone()), &choose));
            let view = front(Page::ChooseDelete, taken);
            assert!(offers(&view, &confirm));
            assert!(offers(&view, &Action::Open(Page::Title)));
        }
    }

    #[test]
    fn a_hero_needs_a_name() {
        let slot = Slot::ALL[0];
        let mut draft = Draft::default();
        for (name, is_enough) in [("", false), ("  ", false), ("Liv", true)] {
            draft.name = name.into();
            let view = create(slot, &draft);
            assert_eq!(offers(&view, &Action::Begin(slot)), is_enough, "{name:?}");
        }
    }

    #[test]
    fn a_quest_moves_from_offer_to_reward() {
        let mut adventure = adventure();
        adventure.skip_prologue();
        let quest = QuestId::WolvesAtTheGate;
        let offer = Action::Open(Page::Offer(quest, 0));
        let page = Page::Talk(PersonId::Maren);
        assert!(offers(&open(&page, &adventure), &offer));
        adventure.accept(quest);
        assert!(!offers(&open(&page, &adventure), &offer));
        for _ in 0..5 {
            adventure.record(Deed::Killed(FoeKind::Wolf));
        }
        assert!(offers(
            &open(&page, &adventure),
            &Action::Open(Page::Said(
                Moment {
                    quest,
                    stage: 1,
                    task: 0
                },
                0
            ))
        ));
    }

    #[test]
    fn unaffordable_wares_cannot_be_bought() {
        let mut adventure = adventure();
        adventure.hero.gold = 0;
        let view = open(&Page::Shop(PersonId::Bram), &adventure);
        assert!(
            !view
                .rows
                .iter()
                .any(|row| matches!(row.action, Some(Action::Buy(_))))
        );
    }

    #[test]
    fn a_signpost_names_every_place_with_its_direction() {
        let signpost = Signpost {
            tile: (0, 0),
            region: Region::Greenwood,
            boards: vec![
                Board {
                    heading: Heading::NorthEast,
                    places: vec![(PlaceId::GoldenfieldFarm, 115), (PlaceId::Aldermark, 271)],
                },
                Board {
                    heading: Heading::West,
                    places: vec![(PlaceId::Elarion, 1126)],
                },
            ],
        };
        let view = open(&Page::Signpost(signpost), &adventure());
        let lines: Vec<_> = view.rows.iter().map(|row| row.text.as_str()).collect();
        assert_eq!(
            lines,
            [
                "North-east    Goldenfield Farm           115",
                "              Aldermark                  271",
                "West          Elarion                   1126",
                "Go on",
            ]
        );
        assert!(view.body.contains("Greenwood"));
    }

    #[test]
    fn the_fallen_cannot_save_or_walk_on() {
        let view = open(&Page::Dead, &adventure());
        for forbidden in [Action::Save, Action::SaveAndLeave, Action::Close] {
            assert!(!offers(&view, &forbidden));
        }
    }

    #[test]
    fn every_page_can_be_left() {
        let adventure = adventure();
        let mut pages = vec![
            Page::Pause,
            Page::Dead,
            Page::Beaten(PlaceId::Saltmere),
            Page::Arrest(PlaceId::Saltmere),
            Page::Cell,
            Page::Robbers(Region::Meadows),
            Page::Pedlar(Region::Sunscar, 3),
            Page::Wounded,
            Page::Attack(PersonId::Bram),
            Page::Unconscious(PersonId::Bram),
            Page::Pack,
            Page::ChooseWeapon(1),
            Page::ChooseUsable(3),
            Page::Skills,
            Page::Journal,
            Page::FinishedQuests,
            Page::Guilds,
            Page::Map(Scale::World),
            Page::Waylights,
            Page::Stables((70, 50)),
            Page::Settings,
            Page::Keys,
            Page::PressKey(Control::Dash),
        ];
        pages.extend(PersonId::ALL.map(Page::Talk));
        pages.extend(PersonId::ALL.map(Page::Shop));
        pages.extend(QuestId::ALL.map(Page::Entry));
        pages.extend(QuestId::ALL.map(Page::History));
        pages.extend(GuildId::ALL.map(Page::Guild));
        pages.extend(QuestId::ALL.map(|quest| Page::Offer(quest, 0)));
        pages.extend(QuestId::ALL.map(Page::Reward));
        pages.extend(ItemId::ALL.map(Page::Item));
        for quest in QuestId::ALL {
            for (stage, info) in quest.info().stages.iter().enumerate() {
                for task in 0..info.tasks.len() {
                    let moment = Moment { quest, stage, task };
                    pages.push(Page::Said(moment, 0));
                    pages.push(Page::Found(moment));
                    pages.push(Page::Answer(moment, 1));
                }
            }
        }
        for page in pages {
            let view = open(&page, &adventure);
            assert!(
                view.rows.last().is_some_and(|row| row.action.is_some()),
                "{page:?}"
            );
        }
    }
}
