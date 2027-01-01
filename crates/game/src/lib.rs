//! Emberfall: the engine side. Renders the world of `emberfall-core`, reads input and runs the
//! real-time parts such as movement, projectiles and foes.

mod actor;
mod ambience;
mod art;
mod combat;
mod controls;
mod foes;
mod folk;
mod hud;
mod light;
mod menu;
mod music;
mod player;
mod storage;
mod terrain;

use bevy::prelude::*;
use emberfall_core::adventure::Adventure;
use emberfall_core::noise::Rng;
use emberfall_core::world::{WorldMap, village_square};

pub use combat::Strike;
pub use controls::Control;
pub use foes::Foe;
pub use menu::{Menu, Page};
pub use music::MusicPlugin;
pub use player::Player;
pub use storage::{Saves, Slot};

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Title,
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

/// The generated world of the running playthrough.
#[derive(Resource, Deref)]
pub struct Land(pub WorldMap);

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
            .init_resource::<music::MusicOn>()
            .init_resource::<controls::Bindings>()
            .configure_sets(
                Update,
                (Play::Act, Play::Resolve, Play::Present)
                    .chain()
                    .run_if(in_state(Scene::World).and_then(menu::is_closed)),
            )
            .add_systems(OnEnter(Scene::Loading), load_world)
            .add_plugins((
                actor::plugin,
                ambience::plugin,
                combat::plugin,
                folk::plugin,
                foes::plugin,
                hud::plugin,
                light::plugin,
                menu::plugin,
                player::plugin,
                terrain::plugin,
            ));
    }
}

fn load_world(
    mut commands: Commands,
    mut session: ResMut<Session>,
    mut scene: ResMut<NextState<Scene>>,
) {
    let land = WorldMap::generate(session.seed);
    // A save from an edited file could stand inside a wall.
    let (x, y) = session.position;
    if !land.fits(x, y, player::HALF_WIDTH) {
        session.position = village_square(emberfall_core::world::nearest_village((x, y)));
    }
    commands.insert_resource(Dice(Rng::new(
        session.seed ^ session.clock.to_bits() as u64,
    )));
    commands.insert_resource(Land(land));
    scene.set(Scene::World);
}
