//! Bars, the quest marker, prompts and short messages during play.

use bevy::prelude::*;
use emberfall_core::quest::QuestId;
use emberfall_core::weapon::WeaponId;
use emberfall_core::world::{AreaId, TILE, tile_centre};

use crate::controls::{Control, Controls};
use crate::folk::Prompt;
use crate::{Play, Scene, Session};

const TOAST_SECONDS: f32 = 4.5;
const MAX_TOASTS: usize = 5;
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

    pub fn levels(&mut self, gained: u32, level: u32) {
        if gained > 0 {
            self.push(format!("Level {level}! Press I to spend attribute points"));
        }
    }

    pub fn ready(&mut self, quests: &[QuestId]) {
        for quest in quests {
            let quest = quest.info();
            self.push(format!(
                "{} complete. Return to {}",
                quest.title,
                quest.receiver.info().name
            ));
        }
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
    Quest,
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
            (age_toasts, update_bars, update_labels).in_set(Play::Present),
        );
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
        .with_child((label(Label::Quest, 14.0, gold, Justify::Right), plate()));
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
                "{}\n{}\n\nHealth potions [{}]  {}\nMana potions [{}]  {}",
                hero.weapon().name,
                weapon_keys(&hero.weapons, hero.equipped),
                controls.label(Control::HealthPotion),
                hero.health_potions,
                controls.label(Control::ManaPotion),
                hero.mana_potions
            ),
            Label::Quest => session
                .tracked
                .map(|quest| quest_marker(&session, quest))
                .unwrap_or_default(),
            Label::Prompt => prompt.0.clone().unwrap_or_default(),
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

fn quest_marker(session: &Session, quest: QuestId) -> String {
    let info = quest.info();
    let (have, need) = session.journal.progress(quest);
    let mut lines = vec![info.title.to_string()];
    if session.journal.is_ready(quest) {
        let receiver = info.receiver.info().name;
        lines.push(match info.receiver.building() {
            Some(building) => format!("Return to {receiver}, {}", building.kind().label()),
            None => format!("Return to {receiver}"),
        });
    } else if need > 1 {
        lines.push(format!("{have} / {need}"));
    }
    if let Some(goal) = receiver_nearby(session, quest) {
        let way = Vec2::from(tile_centre(goal)) - Vec2::from(session.position);
        lines.push(format!("{} {:.0}", heading(way), way.length() / TILE));
        return lines.join("\n");
    }
    let hero = Vec2::from(session.outdoors_position());
    let nearest = session
        .journal
        .destinations(quest)
        .into_iter()
        .map(|place| (place, Vec2::from(tile_centre(place.info().tile)) - hero))
        .min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
    if let Some((place, way)) = nearest {
        let paces = way.length() / TILE;
        lines.push(if paces < place.info().radius as f32 {
            place.info().name.to_string()
        } else {
            format!("{}  {} {paces:.0}", place.info().name, heading(way))
        });
    }
    lines.join("\n")
}

/// Inside a city or building, the tile to go to for the reward: the person, or their door.
fn receiver_nearby(session: &Session, quest: QuestId) -> Option<(i32, i32)> {
    if session.area == AreaId::Outdoors || !session.journal.is_ready(quest) {
        return None;
    }
    let receiver = quest.info().receiver;
    if receiver.area() == session.area {
        return Some(receiver.tile());
    }
    let building = receiver.building()?;
    (building.surroundings() == session.area).then(|| building.doorstep())
}

/// Compass direction of a vector.
fn heading(way: Vec2) -> &'static str {
    const NAMES: [&str; 8] = ["E", "NE", "N", "NW", "W", "SW", "S", "SE"];
    let eighths = (way.to_angle() / std::f32::consts::FRAC_PI_4).round() as i32;
    NAMES[eighths.rem_euclid(8) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(session.journal.accept(letter));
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
    fn repeated_messages_are_shown_once() {
        let mut toasts = Toasts::default();
        toasts.push("a");
        toasts.push("b");
        toasts.push("a");
        let shown: Vec<_> = toasts.0.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(shown, ["b", "a"]);
    }
}
