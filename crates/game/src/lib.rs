//! Emberfall: the engine side. Renders the world of `emberfall-core`, reads input and runs the
//! real-time parts such as movement, projectiles and foes.

mod actor;
mod ambience;
mod art;
mod autosave;
mod awakening;
mod boat;
mod combat;
mod controls;
mod foes;
mod folk;
mod happenings;
mod held;
mod hints;
mod hud;
mod light;
mod menu;
mod minimap;
mod music;
mod outline;
mod player;
mod remains;
mod road;
mod routines;
mod settings;
mod sound;
mod storage;
mod taming;
mod terrain;
mod travel;
mod watch;

use std::sync::Arc;

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::noise::Rng;
use emberfall_core::world::{AreaId, AreaMap, Woods};

pub use combat::Strike;
pub use controls::Control;
pub use foes::Foe;
pub use menu::{Menu, Moment, Page, Scale};
pub use music::MusicPlugin;
pub use player::Player;
pub use sound::SoundPlugin;
pub use storage::{Saves, Slot};
pub use watch::Guard;

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Title,
    /// The story of how a new hero comes back.
    Awakening,
    /// Lasts a moment: clears the previous world and generates the next one.
    Loading,
    World,
}

/// The running playthrough.
#[derive(Resource, Deref, DerefMut)]
pub struct Session {
    #[deref]
    pub adventure: Adventure,
    /// Where this hero is saved.
    pub slot: Slot,
}

/// The area the hero is in.
#[derive(Resource, Deref)]
pub struct Land {
    #[deref]
    map: Arc<AreaMap>,
    /// Whether trees hold up those who walk there. The player decides.
    woods: Woods,
}

impl Land {
    /// Moves somebody on foot as far as they can get, sliding along whatever is in the way.
    pub fn slide(&self, from: (f32, f32), by: (f32, f32), half: f32) -> (f32, f32) {
        self.map.slide(from, by, half, self.woods)
    }
}

/// The outdoors. Kept in memory while the hero is inside, so that the map can show it and
/// stepping out takes no time.
#[derive(Resource, Deref)]
struct Country(Arc<AreaMap>);

#[derive(Resource, Deref, DerefMut)]
struct Dice(Rng);

/// Gameplay systems, in order. They stand still while a menu is open.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Play {
    /// The hero and foes decide and move.
    Act,
    /// Hits land and their consequences are settled.
    Resolve,
    /// Pictures catch up with the state.
    Present,
}

pub struct EmberfallPlugin;

impl Plugin for EmberfallPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Scene>()
            .init_resource::<art::Art>()
            .init_resource::<controls::Bindings>()
            .configure_sets(
                Update,
                (Play::Act, Play::Resolve, Play::Present).chain().run_if(
                    in_state(Scene::World)
                        .and_then(menu::is_closed)
                        .and_then(travel::is_staying),
                ),
            )
            .add_systems(OnEnter(Scene::Loading), load_world)
            .add_plugins((
                actor::plugin,
                (ambience::plugin, autosave::plugin, awakening::plugin),
                combat::plugin,
                folk::plugin,
                foes::plugin,
                happenings::plugin,
                hud::plugin,
                light::plugin,
                menu::plugin,
                player::plugin,
                held::plugin,
                (
                    boat::plugin,
                    hints::plugin,
                    minimap::plugin,
                    outline::plugin,
                    remains::plugin,
                    settings::plugin,
                    taming::plugin,
                ),
                (road::plugin, routines::plugin, watch::plugin),
                terrain::plugin,
                travel::plugin,
            ));
    }
}

fn load_world(
    mut commands: Commands,
    mut session: ResMut<Session>,
    country: Option<Res<Country>>,
    settings: Res<settings::Settings>,
    mut scene: ResMut<NextState<Scene>>,
) {
    let seed = session.seed;
    let country = match country {
        Some(known) if known.seed() == seed => known.0.clone(),
        _ => {
            let map = Arc::new(AreaMap::generate(seed, AreaId::Outdoors));
            commands.insert_resource(Country(map.clone()));
            map
        }
    };
    let enter = |area| match area {
        AreaId::Outdoors => country.clone(),
        _ => Arc::new(AreaMap::generate(seed, area)),
    };
    session.launch_boats(&country);
    let mut land = enter(session.area);
    // A save from an edited file could stand inside a wall.
    let (x, y) = session.position;
    let is_safe = if session.aboard().is_some() {
        land.floats(x, y)
    } else {
        land.fits_among_trees(x, y, player::HALF_WIDTH)
    };
    if !is_safe {
        session.seek_refuge();
        land = enter(session.area);
    }
    commands.insert_resource(Dice(Rng::new(seed ^ session.clock.to_bits() as u64)));
    commands.insert_resource(Land {
        map: land,
        woods: settings.woods(),
    });
    scene.set(Scene::World);
}
