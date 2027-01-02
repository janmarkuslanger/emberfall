//! What the player has chosen about sound, the window and saving. It applies to every hero.

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use emberfall_core::world::Woods;
use serde::{Deserialize, Serialize};

use crate::Land;

/// How loud something is, from silence to `Volume::FULL`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Volume(u8);

impl Volume {
    const FULL: Self = Self(5);

    /// One step louder, and from the loudest back to silence.
    pub fn next(self) -> Self {
        Self((self.0 + 1) % (Self::FULL.0 + 1))
    }

    /// From 0 to 1.
    pub fn share(self) -> f32 {
        self.0 as f32 / Self::FULL.0 as f32
    }

    pub fn label(self) -> String {
        match self.0 {
            0 => "off".into(),
            _ => format!("{:.0} %", self.share() * 100.0),
        }
    }
}

impl TryFrom<u8> for Volume {
    type Error = String;

    fn try_from(steps: u8) -> Result<Self, String> {
        if steps > Self::FULL.0 {
            return Err(format!("there is no volume {steps}"));
        }
        Ok(Self(steps))
    }
}

impl From<Volume> for u8 {
    fn from(volume: Volume) -> Self {
        volume.0
    }
}

#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: Volume,
    pub sounds: Volume,
    pub fullscreen: bool,
    /// Whether the small map is shown in the corner.
    pub minimap: bool,
    /// Whether the quests that are not followed are listed below the one that is.
    pub quest_list: bool,
    /// Whether the hero is also saved without being asked.
    pub autosave: bool,
    /// Whether one can walk through trees instead of around them.
    pub open_woods: bool,
}

impl Settings {
    pub fn woods(&self) -> Woods {
        match self.open_woods {
            true => Woods::Open,
            false => Woods::Dense,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music: Volume(4),
            sounds: Volume(4),
            fullscreen: false,
            minimap: true,
            quest_list: true,
            autosave: true,
            open_woods: true,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Settings>().add_systems(
        Update,
        (size_window, open_woods).run_if(resource_changed::<Settings>),
    );
}

fn open_woods(settings: Res<Settings>, land: Option<ResMut<Land>>) {
    if let Some(mut land) = land {
        // It is still the same land, and nobody has just arrived there.
        land.bypass_change_detection().woods = settings.woods();
    }
}

fn size_window(settings: Res<Settings>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let mode = if settings.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    for mut window in &mut windows {
        if window.mode != mode {
            window.mode = mode;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_go_round_from_loud_to_silent() {
        let mut volume = Volume::FULL;
        assert_eq!((volume.share(), volume.label().as_str()), (1.0, "100 %"));
        volume = volume.next();
        assert_eq!((volume.share(), volume.label().as_str()), (0.0, "off"));
        assert_eq!(volume.next().label(), "20 %");
    }

    #[test]
    fn files_may_lack_settings_but_not_hold_impossible_ones() {
        let read = |text: &str| serde_json::from_str::<Settings>(text);
        assert_eq!(read("{}").unwrap(), Settings::default());
        assert!(read(r#"{"fullscreen": true}"#).unwrap().fullscreen);
        assert!(read(r#"{"music": 6}"#).is_err());
    }

    #[test]
    fn the_window_follows_the_settings() {
        let mut app = App::new();
        app.add_plugins(plugin);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        for fullscreen in [true, false] {
            app.world_mut().resource_mut::<Settings>().fullscreen = fullscreen;
            app.update();
            let mode = app.world().get::<Window>(window).unwrap().mode;
            assert_eq!(mode != WindowMode::Windowed, fullscreen);
        }
    }
}
