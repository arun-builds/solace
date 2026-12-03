mod app;
mod audio;
mod config;
mod ui;
mod worlds;

use std::{error::Error, path::Path};

use app::App;
use audio::AudioEngine;
use config::Config;

fn main() -> Result<(), Box<dyn Error>> {
    let config_path = Path::new("config.toml");

    // Load persistent preferences
    let mut config = Config::load(config_path)?;

    // Initialize audio
    let audio = AudioEngine::new(&config.audio)?;

    // Initialize application
    let mut app = App::new(audio, config.general.default_world);

    // Initialize terminal
    let mut terminal = ratatui::init();

    // Run application
    let result = app.run(&mut terminal);

    // Restore terminal
    ratatui::restore();

    // Propagate application errors
    result?;

    // Extract current preferences
    app.save_preferences(&mut config);

    // Persist preferences
    config.save(config_path)?;

    Ok(())
}
