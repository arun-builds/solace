use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::app::App;

fn layout(area: Rect) -> (Rect, Rect, Rect) {
    let areas = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(5),
        Constraint::Length(2),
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

    render_world(frame, app, world);

    render_audio(frame, app, audio);

    render_footer(frame, app, footer);
}

// world

fn render_world(frame: &mut Frame, app: &App, area: Rect) {
    let block = world_block(app.world.name());

    let inner = block.inner(area);

    frame.render_widget(block, area);

    app.world.render(inner, frame.buffer_mut());
}

// audio

fn render_audio(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().title(" Audio ").borders(Borders::ALL);

    let inner = block.inner(area);

    frame.render_widget(block, area);

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(inner);

    // Track information
    let icon = if app.audio.is_paused() { "II" } else { ">" };

    let title = Paragraph::new(format!(
        "{} {}  [{}/{}]",
        icon,
        app.audio.track_name(),
        app.audio.track_number(),
        app.audio.track_count(),
    ))
    .style(Style::default().fg(Color::White));

    frame.render_widget(title, rows[0]);

    // Playback progress
    let position = app.audio.position();

    let duration = app.audio.duration();

    let progress = match duration {
        Some(total) if !total.is_zero() => {
            (position.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
        }

        _ => 0.0,
    };

    let progress_label = match duration {
        Some(_) => {
            format!("{:.0}%", progress * 100.0)
        }

        None => String::from("--"),
    };

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(Color::Cyan))
        .ratio(progress)
        .label(progress_label);

    frame.render_widget(gauge, rows[1]);

    // Time and volume
    let total_time = match duration {
        Some(value) => format_time(value),

        None => String::from("--:--"),
    };

    let volume = if app.audio.is_muted() {
        String::from("Muted")
    } else {
        format!("Vol: {:.0}%", app.audio.volume() * 100.0,)
    };

    let info = Paragraph::new(format!(
        "{} / {}  |  {}",
        format_time(position),
        total_time,
        volume,
    ))
    .style(Style::default().fg(Color::Gray));

    frame.render_widget(info, rows[2]);
}

//footer

fn render_footer(frame: &mut Frame, app: &App, area: Rect) {
    let world_status = if app.paused { "Paused" } else { "Running" };

    let controls = Paragraph::new(format!(
        "[q] Quit  [w] World  [Space] Animation ({})\n\
         [p] Audio  [n/b] Track  [+/-] Volume  [m] Mute",
        world_status,
    ))
    .style(Style::default().fg(Color::Gray));

    frame.render_widget(controls, area);
}

// utilities
fn format_time(duration: Duration) -> String {
    let seconds = duration.as_secs();

    let minutes = seconds / 60;

    let remaining = seconds % 60;

    format!("{:02}:{:02}", minutes, remaining)
}
