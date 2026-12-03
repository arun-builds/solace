use serde::{Deserialize, Serialize};

use std::{error::Error, fs, io, path::Path};

use crate::worlds::WorldKind;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub audio: AudioConfig,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub default_world: WorldKind,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            default_world: WorldKind::Starfield,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioConfig {
    pub music_directory: String,

    pub volume: f32,
    pub muted: bool,

    pub ambient_volume: f32,
    pub ambient_muted: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            music_directory: String::from("assets/music"),

            volume: 0.35,
            muted: false,

            ambient_volume: 0.25,
            ambient_muted: false,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        match fs::read_to_string(path) {
            Ok(contents) => {
                let mut config: Self = toml::from_str(&contents)?;

                config.validate();

                Ok(config)
            }

            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let config = Self::default();

                config.save(path)?;

                Ok(config)
            }

            Err(error) => Err(error.into()),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        let contents = toml::to_string_pretty(self)?;

        fs::write(path, contents)?;

        Ok(())
    }

    fn validate(&mut self) {
        let defaults = AudioConfig::default();

        self.audio.volume = normalize_volume(self.audio.volume, defaults.volume);

        self.audio.ambient_volume =
            normalize_volume(self.audio.ambient_volume, defaults.ambient_volume);
    }
}

fn normalize_volume(value: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        default
    }
}
