mod app;
mod ui;
mod worlds;

use app::App;
use std::io;

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();

    let mut app = App::new();

    let result = app.run(&mut terminal);

    ratatui::restore();

    result
}
