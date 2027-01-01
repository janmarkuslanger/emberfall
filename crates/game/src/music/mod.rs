//! Plays the music that fits where the hero is and what they are doing.

mod synth;

use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use emberfall_core::places::PlaceId;
use emberfall_core::world::{AreaId, TILE, tile_centre};
use synth::Mood;

use crate::Session;
use crate::foes::Foe;

const LOUDNESS: f32 = 0.55;
/// Seconds to fade from one piece to another.
const FADE: f32 = 2.5;
/// Battle music lingers this long after the last foe lost interest.
const AFTERMATH: f32 = 4.0;
const EARSHOT: f32 = 260.0;

/// Whether the player wants to hear music.
#[derive(Resource)]
pub struct MusicOn(pub bool);

impl Default for MusicOn {
    fn default() -> Self {
        Self(true)
    }
}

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
            AsyncComputeTaskPool::get().spawn(async move { synth::to_wav(&synth::compose(mood)) });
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

fn blend(
    time: Res<Time>,
    on: Res<MusicOn>,
    session: Option<Res<Session>>,
    foes: Query<(&Foe, &Transform)>,
    mut fighting: Local<f32>,
    mut pieces: Query<(&mut Piece, &mut AudioSink)>,
) {
    let dt = time.delta_secs();
    *fighting -= dt;
    let mut mood = Mood::Wilds;
    if let Some(session) = session {
        let hero = Vec2::from(session.position);
        let hunted = foes
            .iter()
            .any(|(foe, place)| foe.alert && place.translation.truncate().distance(hero) < EARSHOT);
        if hunted {
            *fighting = AFTERMATH;
        }
        if *fighting > 0.0 {
            mood = Mood::Battle;
        } else if session.area != AreaId::Outdoors || is_settled(hero) {
            mood = Mood::Settlement;
        }
    } else {
        *fighting = 0.0;
    }
    for (mut piece, mut sink) in &mut pieces {
        let wanted = if on.0 && piece.mood == mood {
            LOUDNESS
        } else {
            0.0
        };
        let step = LOUDNESS * dt / FADE;
        piece.volume += (wanted - piece.volume).clamp(-step, step);
        sink.set_volume(Volume::Linear(piece.volume));
    }
}

fn is_settled(at: Vec2) -> bool {
    PlaceId::ALL.into_iter().any(|place| {
        let info = place.info();
        let distance = at.distance(tile_centre(info.tile).into()) / TILE;
        info.kind.is_settled() && distance < info.radius as f32 + 4.0
    })
}
