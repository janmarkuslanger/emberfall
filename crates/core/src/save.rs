//! The save schema. Files carry a version so later releases can migrate them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::adventure::{Adventure, DAY_LENGTH};

pub const VERSION: u32 = 3;

#[derive(Serialize)]
struct SaveFile<'a> {
    version: u32,
    adventure: &'a Adventure,
}

#[derive(Deserialize)]
struct Header {
    version: u32,
}

#[derive(Deserialize)]
struct Body {
    adventure: Adventure,
}

#[derive(Debug)]
pub enum SaveError {
    Json(serde_json::Error),
    UnsupportedVersion(u32),
    /// Well-formed, but describes a state the game cannot be in.
    Inconsistent(&'static str),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(f, "the save file is damaged ({error})"),
            Self::UnsupportedVersion(version) => write!(
                f,
                "the save file has version {version}, but this game reads version {VERSION}"
            ),
            Self::Inconsistent(reason) => write!(f, "the save file is invalid: {reason}"),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

pub fn to_json(adventure: &Adventure) -> Result<String, SaveError> {
    serde_json::to_string_pretty(&SaveFile {
        version: VERSION,
        adventure,
    })
    .map_err(SaveError::Json)
}

pub fn from_json(text: &str) -> Result<Adventure, SaveError> {
    // The version is read on its own first: a newer body may not parse at all.
    let header: Header = serde_json::from_str(text).map_err(SaveError::Json)?;
    if header.version != VERSION {
        return Err(SaveError::UnsupportedVersion(header.version));
    }
    let body: Body = serde_json::from_str(text).map_err(SaveError::Json)?;
    validate(&body.adventure).map_err(SaveError::Inconsistent)?;
    Ok(body.adventure)
}

fn validate(adventure: &Adventure) -> Result<(), &'static str> {
    let hero = &adventure.hero;
    if hero.level == 0 {
        return Err("the hero has no level");
    }
    if hero.attributes.health <= 0 || hero.attributes.mana < 0 {
        return Err("the hero's attributes are out of range");
    }
    if !hero.weapons.contains(&hero.equipped) || !hero.equipped.usable_by(hero.class) {
        return Err("the equipped weapon is not available to the hero");
    }
    if !(hero.health > 0.0 && hero.health <= hero.max_health()) {
        return Err("the hero's health is out of range");
    }
    if !(0.0..=hero.max_mana()).contains(&hero.mana) {
        return Err("the hero's mana is out of range");
    }
    if !(0.0..DAY_LENGTH).contains(&adventure.clock) {
        return Err("the time of day is out of range");
    }
    if !adventure.area.is_valid() {
        return Err("the hero is in a place that does not exist");
    }
    if !(adventure.position.0.is_finite() && adventure.position.1.is_finite()) {
        return Err("the position is not a number");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::{Class, Gender, Hero, Race};
    use crate::places::PlaceId;
    use crate::quest::{Deed, QuestId};
    use crate::weapon::WeaponId;
    use crate::world::{AreaId, BuildingId};

    fn adventure() -> Adventure {
        let hero = Hero::new("Astrid".into(), Gender::Female, Race::Elf, Class::Samurai);
        let mut adventure = Adventure::new(u64::MAX, hero);
        adventure.accept(QuestId::WolvesAtTheGate);
        adventure
            .journal
            .record(Deed::Killed(crate::foe::FoeKind::Wolf));
        adventure.open_chest(PlaceId::KingsBarrow);
        adventure
    }

    #[test]
    fn a_saved_adventure_comes_back_unchanged() {
        let adventure = adventure();
        let json = to_json(&adventure).unwrap();
        assert_eq!(from_json(&json).unwrap(), adventure);
    }

    #[test]
    fn other_versions_are_refused_even_if_their_body_is_unknown() {
        let error = from_json(r#"{"version": 99, "something": "else"}"#).unwrap_err();
        assert!(matches!(error, SaveError::UnsupportedVersion(99)));
    }

    #[test]
    fn damaged_files_are_refused() {
        let json = to_json(&adventure()).unwrap();
        for text in ["", "{}", &json[..json.len() / 2]] {
            assert!(matches!(from_json(text), Err(SaveError::Json(_))));
        }
    }

    #[test]
    fn impossible_states_are_refused() {
        let broken: [fn(&mut Adventure); 7] = [
            |a| a.hero.equipped = WeaponId::HuntingBow,
            |a| a.hero.health = 0.0,
            |a| a.hero.mana = 1e9,
            |a| a.hero.level = 0,
            |a| a.clock = -1.0,
            |a| a.area = AreaId::City(PlaceId::WolfDen),
            |a| {
                a.area = AreaId::Interior(BuildingId {
                    place: PlaceId::Aldermark,
                    number: 999,
                })
            },
        ];
        for breakage in broken {
            let mut adventure = adventure();
            breakage(&mut adventure);
            let json = to_json(&adventure).unwrap();
            assert!(matches!(from_json(&json), Err(SaveError::Inconsistent(_))));
        }
    }
}
