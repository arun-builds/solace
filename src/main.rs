mod app;
mod audio;
mod ui;
mod worlds;

use std::error::Error;

use app::App;
use audio::AudioEngine;

fn main() -> Result<(), Box<dyn Error>> {
    // Initialize audio before changing terminal state
    let audio = AudioEngine::new("assets/music/ambient.mp3")?;

    // Transfer ownership to the application
    let mut app = App::new(audio);

    // Initialize the terminal
    let mut terminal = ratatui::init();

    // Run the application
    let result = app.run(&mut terminal);

    // Restore the terminal
    ratatui::restore();

    // Propagate application errors
    result?;

    Ok(())
}
