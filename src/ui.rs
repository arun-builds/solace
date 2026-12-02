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
        Constraint::Length(6),
        Constraint::Length(3),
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
        Constraint::Length(1),
    ])
    .split(inner);

    // Track title

    let icon = if app.audio.is_paused() { "II" } else { ">" };

    let title = if app.audio.is_radio() {
        format!("{} {} [RADIO]", icon, app.audio.track_name(),)
    } else {
        format!(
            "{} {} [{}/{}]",
            icon,
            app.audio.track_name(),
            app.audio.track_number(),
            app.audio.track_count(),
        )
    };

    frame.render_widget(
        Paragraph::new(title).style(Style::default().fg(Color::White)),
        rows[0],
    );

    // Playback status

    let position = app.audio.position();
    let duration = app.audio.duration();

    if app.audio.is_connecting() {
        frame.render_widget(
            Paragraph::new("Connecting to radio...").style(Style::default().fg(Color::Yellow)),
            rows[1],
        );
    } else if let Some(error) = app.audio.radio_error() {
        frame.render_widget(
            Paragraph::new(error).style(Style::default().fg(Color::Red)),
            rows[1],
        );
    } else if app.audio.is_radio() {
        frame.render_widget(
            Paragraph::new("● LIVE STREAM").style(Style::default().fg(Color::Green)),
            rows[1],
        );
    } else {
        let progress = match duration {
            Some(total) if !total.is_zero() => {
                (position.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
            }

            _ => 0.0,
        };

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(Color::Cyan))
            .ratio(progress)
            .label(format!("{:.0}%", progress * 100.0));

        frame.render_widget(gauge, rows[1]);
    }

    // Music information

    let time = if app.audio.is_radio() {
        format!("Listening: {}", format_time(position))
    } else {
        let total = match duration {
            Some(value) => format_time(value),
            None => String::from("--:--"),
        };

        format!("{} / {}", format_time(position), total,)
    };

    let volume = if app.audio.is_muted() {
        String::from("Muted")
    } else {
        format!("{:.0}%", app.audio.volume() * 100.0)
    };

    let info = Paragraph::new(format!("{} | Music: {}", time, volume,))
        .style(Style::default().fg(Color::Gray));

    frame.render_widget(info, rows[2]);

    // ==================== ENVIRONMENTAL AUDIO ====================

    let ambient_status = if !app.audio.has_ambient() {
        String::from("Inactive")
    } else if app.audio.is_ambient_muted() {
        String::from("Muted")
    } else {
        format!("Playing | Vol: {:.0}%", app.audio.ambient_volume() * 100.0,)
    };

    let ambient = Paragraph::new(format!("Ambient: {}", ambient_status,))
        .style(Style::default().fg(Color::Gray));

    frame.render_widget(ambient, rows[3]);
}

// footer

fn render_footer(frame: &mut Frame, app: &App, area: Rect) {
    let world_status = if app.paused { "Paused" } else { "Running" };

    let controls = Paragraph::new(format!(
        "[q] Quit [w] World [Space] Animation ({})\n\
         Music: [p] Pause [r] Radio [n/b] Track [+/-] Vol [m] Mute\n\
         Ambient: [[/]] Volume [a] Mute",
        world_status,
    ))
    .style(Style::default().fg(Color::Gray));

    frame.render_widget(controls, area);
}

// utilities

fn format_time(duration: Duration) -> String {
    let seconds = duration.as_secs();

    format!("{:02}:{:02}", seconds / 60, seconds % 60,)
}
