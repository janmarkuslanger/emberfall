use bevy::prelude::*;
use emberfall::{EmberfallPlugin, MusicPlugin, Saves, SoundPlugin};

fn main() -> AppExit {
    let saves = match Saves::in_user_data() {
        Ok(saves) => saves,
        Err(error) => {
            eprintln!("Emberfall cannot start: {error}");
            return AppExit::error();
        }
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Emberfall".into(),
                        resolution: (1280, 720).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(saves)
        .add_plugins((EmberfallPlugin, MusicPlugin, SoundPlugin))
        .run()
}
