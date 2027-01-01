//! Reads and writes the save file and the key settings beside it.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::save;

use crate::controls::Bindings;

/// The single file a playthrough is saved to. Key settings live in the same directory.
#[derive(Resource, Clone)]
pub struct SaveSlot(PathBuf);

impl SaveSlot {
    pub fn at(path: impl AsRef<Path>) -> Self {
        Self(path.as_ref().to_owned())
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
        base.map(|base| Self(base.join("emberfall/save.json")))
            .ok_or_else(|| "found no home directory for save files".into())
    }

    /// Returns `None` when nothing has been saved yet.
    pub fn read(&self) -> Result<Option<Adventure>, String> {
        let Some(text) = read_if_present(&self.0)? else {
            return Ok(None);
        };
        save::from_json(&text)
            .map(Some)
            .map_err(|error| format!("{}: {error}", self.0.display()))
    }

    pub fn write(&self, adventure: &Adventure) -> Result<(), String> {
        let json = save::to_json(adventure).map_err(|error| error.to_string())?;
        replace(&self.0, json.as_bytes())
    }

    fn keys_path(&self) -> PathBuf {
        self.0.with_file_name("keys.json")
    }

    /// Returns `None` while the player has not changed any key.
    pub(crate) fn read_keys(&self) -> Result<Option<Bindings>, String> {
        let path = self.keys_path();
        let Some(text) = read_if_present(&path)? else {
            return Ok(None);
        };
        serde_json::from_str(&text)
            .map(Some)
            .map_err(|error| format!("{}: {error}", path.display()))
    }

    pub(crate) fn write_keys(&self, bindings: &Bindings) -> Result<(), String> {
        let json = serde_json::to_string_pretty(bindings).map_err(|error| error.to_string())?;
        replace(&self.keys_path(), json.as_bytes())
    }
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

    fn slot(name: &str) -> SaveSlot {
        let directory = env::temp_dir().join(format!("emberfall-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        SaveSlot(directory.join("nested/save.json"))
    }

    #[test]
    fn saves_are_written_replaced_and_read_back() {
        let slot = slot("roundtrip");
        assert!(slot.read().unwrap().is_none());
        let hero = Hero::new("A".into(), Gender::Male, Race::Elf, Class::Archer);
        let mut adventure = Adventure::new(3, hero);
        slot.write(&adventure).unwrap();
        adventure.hero.gold = 999;
        slot.write(&adventure).unwrap();
        assert_eq!(slot.read().unwrap(), Some(adventure));
    }

    #[test]
    fn a_damaged_file_is_reported_and_left_alone() {
        let slot = slot("damaged");
        replace(&slot.0, b"{ not json").unwrap();
        assert!(slot.read().unwrap_err().contains("damaged"));
        assert_eq!(fs::read(&slot.0).unwrap(), b"{ not json");
    }
}
