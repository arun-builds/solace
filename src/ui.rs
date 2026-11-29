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

fn world_block() -> Block<'static> {
    Block::default()
        .title(" Solace / Starfield ")
        .borders(Borders::ALL)
}

pub fn world_area(area: Rect) -> Rect {
    let (world, _) = layout(area);

    world_block().inner(world)
}

pub fn render(frame: &mut Frame, app: &App) {
    let (world, footer) = layout(frame.area());

    let block = world_block();
    let inner = block.inner(world);

    // Render border
    frame.render_widget(block, world);

    // Render world
    frame.render_widget(&app.starfield, inner);

    // Determine status
    let status = if app.paused { "Paused" } else { "Running" };

    let controls = Paragraph::new(format!(
        "[q] Quit  [Space] Pause  |  Stars: {}  |  {}",
        app.starfield.star_count(),
        status,
    ))
    .style(Style::default().fg(Color::Gray));

    frame.render_widget(controls, footer);
}
