//! Plays the music that fits where the hero is and what they are doing.

mod nights;
mod pieces;
mod synth;

use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use emberfall_core::daytime::sunlight;
use emberfall_core::places::{PlaceId, PlaceKind};
use emberfall_core::world::{AreaId, AreaMap, Region, distance, tile_at};
use pieces::Mood;

pub use synth::{SAMPLE_RATE, to_wav};

use crate::foes::Foe;
use crate::settings::Settings;
use crate::{Land, Scene, Session};

const LOUDNESS: f32 = 0.55;
/// Seconds to fade from one piece to another.
const FADE: f32 = 2.5;
/// Seconds in which the music of the day turns into that of the night, and back.
const TWILIGHT: f32 = 14.0;
/// How much light has to be left for the music of the day.
const DUSK: f32 = 0.15;
/// Battle music lingers this long after the last foe lost interest.
const AFTERMATH: f32 = 4.0;
const EARSHOT: f32 = 260.0;
/// Seconds in a new place before its music begins, so that a border does not make it waver.
const ARRIVAL: f32 = 2.0;

/// A piece that is still being composed.
#[derive(Component)]
struct Composing(Mood, Task<Vec<u8>>);

#[derive(Component)]
struct Piece {
    mood: Mood,
    volume: f32,
}

/// Needs the engine's audio, so it is kept apart from the rest of the game.
pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, compose)
            .add_systems(Update, (start_finished, blend).chain());
    }
}

/// Composes in the background; the game starts right away and the music joins in.
fn compose(mut commands: Commands) {
    for mood in Mood::ALL {
        let task =
            AsyncComputeTaskPool::get().spawn(async move { synth::to_wav(&pieces::compose(mood)) });
        commands.spawn(Composing(mood, task));
    }
}

fn start_finished(
    mut commands: Commands,
    mut composing: Query<(Entity, &mut Composing)>,
    mut sources: ResMut<Assets<AudioSource>>,
) {
    for (entity, mut piece) in &mut composing {
        let Some(wav) = check_ready(&mut piece.1) else {
            continue;
        };
        let source = sources.add(AudioSource { bytes: wav.into() });
        commands.entity(entity).remove::<Composing>().insert((
            Piece {
                mood: piece.0,
                volume: 0.0,
            },
            AudioPlayer::new(source),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
}

/// The piece that is meant to be heard, and how long another one has been more fitting.
#[derive(Default)]
struct Programme {
    playing: Option<Mood>,
    waited: f32,
    /// Seconds in which the last piece gives way to this one.
    fade: f32,
}

impl Programme {
    fn change_to(&mut self, mood: Mood) {
        let is_same_place = self
            .playing
            .is_some_and(|last| last.by_night() == Some(mood) || mood.by_night() == Some(last));
        self.fade = if is_same_place { TWILIGHT } else { FADE };
        self.playing = Some(mood);
    }
}

fn blend(
    time: Res<Time>,
    settings: Res<Settings>,
    scene: Res<State<Scene>>,
    session: Option<Res<Session>>,
    land: Option<Res<Land>>,
    foes: Query<(&Foe, &Transform)>,
    mut fighting: Local<f32>,
    mut programme: Local<Programme>,
    mut pieces: Query<(Entity, &mut Piece, &mut AudioSink)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    *fighting -= dt;
    let mut mood = Mood::Wilds;
    if *scene.get() == Scene::Awakening {
        mood = Mood::Awakening;
    } else if let (Some(session), Some(land)) = (session, land) {
        let hero = Vec2::from(session.position);
        let hunted = foes
            .iter()
            .any(|(foe, place)| foe.alert && place.translation.truncate().distance(hero) < EARSHOT);
        if hunted {
            *fighting = AFTERMATH;
        }
        mood = if *fighting > 0.0 {
            Mood::Battle
        } else {
            let by_day = mood_at(&land, tile_at(hero.x, hero.y));
            match by_day.by_night() {
                Some(by_night) if sunlight(session.hour()) < DUSK => by_night,
                _ => by_day,
            }
        };
    } else {
        *fighting = 0.0;
    }
    if programme.playing == Some(mood) {
        programme.waited = 0.0;
    } else {
        programme.waited += dt;
        // Nobody waits for the music when a fight breaks out or a story begins.
        let is_urgent = [Some(mood), programme.playing].contains(&Some(Mood::Awakening))
            || mood == Mood::Battle;
        if programme.waited > ARRIVAL || is_urgent || programme.playing.is_none() {
            programme.change_to(mood);
        }
    }
    for (entity, mut piece, mut sink) in &mut pieces {
        let is_wanted = programme.playing == Some(piece.mood);
        let wanted = if is_wanted {
            LOUDNESS * settings.music.share()
        } else {
            0.0
        };
        let step = LOUDNESS * dt / programme.fade.max(FADE);
        let was_heard = piece.volume > 0.0;
        piece.volume += (wanted - piece.volume).clamp(-step, step);
        // The next story is told in time with its music again. A loop cannot be wound back, but
        // without its sink it gets a new one that starts at the beginning.
        if piece.mood == Mood::Awakening && was_heard && piece.volume <= 0.0 {
            commands.entity(entity).remove::<AudioSink>();
            continue;
        }
        sink.set_volume(Volume::Linear(piece.volume));
        // What nobody hears does not have to be played.
        if piece.volume > 0.0 {
            sink.play();
        } else {
            sink.pause();
        }
    }
}

/// The music of a place by day, while nobody is fighting.
fn mood_at(land: &AreaMap, tile: (i32, i32)) -> Mood {
    match land.id() {
        AreaId::City(_) => return Mood::City,
        AreaId::Interior(_) => return Mood::Hearth,
        AreaId::Cave(_) => return Mood::Depths,
        AreaId::Outdoors => {}
    }
    let near = PlaceId::ALL.into_iter().map(PlaceId::info).find(|place| {
        distance(place.tile, tile) < place.radius as f32 + 4.0
            && (place.kind.is_settled() || is_ancient(place.kind))
    });
    match near.map(|place| place.kind) {
        Some(PlaceKind::City) => return Mood::City,
        Some(kind) if kind.is_settled() => return Mood::Settlement,
        Some(_) => return Mood::Ruins,
        None => {}
    }
    match land.region(tile) {
        None | Some(Region::Meadows) => Mood::Wilds,
        Some(Region::Greenwood | Region::Amberwood) => Mood::Woods,
        Some(Region::Gloomwood | Region::BlackFen) => Mood::Fen,
        Some(Region::Tundra | Region::FrozenNorth | Region::PaleWaste | Region::ShatteredPeaks) => {
            Mood::Frost
        }
        Some(Region::Sunscar | Region::Windplains) => Mood::Desert,
        Some(Region::DrownedCoast) => Mood::Coast,
        Some(Region::Ashlands) => Mood::Ash,
        Some(Region::RedShore | Region::Stumplands | Region::Forgelands | Region::HowlingRidge) => {
            Mood::War
        }
    }
}

fn is_ancient(kind: PlaceKind) -> bool {
    matches!(
        kind,
        PlaceKind::Barrow
            | PlaceKind::Ruin
            | PlaceKind::Lair
            | PlaceKind::Shrine
            | PlaceKind::StandingStone
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_place_has_its_own_music() {
        let outdoors = AreaMap::generate(1, AreaId::Outdoors);
        let at = |place: PlaceId| mood_at(&outdoors, place.info().tile);
        assert_eq!(at(PlaceId::Hearthvale), Mood::Settlement);
        assert_eq!(at(PlaceId::Aldermark), Mood::City);
        assert_eq!(at(PlaceId::FallenSanctum), Mood::Ruins);
        let inside = |area| mood_at(&AreaMap::generate(1, area), (20, 20));
        assert_eq!(inside(AreaId::City(PlaceId::Qaresh)), Mood::City);
        assert_eq!(inside(AreaId::Cave(PlaceId::WeepingCave)), Mood::Depths);

        // Out in the country, all other pieces can be heard somewhere.
        let country = (600..2100).step_by(10);
        let tiles = country
            .clone()
            .flat_map(|x| country.clone().map(move |y| (x, y)));
        let overseas = [PlaceId::Stumpfield, PlaceId::NineHammers].map(|camp| camp.info().tile);
        let tiles = tiles.chain(overseas);
        let heard: std::collections::HashSet<_> =
            tiles.map(|tile| mood_at(&outdoors, tile)).collect();
        for mood in Mood::ALL {
            let is_elsewhere = matches!(
                mood,
                Mood::Depths | Mood::Hearth | Mood::Battle | Mood::Awakening
            );
            let is_of_the_night = heard.iter().any(|day| day.by_night() == Some(mood));
            assert!(
                is_elsewhere || is_of_the_night || heard.contains(&mood),
                "{mood:?}"
            );
        }
        // Wherever there is a sky above, the night sounds different.
        assert!(heard.iter().all(|mood| mood.by_night().is_some()));
    }

    #[test]
    fn nightfall_takes_its_time_and_a_fight_does_not() {
        let mut programme = Programme::default();
        for (mood, fade) in [
            (Mood::Woods, FADE),
            (Mood::WoodNight, TWILIGHT),
            (Mood::Battle, FADE),
            (Mood::WoodNight, FADE),
            (Mood::TownNight, FADE),
            (Mood::City, TWILIGHT),
        ] {
            programme.change_to(mood);
            assert_eq!(programme.fade, fade, "{mood:?}");
        }
    }
}
