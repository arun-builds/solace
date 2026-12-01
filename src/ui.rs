use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

fn layout(area: Rect) -> (Rect, Rect) {
    let areas = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).split(area);

    (areas[0], areas[1])
}

fn world_block(name: &str) -> Block<'static> {
    Block::default()
        .title(format!(" Solace / {} ", name))
        .borders(Borders::ALL)
}

pub fn world_area(area: Rect) -> Rect {
    let (world, _) = layout(area);

    world_block("").inner(world)
}

pub fn render(frame: &mut Frame, app: &App) {
    let (world, footer) = layout(frame.area());

    let block = world_block(app.world.name());

    let inner = block.inner(world);

    // Render world border
    frame.render_widget(block, world);

    // Render the active world
    app.world.render(inner, frame.buffer_mut());

    // Render controls
    let status = if app.paused { "Paused" } else { "Running" };

    let controls = Paragraph::new(format!("[q] Quit  [w] World  [Space] Pause  |  {}", status,))
        .style(Style::default().fg(Color::Gray));

    frame.render_widget(controls, footer);
}
