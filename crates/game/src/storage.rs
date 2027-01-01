//! Reads and writes the saved heroes and the settings beside them.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::save;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::controls::Bindings;
use crate::settings::Settings;

/// One of the places a hero can be kept in, counted from zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot(usize);

impl Slot {
    pub const ALL: [Self; 6] = [Self(0), Self(1), Self(2), Self(3), Self(4), Self(5)];
}

/// The directory with one file per hero, and the settings that all of them share.
#[derive(Resource, Clone)]
pub struct Saves(PathBuf);

impl Saves {
    pub fn at(directory: impl AsRef<Path>) -> Self {
        Self(directory.as_ref().to_owned())
    }

    pub fn directory(&self) -> &Path {
        &self.0
    }

    fn path(&self, slot: Slot) -> PathBuf {
        self.0.join(format!("hero-{}.json", slot.0 + 1))
    }

    /// The platform's conventional place for application data.
    pub fn in_user_data() -> Result<Self, String> {
        let from_env = |name: &str| {
            env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let base = if cfg!(target_os = "windows") {
            from_env("APPDATA")
        } else if cfg!(target_os = "macos") {
            env::home_dir().map(|home| home.join("Library/Application Support"))
        } else {
            from_env("XDG_DATA_HOME").or_else(|| Some(env::home_dir()?.join(".local/share")))
        };
        base.map(|base| Self(base.join("emberfall")))
            .ok_or_else(|| "found no home directory for save files".into())
    }

    /// Returns `None` for an empty slot.
    pub fn read(&self, slot: Slot) -> Result<Option<Adventure>, String> {
        let path = self.path(slot);
        let Some(text) = read_if_present(&path)? else {
            return Ok(None);
        };
        save::from_json(&text)
            .map(Some)
            .map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn write(&self, slot: Slot, adventure: &Adventure) -> Result<(), String> {
        let json = save::to_json(adventure).map_err(|error| error.to_string())?;
        replace(&self.path(slot), json.as_bytes())
    }

    pub fn delete(&self, slot: Slot) -> Result<(), String> {
        let path = self.path(slot);
        fs::remove_file(&path)
            .map_err(|error| format!("could not delete {}: {error}", path.display()))
    }

    /// Returns `None` while the player has not changed any key.
    pub(crate) fn read_keys(&self) -> Result<Option<Bindings>, String> {
        read_choices(&self.0.join(KEYS))
    }

    pub(crate) fn write_keys(&self, bindings: &Bindings) -> Result<(), String> {
        write_choices(&self.0.join(KEYS), bindings)
    }

    /// Returns `None` while the player has not changed any setting.
    pub(crate) fn read_settings(&self) -> Result<Option<Settings>, String> {
        read_choices(&self.0.join(SETTINGS))
    }

    pub(crate) fn write_settings(&self, settings: &Settings) -> Result<(), String> {
        write_choices(&self.0.join(SETTINGS), settings)
    }
}

const KEYS: &str = "keys.json";
const SETTINGS: &str = "settings.json";

fn read_choices<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    let Some(text) = read_if_present(path)? else {
        return Ok(None);
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn write_choices(path: &Path, choices: &impl Serialize) -> Result<(), String> {
    let json = serde_json::to_string_pretty(choices).map_err(|error| error.to_string())?;
    replace(path, json.as_bytes())
}

fn read_if_present(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("could not read {}: {error}", path.display())),
    }
}

/// Writes a sibling file first and renames it, so a crash never leaves half a file behind.
fn replace(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let write = || -> io::Result<()> {
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        let draft = path.with_extension("json.tmp");
        let mut file = fs::File::create(&draft)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&draft, path)
    };
    write().map_err(|error| format!("could not write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};

    fn saves(name: &str) -> Saves {
        let directory = env::temp_dir().join(format!("emberfall-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        Saves(directory.join("nested"))
    }

    fn adventure(name: &str) -> Adventure {
        let hero = Hero::new(name.into(), Gender::Male, Race::Elf, Class::Archer);
        Adventure::new(3, hero)
    }

    #[test]
    fn saves_are_written_replaced_and_read_back() {
        let saves = saves("roundtrip");
        let slot = Slot::ALL[0];
        assert!(saves.read(slot).unwrap().is_none());
        let mut adventure = adventure("A");
        saves.write(slot, &adventure).unwrap();
        adventure.hero.gold = 999;
        saves.write(slot, &adventure).unwrap();
        assert_eq!(saves.read(slot).unwrap(), Some(adventure));
    }

    #[test]
    fn slots_do_not_touch_each_other() {
        let saves = saves("slots");
        for slot in Slot::ALL {
            let name = format!("Hero {}", slot.0);
            saves.write(slot, &adventure(&name)).unwrap();
        }
        saves.delete(Slot::ALL[2]).unwrap();
        for slot in Slot::ALL {
            let name = saves.read(slot).unwrap().map(|saved| saved.hero.name);
            let expected = (slot.0 != 2).then(|| format!("Hero {}", slot.0));
            assert_eq!(name, expected);
        }
    }

    #[test]
    fn a_damaged_file_is_reported_and_left_alone() {
        let saves = saves("damaged");
        let slot = Slot::ALL[1];
        let path = saves.path(slot);
        replace(&path, b"{ not json").unwrap();
        assert!(saves.read(slot).unwrap_err().contains("damaged"));
        assert_eq!(fs::read(&path).unwrap(), b"{ not json");
    }
}
