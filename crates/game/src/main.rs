use bevy::prelude::*;
use emberfall::{EmberfallPlugin, MusicPlugin, SaveSlot};

fn main() -> AppExit {
    let save_slot = match SaveSlot::in_user_data() {
        Ok(slot) => slot,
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
        .insert_resource(save_slot)
        .add_plugins((EmberfallPlugin, MusicPlugin))
        .run()
}
