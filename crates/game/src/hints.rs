//! Shows the keys that matter while the first quest introduces the game.

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::quest::QuestId;
use emberfall_core::weapon::WeaponKind;

use crate::controls::{Bindings, Control};
use crate::{Play, Scene, Session};

const LESSON: QuestId = QuestId::TheNightItFlewOver;

#[derive(Component)]
struct Hint;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::World), spawn)
        .add_systems(Update, show.in_set(Play::Present));
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(Scene::World),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(24),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((
            Hint,
            Text::default(),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.82, 0.5)),
            TextLayout {
                justify: Justify::Center,
                ..default()
            },
            Node {
                max_width: px(780),
                padding: UiRect::axes(px(12), px(7)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.03, 0.06, 0.75)),
            Visibility::Hidden,
        ));
}

fn show(
    session: Res<Session>,
    bindings: Res<Bindings>,
    mut hint: Single<(&mut Text, &mut Visibility), With<Hint>>,
) {
    let (text, visibility) = &mut *hint;
    let wanted = hint_for(&session, &bindings);
    visibility.set_if_neq(match wanted {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    let wanted = wanted.unwrap_or_default();
    if text.0 != wanted {
        text.0 = wanted;
    }
}

fn hint_for(adventure: &Adventure, bindings: &Bindings) -> Option<String> {
    let journal = &adventure.journal;
    let key = |control| bindings.label(control);
    let interact = key(Control::Interact);
    if journal.is_available(LESSON, adventure.hero.level) {
        return Some(format!(
            "Walk with {} {} {} {} or the arrow keys.\nMaren has news for you: go up to her and press {interact}.",
            key(Control::Up),
            key(Control::Left),
            key(Control::Down),
            key(Control::Right),
        ));
    }
    let attack = key(Control::Attack);
    Some(match journal.stage(LESSON)? {
        0 => format!(
            "The top right corner shows what to do and which way to go.\nGo up to Tomas and press {interact}."
        ),
        1 => format!(
            "Leave the village to the south. Look for a faint light on the ground.\nGo up to it and press {interact}."
        ),
        2 => {
            let fight = match adventure.hero.weapon().kind {
                WeaponKind::Bow => {
                    format!("Hold {attack} or the left mouse button to shoot at the nearest foe.")
                }
                WeaponKind::Magic(_) => format!(
                    "Hold {attack} or the left mouse button to cast at the nearest foe. Pause to regain mana."
                ),
                _ => format!("Hold {attack} or the left mouse button to strike. The mouse aims."),
            };
            format!(
                "{fight}\nFoes glow before they attack.  {}: dash away   {}: health potion",
                key(Control::Dash),
                key(Control::HealthPotion),
            )
        }
        _ => format!(
            "Go up to whatever has fallen and press {interact} to search it.\n{}: pack   {}: quest log   {}: map   {}: skills   {}: save. The game does not do it for you.",
            key(Control::Pack),
            key(Control::Journal),
            key(Control::Map),
            key(Control::Skills),
            key(Control::Save),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::keyboard::Key;
    use emberfall_core::hero::{Class, Gender, Hero, Race};

    fn adventure(class: Class) -> Adventure {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, class);
        Adventure::new(1, hero)
    }

    #[test]
    fn every_stage_of_the_first_quest_has_a_hint_and_nothing_after_it() {
        let mut adventure = adventure(Class::Swordsman);
        let bindings = Bindings::default();
        let mut seen = vec![hint_for(&adventure, &bindings).expect("a hint at the start")];
        adventure.accept(LESSON);
        while let Some((task, _)) = adventure.journal.open_tasks(LESSON).next() {
            seen.push(hint_for(&adventure, &bindings).expect("a hint"));
            adventure.complete(LESSON, task, None);
        }
        assert_eq!(seen.len(), 1 + LESSON.info().stages.len());
        seen.dedup();
        assert_eq!(seen.len(), 1 + LESSON.info().stages.len());
        assert_eq!(hint_for(&adventure, &bindings), None);
    }

    #[test]
    fn hints_name_the_keys_the_player_chose_and_fit_the_weapon() {
        let mut bindings = Bindings::default();
        bindings.assign(Control::Attack, KeyCode::KeyF, &Key::Character("f".into()));
        for (class, word) in [
            (Class::Swordsman, "strike"),
            (Class::Archer, "shoot"),
            (Class::Mage, "cast"),
        ] {
            let mut adventure = adventure(class);
            adventure.accept(LESSON);
            adventure.complete(LESSON, 0, None);
            adventure.complete(LESSON, 0, None);
            let hint = hint_for(&adventure, &bindings).unwrap();
            assert!(hint.contains("Hold F") && hint.contains(word), "{hint}");
        }
    }
}
