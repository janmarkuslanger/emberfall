//! What the hero can be told to do, and the keys the player chose for it.

use std::collections::{BTreeMap, BTreeSet};

use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::Key;
use bevy::prelude::*;
use emberfall_core::belt::{Belt, Usable};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Control {
    Up,
    Down,
    Left,
    Right,
    Attack,
    Dash,
    Interact,
    SwitchWeapon,
    // Before the slots could be filled by the player, each of these stood for one thing.
    #[serde(alias = "HealthPotion")]
    FirstUsable,
    #[serde(alias = "ManaPotion")]
    SecondUsable,
    ThirdUsable,
    #[serde(alias = "Rope")]
    FourthUsable,
    Pack,
    Journal,
    Map,
    Save,
    Skills,
    Minimap,
    Quests,
}

impl Control {
    pub const ALL: [Self; 19] = [
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Attack,
        Self::Dash,
        Self::Interact,
        Self::SwitchWeapon,
        Self::FirstUsable,
        Self::SecondUsable,
        Self::ThirdUsable,
        Self::FourthUsable,
        Self::Pack,
        Self::Journal,
        Self::Map,
        Self::Save,
        Self::Skills,
        Self::Minimap,
        Self::Quests,
    ];

    /// The slots for things to use, in the order of the belt.
    pub const USABLES: [Self; Belt::USABLES] = [
        Self::FirstUsable,
        Self::SecondUsable,
        Self::ThirdUsable,
        Self::FourthUsable,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Up => "Walk up",
            Self::Down => "Walk down",
            Self::Left => "Walk left",
            Self::Right => "Walk right",
            Self::Attack => "Attack",
            Self::Dash => "Dash",
            Self::Interact => "Talk, open, pick",
            Self::SwitchWeapon => "Switch weapon",
            Self::FirstUsable => "Use slot 1",
            Self::SecondUsable => "Use slot 2",
            Self::ThirdUsable => "Use slot 3",
            Self::FourthUsable => "Use slot 4",
            Self::Pack => "Pack",
            Self::Journal => "Quest log",
            Self::Map => "Map",
            Self::Save => "Save",
            Self::Skills => "Skills",
            Self::Minimap => "Small map on or off",
            Self::Quests => "Way to the goal",
        }
    }

    /// Chosen for laptops: the left hand walks, the right hand attacks or uses the trackpad, and
    /// nothing needs the space bar or a function key.
    fn default_key(self) -> KeyCode {
        match self {
            Self::Up => KeyCode::KeyW,
            Self::Down => KeyCode::KeyS,
            Self::Left => KeyCode::KeyA,
            Self::Right => KeyCode::KeyD,
            Self::Attack => KeyCode::KeyJ,
            Self::Dash => KeyCode::ShiftLeft,
            Self::Interact => KeyCode::KeyE,
            Self::SwitchWeapon => KeyCode::KeyX,
            Self::FirstUsable => KeyCode::KeyQ,
            Self::SecondUsable => KeyCode::KeyR,
            Self::ThirdUsable => KeyCode::KeyC,
            Self::FourthUsable => KeyCode::KeyF,
            Self::Pack => KeyCode::KeyI,
            Self::Journal => KeyCode::KeyL,
            Self::Map => KeyCode::KeyM,
            Self::Save => KeyCode::KeyP,
            Self::Skills => KeyCode::KeyK,
            Self::Minimap => KeyCode::KeyN,
            Self::Quests => KeyCode::KeyT,
        }
    }
}

/// Controls that files from older versions do not know.
const NEWER: [Control; 6] = [
    Control::Skills,
    Control::Minimap,
    Control::FourthUsable,
    Control::Quests,
    Control::SwitchWeapon,
    Control::ThirdUsable,
];

/// More keys than there are other controls, so that one of them is always free.
const SPARE_KEYS: [KeyCode; 19] = [
    KeyCode::KeyC,
    KeyCode::KeyN,
    KeyCode::KeyB,
    KeyCode::KeyV,
    KeyCode::KeyX,
    KeyCode::KeyO,
    KeyCode::KeyU,
    KeyCode::KeyH,
    KeyCode::KeyG,
    KeyCode::KeyF,
    KeyCode::KeyT,
    KeyCode::KeyY,
    KeyCode::KeyZ,
    KeyCode::KeyJ,
    KeyCode::KeyL,
    KeyCode::KeyP,
    KeyCode::KeyQ,
    KeyCode::KeyK,
    KeyCode::KeyM,
];

/// A key by its position on the keyboard, and what is printed on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct BoundKey {
    code: KeyCode,
    label: String,
}

/// Holds exactly one key for every control, and no key twice.
#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "BTreeMap<Control, BoundKey>")]
pub struct Bindings(BTreeMap<Control, BoundKey>);

impl Default for Bindings {
    fn default() -> Self {
        let bind = |control: Control| {
            let code = control.default_key();
            let label = code_name(code);
            (control, BoundKey { code, label })
        };
        Self(Control::ALL.map(bind).into())
    }
}

impl TryFrom<BTreeMap<Control, BoundKey>> for Bindings {
    type Error = String;

    fn try_from(mut keys: BTreeMap<Control, BoundKey>) -> Result<Self, String> {
        let missing = NEWER.into_iter().filter(|new| !keys.contains_key(new));
        let mut missing: Vec<_> = missing.collect();
        let mut give = |control: Control, codes: &[KeyCode]| {
            let is_free = |code: &KeyCode| keys.values().all(|key| key.code != *code);
            let code = codes.iter().copied().find(is_free);
            let label = code.map(code_name).unwrap_or_default();
            code.map(|code| keys.insert(control, BoundKey { code, label }))
                .is_some()
        };
        // Nothing takes a key away from a control that is meant to have it.
        missing.retain(|control| !give(*control, &[control.default_key()]));
        for control in missing {
            if !give(control, &SPARE_KEYS) {
                return Err(format!("no key is left for {control:?}"));
            }
        }
        let mut taken = BTreeSet::new();
        for control in Control::ALL {
            let key = keys
                .get(&control)
                .ok_or_else(|| format!("{control:?} has no key"))?;
            if is_reserved(key.code) {
                return Err(format!("{:?} cannot be assigned", key.code));
            }
            if !taken.insert(key.code) {
                return Err(format!("{:?} is assigned twice", key.code));
            }
        }
        Ok(Self(keys))
    }
}

impl Bindings {
    pub fn label(&self, control: Control) -> &str {
        &self.0[&control].label
    }

    pub fn code(&self, control: Control) -> KeyCode {
        self.0[&control].code
    }

    /// Assigns a key. A control that already used it gets the previous key in exchange.
    /// Returns false for keys with a fixed meaning.
    pub fn assign(&mut self, control: Control, code: KeyCode, printed: &Key) -> bool {
        if is_reserved(code) {
            return false;
        }
        let label = printed_name(printed).unwrap_or_else(|| code_name(code));
        let previous = self.0.insert(control, BoundKey { code, label });
        let other = Control::ALL
            .into_iter()
            .find(|other| *other != control && self.code(*other) == code);
        if let (Some(other), Some(previous)) = (other, previous) {
            self.0.insert(other, previous);
        }
        true
    }
}

/// Keys that drive menus, pick weapons or belong to the operating system.
fn is_reserved(code: KeyCode) -> bool {
    matches!(
        code,
        KeyCode::Escape
            | KeyCode::Enter
            | KeyCode::NumpadEnter
            | KeyCode::ArrowUp
            | KeyCode::ArrowDown
            | KeyCode::ArrowLeft
            | KeyCode::ArrowRight
            | KeyCode::Digit1
            | KeyCode::Digit2
            | KeyCode::Digit3
            | KeyCode::Digit4
            | KeyCode::Digit5
            | KeyCode::Digit6
            | KeyCode::Digit7
            | KeyCode::Digit8
            | KeyCode::Digit9
            | KeyCode::CapsLock
            | KeyCode::SuperLeft
            | KeyCode::SuperRight
            | KeyCode::Fn
            | KeyCode::Unidentified(_)
    )
}

/// The letter or sign on the key in the player's keyboard layout.
fn printed_name(key: &Key) -> Option<String> {
    let Key::Character(text) = key else {
        return None;
    };
    // The built-in font only covers ASCII.
    match text.to_lowercase().as_str() {
        "ä" => Some("AE".into()),
        "ö" => Some("OE".into()),
        "ü" => Some("UE".into()),
        "ß" => Some("SS".into()),
        text if !text.is_empty() && text.chars().all(|c| c.is_ascii_graphic()) => {
            Some(text.to_uppercase())
        }
        _ => None,
    }
}

/// A readable name from the key's position, such as "Left Shift" or "Page Up".
fn code_name(code: KeyCode) -> String {
    let name = format!("{code:?}");
    let name = name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
        .unwrap_or(&name);
    for side in ["Left", "Right"] {
        if let Some(modifier @ ("Shift" | "Control" | "Alt")) = name.strip_suffix(side) {
            return format!("{side} {modifier}");
        }
    }
    let mut words = String::new();
    for letter in name.chars() {
        if letter.is_ascii_uppercase() && !words.is_empty() {
            words.push(' ');
        }
        words.push(letter);
    }
    words
}

/// The keyboard, seen through the player's bindings.
#[derive(SystemParam)]
pub struct Controls<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    bindings: Res<'w, Bindings>,
}

impl Controls<'_> {
    pub fn pressed(&self, control: Control) -> bool {
        self.keys.pressed(self.bindings.code(control))
    }

    pub fn just_pressed(&self, control: Control) -> bool {
        self.keys.just_pressed(self.bindings.code(control))
    }

    pub fn label(&self, control: Control) -> &str {
        self.bindings.label(control)
    }

    /// What lies in the slots whose keys were just pressed.
    pub fn just_used(&self, belt: &Belt) -> Vec<Option<Usable>> {
        let slots = Control::USABLES.into_iter().zip(belt.usables());
        slots
            .filter(|(control, _)| self.just_pressed(*control))
            .map(|(_, usable)| usable)
            .collect()
    }

    /// The arrow keys always work besides the chosen keys.
    pub fn walking_direction(&self) -> Vec2 {
        let held = |control, arrow| (self.pressed(control) || self.keys.pressed(arrow)) as i32;
        let right = held(Control::Right, KeyCode::ArrowRight);
        let left = held(Control::Left, KeyCode::ArrowLeft);
        let up = held(Control::Up, KeyCode::ArrowUp);
        let down = held(Control::Down, KeyCode::ArrowDown);
        Vec2::new((right - left) as f32, (up - down) as f32).normalize_or_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printed(letter: &str) -> Key {
        Key::Character(letter.into())
    }

    fn reread(bindings: &Bindings) -> Result<Bindings, serde_json::Error> {
        serde_json::from_str(&serde_json::to_string(bindings).unwrap())
    }

    #[test]
    fn defaults_are_valid_and_survive_a_file() {
        let defaults = Bindings::default();
        assert_eq!(reread(&defaults).unwrap(), defaults);
        assert_eq!(defaults.label(Control::Dash), "Left Shift");
    }

    #[test]
    fn taking_a_key_from_another_control_swaps_them() {
        let mut bindings = Bindings::default();
        assert!(bindings.assign(Control::Attack, KeyCode::KeyE, &printed("e")));
        assert_eq!(bindings.code(Control::Attack), KeyCode::KeyE);
        assert_eq!(bindings.code(Control::Interact), KeyCode::KeyJ);
        assert_eq!(bindings.label(Control::Interact), "J");
        assert!(reread(&bindings).is_ok());
    }

    #[test]
    fn assigning_the_same_key_again_changes_nothing() {
        let mut bindings = Bindings::default();
        assert!(bindings.assign(Control::Attack, KeyCode::KeyJ, &printed("j")));
        assert_eq!(bindings, Bindings::default());
    }

    #[test]
    fn keys_with_a_fixed_meaning_are_refused() {
        let mut bindings = Bindings::default();
        for code in [KeyCode::Escape, KeyCode::Enter, KeyCode::Digit1] {
            assert!(!bindings.assign(Control::Dash, code, &printed("x")));
        }
        assert_eq!(bindings, Bindings::default());
    }

    #[test]
    fn labels_follow_the_keyboard_layout() {
        let mut bindings = Bindings::default();
        // On a German keyboard the key at the position of Y prints a Z.
        bindings.assign(Control::Dash, KeyCode::KeyY, &printed("z"));
        assert_eq!(bindings.label(Control::Dash), "Z");
        bindings.assign(Control::Dash, KeyCode::Semicolon, &printed("ö"));
        assert_eq!(bindings.label(Control::Dash), "OE");
        bindings.assign(Control::Dash, KeyCode::Space, &Key::Space);
        assert_eq!(bindings.label(Control::Dash), "Space");
    }

    #[test]
    fn controls_that_an_older_file_does_not_know_get_a_free_key() {
        let load = |skills_key_is_taken: bool| {
            let mut bindings = Bindings::default();
            if skills_key_is_taken {
                assert!(bindings.assign(Control::Dash, KeyCode::KeyK, &printed("k")));
            }
            bindings.0.retain(|control, _| !NEWER.contains(control));
            let json = serde_json::to_string(&bindings).unwrap();
            serde_json::from_str::<Bindings>(&json).unwrap()
        };
        assert_eq!(load(false), Bindings::default());
        let bindings = load(true);
        assert_eq!(bindings.code(Control::Dash), KeyCode::KeyK);
        assert_eq!(bindings.code(Control::Skills), KeyCode::KeyB);
    }

    #[test]
    fn keys_from_before_the_slots_could_be_filled_stay_where_they_were() {
        let mut bindings = Bindings::default();
        let chosen = [
            (Control::FirstUsable, KeyCode::KeyG, "HealthPotion"),
            (Control::SecondUsable, KeyCode::KeyH, "ManaPotion"),
            (Control::FourthUsable, KeyCode::KeyX, "Rope"),
        ];
        for (control, code, _) in chosen {
            assert!(bindings.assign(control, code, &printed("x")));
        }
        for newer in [Control::SwitchWeapon, Control::ThirdUsable] {
            bindings.0.remove(&newer);
        }
        let mut json = serde_json::to_string(&bindings).unwrap();
        for (control, _, before) in chosen {
            json = json.replace(&format!("{control:?}"), before);
        }
        let loaded: Bindings = serde_json::from_str(&json).unwrap();
        for (control, code, _) in chosen {
            assert_eq!(loaded.code(control), code);
        }
        // The key for switching was taken, so it gets another.
        assert_eq!(loaded.code(Control::ThirdUsable), KeyCode::KeyC);
        assert_ne!(loaded.code(Control::SwitchWeapon), KeyCode::KeyX);
        assert!(reread(&loaded).is_ok());
    }

    #[test]
    fn files_with_double_or_missing_keys_are_refused() {
        let json = serde_json::to_string(&Bindings::default()).unwrap();
        for broken in [json.replace("\"KeyJ\"", "\"KeyE\""), "{}".into()] {
            assert!(serde_json::from_str::<Bindings>(&broken).is_err());
        }
    }
}
