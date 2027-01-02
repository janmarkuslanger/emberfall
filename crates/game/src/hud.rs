//! Bars, the quest marker, prompts and short messages during play.

use bevy::prelude::*;
use emberfall_core::adventure::Spoil;
use emberfall_core::adventure::{Adventure, Progress};
use emberfall_core::daytime::clock_face;
use emberfall_core::people::PersonId;
use emberfall_core::quest::{Event, Goal, QuestId};
use emberfall_core::skill::SkillId;
use emberfall_core::weapon::Tier;
use emberfall_core::weapon::WeaponId;
use emberfall_core::world::{AreaId, TILE, tile_centre, way_in};

use crate::controls::{Control, Controls};
use crate::folk::Prompt;
use crate::menu::{describe_task, next_chapter, promotion, wanted};
use crate::minimap::minimap;
use crate::remains::describe;
use crate::settings::Settings;
use crate::{Play, Scene, Session};

const TOAST_SECONDS: f32 = 4.5;
const MAX_TOASTS: usize = 5;
/// Tasks of the followed quest shown at once.
const MAX_TASKS: usize = 4;
/// Other quests listed below it.
const MAX_OTHERS: usize = 6;
const BAR_WIDTH: f32 = 240.0;

/// Short messages, newest last.
#[derive(Resource, Default)]
pub struct Toasts(Vec<(String, f32)>);

impl Toasts {
    pub fn push(&mut self, text: impl Into<String>) {
        let text = text.into();
        // Repeating a message only keeps it on screen for longer.
        self.0.retain(|(shown, _)| *shown != text);
        self.0.push((text, TOAST_SECONDS));
        if self.0.len() > MAX_TOASTS {
            self.0.remove(0);
        }
    }

    pub fn found(&mut self, spoil: Spoil) {
        self.push(match spoil {
            Spoil::Weapon(weapon) => {
                let weapon = weapon.stats();
                let praise = match weapon.tier {
                    Tier::Legendary => "a legendary weapon",
                    Tier::Fine => "a fine weapon",
                    _ => "a weapon",
                };
                format!("Found {praise}: {}", weapon.name)
            }
            _ => format!("Found {}", describe(spoil)),
        });
    }

    pub fn levels(&mut self, gained: u32, level: u32) {
        if gained > 0 {
            self.push(format!("Level {level}! You have a skill point to spend"));
        }
    }

    pub fn progress(&mut self, progress: &Progress, level: u32) {
        for event in &progress.events {
            self.push(match event {
                Event::Advanced(quest) => format!("Quest updated: {}", quest.info().title),
                Event::Finished(quest) => format!("Quest finished: {}", quest.info().title),
            });
            if let Event::Finished(quest) = *event
                && let Some(promotion) = promotion(quest)
            {
                self.push(promotion);
            }
        }
        self.levels(progress.levels, level);
    }
}

#[derive(Component, Clone, Copy)]
enum Bar {
    Health,
    Mana,
    Experience,
}

#[derive(Component, Clone, Copy)]
enum Label {
    Health,
    Mana,
    Status,
    Pack,
    Clock,
    /// Who is looking for the hero, and for how much.
    Bounties,
    Quest,
    Others,
    Prompt,
    Toasts,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Toasts>()
        .add_systems(
            OnEnter(Scene::World),
            (|mut toasts: ResMut<Toasts>| toasts.0.clear(), spawn).chain(),
        )
        .add_systems(
            Update,
            (announce_growth, age_toasts, update_bars, update_labels).in_set(Play::Present),
        );
}

/// Tells when an attribute has grown with use.
fn announce_growth(mut session: ResMut<Session>, mut toasts: ResMut<Toasts>) {
    for attribute in session.hero.take_growth() {
        let value = session.hero.attribute(attribute);
        toasts.push(format!("{} rises to {value}", attribute.label()));
    }
}

fn font(size: f32) -> TextFont {
    TextFont {
        font_size: FontSize::Px(size),
        ..default()
    }
}

fn label(label: Label, size: f32, colour: Color, justify: Justify) -> impl Bundle {
    (
        label,
        Text::default(),
        font(size),
        TextColor(colour),
        TextLayout {
            justify,
            ..default()
        },
        TextShadow {
            offset: Vec2::splat(1.5),
            color: Color::srgba(0.0, 0.0, 0.0, 0.85),
        },
    )
}

/// A dark backing that keeps text readable on snow.
fn plate() -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(9), px(5)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.03, 0.06, 0.6)),
    )
}

fn spawn(mut commands: Commands) {
    let pale = Color::srgb(0.9, 0.9, 0.86);
    let gold = Color::srgb(0.95, 0.82, 0.5);
    let red = Color::srgb(0.95, 0.5, 0.42);
    let corner = |left, right, top, bottom| Node {
        position_type: PositionType::Absolute,
        left,
        right,
        top,
        bottom,
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Start,
        row_gap: px(5),
        ..default()
    };
    let scoped = (DespawnOnExit(Scene::World), Pickable::IGNORE);

    commands
        .spawn((scoped.clone(), corner(px(18), auto(), auto(), px(16))))
        .with_children(|parent| {
            parent.spawn((label(Label::Status, 15.0, pale, Justify::Left), plate()));
            for (bar, height, colour, text) in [
                (
                    Bar::Health,
                    17.0,
                    Color::srgb(0.66, 0.16, 0.16),
                    Some(Label::Health),
                ),
                (
                    Bar::Mana,
                    17.0,
                    Color::srgb(0.18, 0.34, 0.7),
                    Some(Label::Mana),
                ),
                (Bar::Experience, 5.0, Color::srgb(0.8, 0.66, 0.3), None),
            ] {
                parent
                    .spawn((
                        Node {
                            width: px(BAR_WIDTH),
                            height: px(height),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.03, 0.03, 0.05, 0.75)),
                    ))
                    .with_children(|frame| {
                        frame.spawn((
                            bar,
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(colour),
                        ));
                        if let Some(text) = text {
                            frame.spawn(label(text, 12.0, Color::WHITE, Justify::Center));
                        }
                    });
            }
        });
    commands
        .spawn((
            scoped.clone(),
            Node {
                align_items: AlignItems::End,
                ..corner(auto(), px(18), auto(), px(16))
            },
        ))
        .with_child((label(Label::Pack, 14.0, pale, Justify::Right), plate()));
    commands
        .spawn((
            scoped.clone(),
            Node {
                max_width: px(420),
                align_items: AlignItems::End,
                ..corner(auto(), px(18), px(16), auto())
            },
        ))
        .with_children(|parent| {
            parent.spawn((label(Label::Clock, 15.0, pale, Justify::Right), plate()));
            parent.spawn((label(Label::Bounties, 14.0, red, Justify::Right), plate()));
            parent.spawn(minimap());
            parent.spawn((label(Label::Quest, 14.0, gold, Justify::Right), plate()));
            parent.spawn((label(Label::Others, 13.0, pale, Justify::Right), plate()));
        });
    commands
        .spawn((scoped.clone(), corner(px(18), auto(), px(16), auto())))
        .with_child((label(Label::Toasts, 15.0, pale, Justify::Left), plate()));
    commands
        .spawn((
            scoped,
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                ..corner(px(0), auto(), auto(), px(120))
            },
        ))
        .with_child((label(Label::Prompt, 18.0, pale, Justify::Center), plate()));
}

fn age_toasts(time: Res<Time>, mut toasts: ResMut<Toasts>) {
    for (_, left) in &mut toasts.0 {
        *left -= time.delta_secs();
    }
    toasts.0.retain(|(_, left)| *left > 0.0);
}

fn update_bars(session: Res<Session>, mut bars: Query<(&Bar, &mut Node)>) {
    let hero = &session.hero;
    for (bar, mut node) in &mut bars {
        let share = match bar {
            Bar::Health => hero.health / hero.max_health(),
            Bar::Mana => hero.mana / hero.max_mana().max(1.0),
            Bar::Experience => hero.xp as f32 / hero.xp_for_next_level() as f32,
        };
        let width = percent(share.clamp(0.0, 1.0) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
}

fn update_labels(
    session: Res<Session>,
    settings: Res<Settings>,
    controls: Controls,
    prompt: Res<Prompt>,
    toasts: Res<Toasts>,
    mut labels: Query<(&Label, &mut Text, &mut Visibility)>,
) {
    let hero = &session.hero;
    for (label, mut text, mut visibility) in &mut labels {
        let wanted = match label {
            Label::Health => format!("{:.0} / {:.0}", hero.health.ceil(), hero.max_health()),
            Label::Mana if hero.mana < hero.max_mana() => format!(
                "{:.0} / {:.0}   +{:.0}/s",
                hero.mana.floor(),
                hero.max_mana(),
                hero.mana_recovery()
            ),
            Label::Mana => format!("{:.0} / {:.0}", hero.mana.floor(), hero.max_mana()),
            Label::Status => format!("{}  Level {}  {} gold", hero.name, hero.level, hero.gold),
            Label::Pack => format!(
                "{}\n{}\n\n{}Health potions [{}]  {}\nMana potions [{}]  {}",
                hero.label_of(hero.equipped),
                weapon_keys(&hero.weapons, hero.equipped),
                if hero.knows(SkillId::Taming) {
                    format!("Rope [{}]\n", controls.label(Control::Rope))
                } else {
                    String::new()
                },
                controls.label(Control::HealthPotion),
                hero.health_potions,
                controls.label(Control::ManaPotion),
                hero.mana_potions
            ),
            Label::Clock => {
                let daytime = session.daytime().label();
                format!("{daytime}  {}", clock_face(session.hour()))
            }
            Label::Bounties => wanted(&session).join("\n"),
            Label::Quest => session
                .tracked
                .map(|quest| quest_marker(&session, quest))
                .or_else(|| story_marker(&session))
                .unwrap_or_default(),
            Label::Others if settings.quest_list => other_quests(&session, &controls),
            Label::Others => String::new(),
            Label::Prompt => {
                let offer = prompt.0.as_ref();
                offer.map_or_else(String::new, |offer| offer.text.clone())
            }
            Label::Toasts => {
                let lines: Vec<_> = toasts.0.iter().map(|(text, _)| text.as_str()).collect();
                lines.join("\n")
            }
        };
        visibility.set_if_neq(if wanted.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

/// The number keys for the weapons in the pack, with the equipped one in brackets.
fn weapon_keys(weapons: &[WeaponId], equipped: WeaponId) -> String {
    let keys = weapons.iter().take(9).enumerate().map(|(i, weapon)| {
        if *weapon == equipped {
            format!("[{}]", i + 1)
        } else {
            format!(" {} ", i + 1)
        }
    });
    keys.collect()
}

/// What is left to do for a quest and the way to the closest of it.
fn quest_marker(session: &Session, quest: QuestId) -> String {
    let journal = &session.journal;
    let mut lines = vec![quest.info().title.to_string()];
    let tasks = journal.open_tasks(quest).take(MAX_TASKS);
    lines.extend(tasks.map(|(_, task)| describe_task(task, journal.count(quest))));
    lines.extend(nearest(session, journal.goals(quest)).map(describe_route));
    lines.join("\n")
}

/// The way to the goal that is closest.
fn nearest(adventure: &Adventure, goals: Vec<Goal>) -> Option<Route> {
    let ways = goals.into_iter().map(|goal| {
        // What can be done without leaving comes first.
        let is_away = way_in(adventure.area, goal.area, goal.tile).is_none();
        (is_away, route(adventure, goal))
    });
    ways.min_by(|(a_away, a), (b_away, b)| {
        let closer = a.1.length().total_cmp(&b.1.length());
        a_away.cmp(b_away).then(closer)
    })
    .map(|(_, route)| route)
}

/// What else the hero has promised to do, and where.
fn other_quests(session: &Session, controls: &Controls) -> String {
    let journal = &session.journal;
    let others = journal
        .active()
        .filter(|quest| session.tracked != Some(*quest));
    let others: Vec<_> = others.collect();
    if others.is_empty() {
        return String::new();
    }
    let mut lines = vec![format!(
        "Other quests  [{}]",
        controls.label(Control::Quests)
    )];
    lines.extend(others.iter().take(MAX_OTHERS).map(|quest| {
        let title = quest.info().title;
        match nearest(session, journal.goals(*quest)) {
            Some(route) => format!("{title}:  {}", describe_route(route)),
            None => title.to_string(),
        }
    }));
    if others.len() > MAX_OTHERS {
        let more = others.len() - MAX_OTHERS;
        let key = controls.label(Control::Journal);
        lines.push(format!("and {more} more in the quest log  [{key}]"));
    }
    lines.join("\n")
}

/// Where what the hero follows can be done, or else where the main story goes on.
fn goals(adventure: &Adventure) -> Vec<Goal> {
    match adventure.tracked {
        Some(quest) => adventure.journal.goals(quest),
        None => next_chapter(adventure)
            .map(|(person, _)| at_home(person))
            .into_iter()
            .collect(),
    }
}

/// The ways to everything that can be done next.
pub fn ways(adventure: &Adventure) -> Vec<Vec2> {
    let goals = goals(adventure).into_iter();
    goals.map(|goal| route(adventure, goal).1).collect()
}

/// What can be done next, the way there and how far that is.
pub fn next_step(adventure: &Adventure) -> Option<(String, String, f32)> {
    let way = nearest(adventure, goals(adventure))?;
    let what = match adventure.tracked {
        Some(quest) => {
            let journal = &adventure.journal;
            let (_, task) = journal.open_tasks(quest).next()?;
            describe_task(task, journal.count(quest))
        }
        None => next_chapter(adventure)?.1,
    };
    let distance = way.1.length();
    Some((what, describe_route(way), distance))
}

fn at_home(person: PersonId) -> Goal {
    Goal {
        place: person.info().home,
        area: person.area(),
        tile: person.tile(),
    }
}

/// Who the main story goes on with, while the hero follows nothing else.
fn story_marker(session: &Session) -> Option<String> {
    let (person, text) = next_chapter(session)?;
    let way = route(session, at_home(person));
    Some(format!("{text}\n{}", describe_route(way)))
}

/// The place it leads to, if that has to be named, and the way in world units.
type Route = (Option<String>, Vec2);

fn describe_route((place, way): Route) -> String {
    let paces = way.length() / TILE;
    match place {
        Some(name) if paces < 3.0 => name,
        Some(name) => format!("{name}  {} {paces:.0}", heading(way)),
        None => format!("{} {paces:.0}", heading(way)),
    }
}

/// The way to a goal, or to the door or the boat that leads there. The place is named under the open
/// sky, and when it is somewhere else entirely.
fn route(adventure: &Adventure, goal: Goal) -> Route {
    let name = goal.place.info().name;
    if let Some(boat) = adventure.boat_to(goal.place) {
        let way = Vec2::from(boat) - Vec2::from(adventure.position);
        return (Some(format!("{name}, by boat")), way);
    }
    if let Some(tile) = way_in(adventure.area, goal.area, goal.tile) {
        let way = Vec2::from(tile_centre(tile)) - Vec2::from(adventure.position);
        return (
            (adventure.area == AreaId::Outdoors).then(|| name.to_string()),
            way,
        );
    }
    let there = Vec2::from(tile_centre(goal.place.info().tile));
    (
        Some(name.to_string()),
        there - Vec2::from(adventure.outdoors_position()),
    )
}

/// Compass direction of a vector.
pub fn heading(way: Vec2) -> &'static str {
    const NAMES: [&str; 8] = ["E", "NE", "N", "NW", "W", "SW", "S", "SE"];
    let eighths = (way.to_angle() / std::f32::consts::FRAC_PI_4).round() as i32;
    NAMES[eighths.rem_euclid(8) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::places::PlaceId;

    #[test]
    fn headings_follow_the_compass() {
        for (way, name) in [
            (Vec2::X, "E"),
            (Vec2::Y, "N"),
            (Vec2::NEG_X, "W"),
            (Vec2::NEG_Y, "S"),
            (Vec2::new(-1.0, -1.0), "SW"),
            (Vec2::new(-1.0, -0.01), "W"),
        ] {
            assert_eq!(heading(way), name);
        }
    }

    #[test]
    fn the_way_to_a_reward_leads_to_the_city_then_the_door_then_the_person() {
        use emberfall_core::adventure::Adventure;
        use emberfall_core::hero::{Class, Gender, Hero, Race};
        use emberfall_core::people::PersonId;

        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        let mut session = Session {
            adventure: Adventure::new(1, hero),
            slot: crate::Slot::ALL[0],
        };
        let letter = QuestId::LetterToTheNorth;
        assert!(story_marker(&session).unwrap().contains("Speak to Maren"));
        session.skip_prologue();
        assert!(session.accept(letter));
        assert!(quest_marker(&session, letter).contains("Frosthold  N"));

        let hall = PersonId::Sigrun.building().unwrap();
        session.area = hall.surroundings();
        let door = hall.doorstep();
        session.position = tile_centre((door.0, door.1 - 20));
        let marker = quest_marker(&session, letter);
        assert!(marker.contains("Great Hall") && marker.ends_with("\nN 20"));

        session.area = PersonId::Sigrun.area();
        let (x, y) = PersonId::Sigrun.tile();
        session.position = tile_centre((x - 5, y));
        assert!(quest_marker(&session, letter).ends_with("\nE 5"));
    }

    #[test]
    fn the_way_to_an_island_leads_to_a_boat_first() {
        use emberfall_core::adventure::Adventure;
        use emberfall_core::hero::{Class, Gender, Hero, Race};
        use emberfall_core::world::Harbour;

        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        let mut session = Session {
            adventure: Adventure::new(1, hero),
            slot: crate::Slot::ALL[0],
        };
        session.area = AreaId::Outdoors;
        let harbour = Harbour::of(PlaceId::SaltmereQuay).unwrap();
        let (x, y) = harbour.mooring();
        session.position = tile_centre((x - 30, y));
        let goal = Goal {
            place: PlaceId::HeronIsle,
            area: AreaId::Outdoors,
            tile: PlaceId::HeronIsle.info().tile,
        };
        let way = describe_route(route(&session, goal));
        assert_eq!(way, "Heron Isle, by boat  E 30");
        assert!(session.board(PlaceId::SaltmereQuay));
        assert!(describe_route(route(&session, goal)).starts_with("Heron Isle  "));
    }

    #[test]
    fn what_is_in_the_room_comes_before_what_is_outside() {
        use emberfall_core::adventure::Adventure;
        use emberfall_core::hero::{Class, Gender, Hero, Race};
        use emberfall_core::quest::Spot;

        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        let mut session = Session {
            adventure: Adventure::new(1, hero),
            slot: crate::Slot::ALL[0],
        };
        let murder = QuestId::BloodOnTheCobbles;
        session.accept(murder);
        for task in 0..4 {
            session.complete(murder, task, None);
        }
        let cabin = Spot::Room(
            PlaceId::WoodcuttersCabin,
            emberfall_core::world::PropKind::House,
            0,
            (1, 0),
        );
        session.area = cabin.area();
        session.position = tile_centre(cabin.tile());
        assert!(quest_marker(&session, murder).ends_with("\nN 3"));
    }

    #[test]
    fn repeated_messages_are_shown_once() {
        let mut toasts = Toasts::default();
        toasts.push("a");
        toasts.push("b");
        toasts.push("a");
        let shown: Vec<_> = toasts.0.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(shown, ["b", "a"]);
    }
}
