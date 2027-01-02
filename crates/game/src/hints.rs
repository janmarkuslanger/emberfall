//! Shows the keys that matter while the first quest introduces the game, and later reminds a hero
//! who wanders about of what there is to do.

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::belt::Usable;
use emberfall_core::quest::QuestId;
use emberfall_core::weapon::WeaponKind;
use emberfall_core::world::TILE;

use crate::controls::{Bindings, Control};
use crate::foes::Foe;
use crate::hud::next_step;
use crate::{Play, Scene, Session};

const LESSON: QuestId = QuestId::TheNightItFlewOver;

/// Seconds without getting any further after which the hero remembers what there is to do, and for
/// how long that is shown.
const FORGETFUL: f32 = 150.0;
const REMINDER: f32 = 11.0;
/// How much closer to the goal counts as being on the way, in tiles.
const ON_THE_WAY: f32 = 8.0;
/// Nobody thinks of errands with a foe this close, in world units.
const DANGER: f32 = 420.0;
const MUSINGS: [&str; 4] = [
    "Wait. There was something I wanted to do.",
    "I am walking in circles. What was it again?",
    "Somebody is waiting for me. I should not forget that.",
    "It is a fine road, but it is not the one I meant to take.",
];

#[derive(Component)]
struct Hint;

/// How long the hero has not come any closer to what there is to do.
#[derive(Resource, Default)]
struct Wandering {
    seconds: f32,
    /// What was to be done, and the shortest distance to it since.
    step: String,
    closest: f32,
    reminders: usize,
}

impl Wandering {
    /// Takes note of a moment, and returns whether it is time for a reminder.
    fn go_on(&mut self, step: &str, distance: f32, seconds: f32) -> bool {
        if self.step != step {
            self.step = step.into();
            self.closest = distance;
            self.seconds = 0.0;
        } else if distance < self.closest - ON_THE_WAY * TILE {
            self.closest = distance;
            self.seconds = 0.0;
        }
        self.seconds += seconds;
        if self.seconds > FORGETFUL + REMINDER {
            self.reminders += 1;
            self.seconds = 0.0;
            // From here on, it counts again whether they set out.
            self.closest = distance;
        }
        self.seconds > FORGETFUL
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Wandering>()
        .add_systems(OnEnter(Scene::World), spawn)
        .add_systems(OnEnter(Scene::Title), |mut wandering: ResMut<Wandering>| {
            *wandering = Wandering::default();
        })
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
                // Above the slots and the bars in the corners, so that it covers neither.
                bottom: px(108),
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
    time: Res<Time>,
    foes: Query<(&Foe, &Transform)>,
    mut wandering: ResMut<Wandering>,
    mut hint: Single<(&mut Text, &mut Visibility), With<Hint>>,
) {
    let (text, visibility) = &mut *hint;
    let wanted = hint_for(&session, &bindings).or_else(|| {
        let hero = Vec2::from(session.position);
        let is_hunted = foes
            .iter()
            .any(|(foe, at)| foe.alert && at.translation.truncate().distance(hero) < DANGER);
        if is_hunted {
            return None;
        }
        let (what, way, distance) = next_step(&session)?;
        let is_lost = wandering.go_on(&what, distance, time.delta_secs());
        let musing = MUSINGS[wandering.reminders % MUSINGS.len()];
        is_lost.then(|| format!("\"{musing}\"\n{what}.  {way}"))
    });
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
            "The top right corner shows which way to go, {} what there is to do.\nGo up to Tomas and press {interact}.",
            key(Control::Journal),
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
            let potion = adventure.hero.belt.slot_of(Usable::HealthPotion);
            let potion = potion.map_or_else(String::new, |slot| {
                format!("   {}: health potion", key(Control::USABLES[slot]))
            });
            format!(
                "{fight}\nFoes glow before they attack.  {}: dash away{potion}",
                key(Control::Dash),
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
    fn only_who_gets_no_further_is_reminded() {
        let far = 400.0 * TILE;
        let mut wandering = Wandering::default();
        let mut reminded = |step: &str, speed: f32| {
            let seconds = 0..(FORGETFUL + 5.0) as i32;
            let mut moments = seconds.map(|s| (s, far - s as f32 * speed * TILE));
            moments.any(|(_, distance)| wandering.go_on(step, distance, 1.0))
        };
        assert!(reminded("Find the letter", 0.0));
        assert!(!reminded("Speak to Tomas", 1.0));
        assert!(!reminded("Read the letter", 0.5));
        assert!(reminded("Burn the letter", -1.0));
    }

    #[test]
    fn a_reminder_goes_away_and_comes_back_later_with_other_words() {
        let mut wandering = Wandering::default();
        let shown: Vec<_> = (0..2 * (FORGETFUL + REMINDER) as i32 + 2)
            .map(|_| wandering.go_on("Wait", TILE, 1.0))
            .collect();
        let count = shown.iter().filter(|is_shown| **is_shown).count();
        assert_eq!(count, 2 * REMINDER as usize);
        assert_eq!(wandering.reminders, 2);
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
