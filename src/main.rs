mod app;
mod audio;
mod ui;
mod worlds;

use std::error::Error;

use app::App;
use audio::AudioEngine;

fn main() -> Result<(), Box<dyn Error>> {
    let audio = AudioEngine::new("assets/music")?;

    let mut app = App::new(audio);

    let mut terminal = ratatui::init();

    let result = app.run(&mut terminal);

    ratatui::restore();

    result
}
