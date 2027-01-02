//! The save schema. Files carry a version so later releases can migrate them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::adventure::Adventure;
use crate::daytime::DAY_LENGTH;
use crate::places::PlaceId;
use crate::world::{AreaId, HEARTH, SEA, TILE, tile_at};

pub const VERSION: u32 = 10;
/// Version 4 added stages and items to the journal; what older files lack is filled in. Version 5
/// has a larger world, so positions in older files are moved. Version 6 begins with a prologue, which
/// heroes from older files have behind them. Version 7 has the sea around the land, which moves
/// everything outdoors once more. Version 8 has longer days. Version 9 knows which cities
/// the hero has entered. Version 10 has a country overseas; the map has grown to the east, where
/// that moves nothing.
const OLDEST: u32 = 3;

const DAY_LENGTH_BEFORE_8: f32 = 600.0;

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
                "the save file has version {version}, but this game reads versions {OLDEST} to {VERSION}"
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
    if !(OLDEST..=VERSION).contains(&header.version) {
        return Err(SaveError::UnsupportedVersion(header.version));
    }
    let mut body: Body = serde_json::from_str(text).map_err(SaveError::Json)?;
    validate(&body.adventure).map_err(SaveError::Inconsistent)?;
    if header.version < 5 {
        move_to_larger_world(&mut body.adventure);
    } else if header.version < 7 {
        put_to_sea(&mut body.adventure);
    }
    if header.version < 6 {
        body.adventure.skip_prologue();
    }
    if header.version < 8 {
        // It stays the same time of day.
        body.adventure.clock *= DAY_LENGTH / DAY_LENGTH_BEFORE_8;
        body.adventure.clock %= DAY_LENGTH;
    }
    if header.version < 9 {
        body.adventure.recall_cities();
    }
    body.adventure.journal.recall();
    body.adventure.catch_up();
    Ok(body.adventure)
}

/// Before version 7, the map ended at the coast.
fn put_to_sea(adventure: &mut Adventure) {
    if adventure.area == AreaId::Outdoors {
        adventure.position.0 += SEA as f32 * TILE;
        adventure.position.1 += SEA as f32 * TILE;
    }
    adventure.survey.put_to_sea();
}

/// Before version 5, the outdoors began where the old lands do, and the cities were smaller.
fn move_to_larger_world(adventure: &mut Adventure) {
    const CITY_GROWTH: (i32, i32) = (21, 17);
    let (x, y) = match adventure.area {
        AreaId::Outdoors => HEARTH,
        AreaId::City(_) => CITY_GROWTH,
        AreaId::Interior(_) | AreaId::Cave(_) => (0, 0),
    };
    adventure.position.0 += x as f32 * TILE;
    adventure.position.1 += y as f32 * TILE;
    let (x, y) = adventure.outdoors_position();
    adventure.survey.uncover(tile_at(x, y), 0);
    for place in PlaceId::ALL {
        if adventure.journal.is_discovered(place) {
            adventure.survey.uncover(place.info().tile, 0);
        }
    }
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
    if !adventure.journal.is_valid() {
        return Err("a quest is at a stage that does not exist");
    }
    if !adventure.graveyard.is_valid() {
        return Err("somebody has fallen in a place that does not exist");
    }
    if !adventure.fleet.is_valid() {
        return Err("there is a boat where there are none");
    }
    if adventure.aboard().is_some() && adventure.area != AreaId::Outdoors {
        return Err("the hero sits in a boat on dry land");
    }
    if !adventure.has_valid_horse() {
        return Err("the hero's horse is where no horse can be");
    }
    if !adventure.record.is_valid() {
        return Err("the list of a watch is not in order");
    }
    if !adventure.area.is_valid() {
        return Err("the hero is in a place that does not exist");
    }
    if !adventure.knows_only_cities() {
        return Err("the hero has entered a city that does not exist");
    }
    if adventure.pet.is_some_and(|pet| pet.wildness().is_none()) {
        return Err("the hero is followed by something that follows nobody");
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
    use crate::quest::{Deed, QuestId};
    use crate::weapon::WeaponId;
    use crate::world::{BuildingId, refuge};

    fn adventure() -> Adventure {
        let hero = Hero::new("Astrid".into(), Gender::Female, Race::Elf, Class::Samurai);
        let mut adventure = Adventure::new(u64::MAX, hero);
        adventure.skip_prologue();
        adventure.accept(QuestId::WolvesAtTheGate);
        adventure.record(Deed::Killed(crate::foe::FoeKind::Wolf));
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
        let broken: [fn(&mut Adventure); 8] = [
            |a| a.hero.equipped = WeaponId::HuntingBow,
            |a| a.hero.health = 0.0,
            |a| a.hero.mana = 1e9,
            |a| a.hero.level = 0,
            |a| a.clock = -1.0,
            |a| a.pet = Some(crate::foe::FoeKind::Dragon),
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

    #[test]
    fn a_file_from_before_quests_had_stages_is_brought_up_to_date() {
        use crate::quest::QuestId;
        let wolves = QuestId::WolvesAtTheGate;
        let mut old = adventure();
        old.accept(wolves);
        let mut file: serde_json::Value = serde_json::from_str(&to_json(&old).unwrap()).unwrap();
        file["version"] = 3.into();
        let journal = &mut file["adventure"]["journal"];
        journal.as_object_mut().unwrap().remove("trails");
        journal.as_object_mut().unwrap().remove("items");
        journal["quests"]["WolvesAtTheGate"]["Active"]["count"] = 5.into();
        let mut loaded = from_json(&file.to_string()).unwrap();
        // The wolves are dead, so Maren is waiting.
        assert_eq!(loaded.journal.stage(wolves), Some(1));
        assert!(!loaded.complete(wolves, 0, None).events.is_empty());
    }

    #[test]
    fn a_hero_from_before_the_prologue_does_not_have_to_play_it() {
        let hero = Hero::new("Astrid".into(), Gender::Female, Race::Elf, Class::Mage);
        let text = to_json(&Adventure::new(1, hero)).unwrap();
        let prologue = QuestId::TheNightItFlewOver;
        assert!(!from_json(&text).unwrap().journal.is_done(prologue));
        let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
        file["version"] = 5.into();
        let mut loaded = from_json(&file.to_string()).unwrap();
        assert!(loaded.journal.is_done(prologue));
        assert!(loaded.accept(QuestId::WolvesAtTheGate));
    }

    #[test]
    fn a_file_from_the_smaller_world_keeps_the_hero_where_they_were() {
        let (shore, market) = (PlaceId::Saltmere, PlaceId::Aldermark);
        for (area, moved) in [(AreaId::Outdoors, HEARTH), (AreaId::City(market), (21, 17))] {
            let mut old = adventure();
            let there = match area {
                AreaId::Outdoors => crate::world::tile_centre(shore.info().tile),
                _ => refuge(market).1,
            };
            old.area = area;
            old.record(Deed::Discovered(PlaceId::WolfDen));
            old.position = (
                there.0 - moved.0 as f32 * TILE,
                there.1 - moved.1 as f32 * TILE,
            );
            let text = to_json(&old).unwrap();
            let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
            file["version"] = 4.into();
            file["adventure"].as_object_mut().unwrap().remove("survey");
            let loaded = from_json(&file.to_string()).unwrap();
            assert_eq!(loaded.position, there);
            assert!(loaded.survey.covers(PlaceId::WolfDen.info().tile, 0));
            assert!(!loaded.survey.covers(PlaceId::Qaresh.info().tile, 0));
        }
    }

    #[test]
    fn a_file_from_before_the_sea_keeps_the_hero_and_the_map_where_they_were() {
        let sea = SEA as f32 * TILE;
        for (area, moved) in [
            (AreaId::Outdoors, sea),
            (AreaId::City(PlaceId::Aldermark), 0.0),
        ] {
            let mut old = adventure();
            old.area = area;
            let text = to_json(&old).unwrap();
            let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
            file["version"] = 6.into();
            let loaded = from_json(&file.to_string()).unwrap();
            let there = (old.position.0 + moved, old.position.1 + moved);
            assert_eq!(loaded.position, there);
        }
    }

    #[test]
    fn a_file_from_before_the_days_were_longer_keeps_its_time_of_day() {
        let mut old = adventure();
        old.clock = 300.0;
        let text = to_json(&old).unwrap();
        let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
        file["version"] = 7.into();
        assert_eq!(from_json(&file.to_string()).unwrap().hour(), 12.0);
    }

    #[test]
    fn a_file_from_before_weapons_could_be_improved_still_loads() {
        let old = adventure();
        let text = to_json(&old).unwrap();
        let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
        let hero = file["adventure"]["hero"].as_object_mut().unwrap();
        assert!(hero.remove("upgrades").is_some() && hero.remove("ore").is_some());
        let loaded = from_json(&file.to_string()).unwrap();
        assert_eq!(loaded.hero.ore, 0);
        assert_eq!(loaded.hero.upgrade_of(loaded.hero.equipped), 0);
        assert_eq!(loaded.hero.weapons, old.hero.weapons);
    }

    #[test]
    fn an_improved_weapon_is_saved() {
        let mut adventure = adventure();
        (adventure.hero.gold, adventure.hero.ore) = (100, 5);
        let weapon = adventure.hero.equipped;
        assert!(adventure.hero.improve_weapon(weapon));
        let loaded = from_json(&to_json(&adventure).unwrap()).unwrap();
        assert_eq!(loaded.hero.upgrade_of(weapon), 1);
    }

    #[test]
    fn a_stage_that_does_not_exist_is_refused() {
        let mut adventure = adventure();
        adventure.accept(crate::quest::QuestId::WolvesAtTheGate);
        let text = to_json(&adventure).unwrap();
        let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
        file["adventure"]["journal"]["trails"]["WolvesAtTheGate"]["stages"] = vec![9].into();
        assert!(from_json(&file.to_string()).is_err());
    }
}
