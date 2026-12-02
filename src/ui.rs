use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

fn layout(area: Rect) -> (Rect, Rect, Rect) {
    let areas = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(area);

    (areas[0], areas[1], areas[2])
}

fn world_block(name: &str) -> Block<'static> {
    Block::default()
        .title(format!(" Solace / {} ", name))
        .borders(Borders::ALL)
}

pub fn world_area(area: Rect) -> Rect {
    let (world, _, _) = layout(area);

    world_block("").inner(world)
}

pub fn render(frame: &mut Frame, app: &App) {
    let (world, audio, footer) = layout(frame.area());

    // World

    let block = world_block(app.world.name());

    let inner = block.inner(world);

    frame.render_widget(block, world);

    app.world.render(inner, frame.buffer_mut());

    // Audio

    let volume = app.audio.volume() * 100.0;

    let audio_player = Paragraph::new(format!("♫ ambient.mp3 | Looping | Vol: {:.0}%", volume,))
        .block(Block::default().title(" Audio ").borders(Borders::ALL))
        .style(Style::default().fg(Color::Gray));

    frame.render_widget(audio_player, audio);

    // Footer

    let status = if app.paused { "Paused" } else { "Running" };

    let controls = Paragraph::new(format!(
        "[q] Quit [w] World [Space] Pause world | {}",
        status,
    ))
    .style(Style::default().fg(Color::Gray));

    frame.render_widget(controls, footer);
}
