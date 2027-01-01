//! Lets the player hear what happens. It only listens to the game and never changes it.

mod recipes;

use std::collections::{HashMap, HashSet};

use bevy::audio::Volume;
use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::quest::QuestId;
use emberfall_core::weapon::Element;
use emberfall_core::world::{AreaId, AreaMap, Ground, tile_at};

use crate::actor::Actor;
use crate::combat::{Shot, ShotKind, Slash, Strike};
use crate::menu::Menu;
use crate::music::to_wav;
use crate::player::Player;
use crate::settings::Settings;
use crate::{Land, Play, Scene, Session, travel};

const LOUDNESS: f32 = 0.7;
/// Distance between two steps.
const STRIDE: f32 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Sound {
    Swing,
    Dash,
    Arrow,
    Spell(Element),
    Hit,
    Hurt,
    Fallen,
    Step,
    HardStep,
    Door,
    Coins,
    Drink,
    /// A page of a menu opens or changes.
    Page,
    /// A new quest.
    Quest,
    Finished,
    Level,
}

impl Sound {
    const ALL: [Self; 18] = [
        Self::Swing,
        Self::Dash,
        Self::Arrow,
        Self::Spell(Element::Fire),
        Self::Spell(Element::Lightning),
        Self::Spell(Element::Wind),
        Self::Hit,
        Self::Hurt,
        Self::Fallen,
        Self::Step,
        Self::HardStep,
        Self::Door,
        Self::Coins,
        Self::Drink,
        Self::Page,
        Self::Quest,
        Self::Finished,
        Self::Level,
    ];
}

/// Everything to be heard this frame. The same sound twice at once would only be louder.
#[derive(Resource, Default)]
struct Cues(HashSet<Sound>);

#[derive(Resource)]
struct Recordings(HashMap<Sound, Handle<AudioSource>>);

/// Needs the engine's audio, so it is kept apart from the rest of the game.
pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cues>()
            .init_resource::<Remembered>()
            .add_systems(Startup, record)
            .add_systems(OnEnter(Scene::World), |mut known: ResMut<Remembered>| {
                known.0 = None;
            })
            .add_systems(Update, hear_steps.after(Play::Act).in_set(Play::Present))
            .add_systems(
                PostUpdate,
                (
                    hear_fights,
                    hear_changes.run_if(resource_exists::<Session>),
                    hear_doors,
                    hear_pages.run_if(resource_changed::<Menu>),
                    play,
                )
                    .chain(),
            );
    }
}

fn record(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let recordings = Sound::ALL.map(|sound| {
        let bytes = to_wav(&recipes::compose(sound)).into();
        (sound, sources.add(AudioSource { bytes }))
    });
    commands.insert_resource(Recordings(recordings.into()));
}

fn play(
    mut commands: Commands,
    mut cues: ResMut<Cues>,
    recordings: Res<Recordings>,
    settings: Res<Settings>,
    mut count: Local<u32>,
) {
    let volume = LOUDNESS * settings.sounds.share();
    for sound in cues.0.drain() {
        if volume == 0.0 {
            continue;
        }
        // Slightly different each time, or blows and steps would sound like a machine.
        *count += 1;
        let varies = matches!(
            sound,
            Sound::Swing | Sound::Hit | Sound::Hurt | Sound::Step | Sound::HardStep | Sound::Arrow
        );
        let speed = if varies {
            [1.0, 0.92, 1.07, 0.96, 1.11][*count as usize % 5]
        } else {
            1.0
        };
        commands.spawn((
            AudioPlayer::new(recordings.0[&sound].clone()),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(volume))
                .with_speed(speed),
        ));
    }
}

fn hear_steps(
    time: Res<Time>,
    land: Res<Land>,
    session: Res<Session>,
    player: Single<(&Player, &Actor)>,
    mut cues: ResMut<Cues>,
    mut walked: Local<f32>,
    mut was_dashing: Local<bool>,
) {
    let (player, actor) = *player;
    let is_dashing = player.is_dashing();
    if is_dashing && !*was_dashing {
        cues.0.insert(Sound::Dash);
    }
    *was_dashing = is_dashing;
    if !actor.is_walking() || is_dashing {
        *walked = STRIDE / 2.0;
        return;
    }
    *walked += actor.velocity.length() * time.delta_secs();
    if *walked >= STRIDE {
        *walked -= STRIDE;
        cues.0.insert(step_on(&land, session.position));
    }
}

/// What a step sounds like somewhere.
fn step_on(land: &AreaMap, (x, y): (f32, f32)) -> Sound {
    let (x, y) = tile_at(x, y);
    let is_hard = match land.id() {
        AreaId::Interior(_) | AreaId::Cave(_) | AreaId::City(_) => true,
        AreaId::Outdoors => matches!(land.ground(x, y), Ground::Rock),
    };
    if is_hard {
        Sound::HardStep
    } else {
        Sound::Step
    }
}

fn hear_fights(
    mut strikes: MessageReader<Strike>,
    slashes: Query<(), Added<Slash>>,
    shots: Query<&Shot, Added<Shot>>,
    mut cues: ResMut<Cues>,
) {
    if strikes.read().count() > 0 {
        cues.0.insert(Sound::Hit);
    }
    if !slashes.is_empty() {
        cues.0.insert(Sound::Swing);
    }
    cues.0.extend(shots.iter().map(|shot| match shot.kind() {
        ShotKind::Arrow => Sound::Arrow,
        ShotKind::Rope => Sound::Swing,
        ShotKind::Spell(element) => Sound::Spell(element),
    }));
}

fn hear_doors(
    is_leaving: Option<Res<travel::Journey>>,
    mut was_leaving: Local<bool>,
    mut cues: ResMut<Cues>,
) {
    let is_leaving = is_leaving.is_some_and(|journey| !travel::is_staying(journey));
    if is_leaving && !*was_leaving {
        cues.0.insert(Sound::Door);
    }
    *was_leaving = is_leaving;
}

fn hear_pages(menu: Res<Menu>, mut cues: ResMut<Cues>) {
    if menu.page().is_some() {
        cues.0.insert(Sound::Page);
    }
}

/// What the hero was like a moment ago, to hear what has become of it.
#[derive(Resource, Default)]
struct Remembered(Option<Snapshot>);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Snapshot {
    health: f32,
    gold: u32,
    level: u32,
    potions: u32,
    accepted: usize,
    finished: usize,
}

impl Snapshot {
    fn of(adventure: &Adventure) -> Self {
        let (hero, journal) = (&adventure.hero, &adventure.journal);
        let count = |is_counted: &dyn Fn(QuestId) -> bool| {
            QuestId::ALL.into_iter().filter(|q| is_counted(*q)).count()
        };
        Self {
            health: hero.health,
            gold: hero.gold,
            level: hero.level,
            potions: hero.health_potions + hero.mana_potions,
            accepted: count(&|quest| journal.state(quest).is_some()),
            finished: count(&|quest| journal.is_done(quest)),
        }
    }

    /// The sounds of everything that is different now.
    fn until(self, now: Self) -> Vec<Sound> {
        let changes = [
            (now.health <= 0.0 && self.health > 0.0, Sound::Fallen),
            (now.health < self.health && now.health > 0.0, Sound::Hurt),
            (now.gold > self.gold, Sound::Coins),
            (now.potions < self.potions, Sound::Drink),
            (now.accepted > self.accepted, Sound::Quest),
            (now.finished > self.finished, Sound::Finished),
            (now.level > self.level, Sound::Level),
        ];
        let heard = changes.into_iter().filter(|(happened, _)| *happened);
        heard.map(|(_, sound)| sound).collect()
    }
}

fn hear_changes(session: Res<Session>, mut known: ResMut<Remembered>, mut cues: ResMut<Cues>) {
    let now = Snapshot::of(&session);
    if let Some(before) = known.0.replace(now) {
        cues.0.extend(before.until(now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberfall_core::hero::{Class, Gender, Hero, Race};
    use emberfall_core::places::PlaceId;

    /// What is heard when something changes about an adventure.
    fn heard(change: impl Fn(&mut Adventure)) -> Vec<Sound> {
        let hero = Hero::new("Liv".into(), Gender::Female, Race::Elf, Class::Mage);
        let mut adventure = Adventure::new(1, hero);
        adventure.hero.health -= 1.0;
        let before = Snapshot::of(&adventure);
        change(&mut adventure);
        before.until(Snapshot::of(&adventure))
    }

    #[test]
    fn what_happens_to_the_hero_can_be_heard() {
        assert_eq!(heard(|_| {}), []);
        assert_eq!(heard(|a| a.hero.health -= 5.0), [Sound::Hurt]);
        assert_eq!(heard(|a| a.hero.health = 0.0), [Sound::Fallen]);
        assert_eq!(heard(|a| a.hero.gold += 5), [Sound::Coins]);
        assert_eq!(heard(|a| a.hero.gold -= 5), []);
        assert_eq!(heard(|a| assert!(a.hero.drink_health())), [Sound::Drink]);
        let quest = QuestId::TheNightItFlewOver;
        assert_eq!(heard(|a| assert!(a.accept(quest))), [Sound::Quest]);
    }

    #[test]
    fn steps_sound_different_on_grass_and_on_stone() {
        let step = |area, place: PlaceId| {
            let land = AreaMap::generate(1, area);
            let (_, at) = emberfall_core::world::refuge(place);
            step_on(&land, at)
        };
        let city = PlaceId::Aldermark;
        assert_eq!(step(AreaId::Outdoors, PlaceId::Hearthvale), Sound::Step);
        assert_eq!(step(AreaId::City(city), city), Sound::HardStep);
    }
}
