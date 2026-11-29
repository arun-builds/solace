use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use rand::RngExt;

use ratatui::{
    DefaultTerminal,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Stylize},
    widgets::{Block, Borders, Paragraph, Widget},
};

use std::io;
use std::thread;
use std::time::{Duration, Instant};

struct Star {
    x: f32,
    y: u16,
    speed: f32,
    symbol: char,
    color: Color,
}

impl Star {
    fn random(width: u16, height: u16) -> Self {
        let mut rng = rand::rng();

        let depth = rng.random_range(1..=3);

        let (symbol, speed, color) = match depth {
            1 => ('.', 2.0, Color::DarkGray),
            2 => ('+', 5.0, Color::Gray),
            3 => ('*', 10.0, Color::White),
            _ => unreachable!(),
        };

        Self {
            x: rng.random_range(0.0..width as f32),
            y: rng.random_range(0..height),
            speed,
            symbol,
            color,
        }
    }

    fn update(&mut self, width: u16, dt: f32) {
        self.x = (self.x + self.speed * dt) % width as f32;
    }
}

// Widget

struct Starfield<'a> {
    stars: &'a [Star],
}

impl Widget for Starfield<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for star in self.stars {
            let x = star.x as u16;
            let y = star.y;

            // Prevent drawing outside the world
            if x >= area.width || y >= area.height {
                continue;
            }

            buf[(area.x + x, area.y + y)]
                .set_char(star.symbol)
                .set_fg(star.color);
        }
    }
}

// World Generation

fn generate_stars(width: u16, height: u16, count: usize) -> Vec<Star> {
    let mut stars = Vec::with_capacity(count);

    for _ in 0..count {
        stars.push(Star::random(width, height));
    }

    stars
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let star_count = 100;

    let mut stars: Vec<Star> = Vec::new();

    let mut world_width = 0;
    let mut world_height = 0;

    let mut paused = false;
    let mut last_frame = Instant::now();

    loop {
        // Handle input
        while event::poll(Duration::ZERO)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') => return Ok(()),

                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(());
                    }

                    KeyCode::Char(' ') => {
                        paused = !paused;
                    }

                    _ => {}
                }
            }
        }

        // Calculate delta time
        let now = Instant::now();
        let dt = now.duration_since(last_frame).as_secs_f32();
        last_frame = now;

        // Construct and render the frame
        terminal.draw(|frame| {
            let areas =
                Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).split(frame.area());

            let world_area = areas[0];
            let footer_area = areas[1];

            // Create the world border
            let block = Block::default().title(" Solace ").borders(Borders::ALL);

            // Calculate usable area inside the border
            let inner_area = block.inner(world_area);

            // Regenerate world when dimensions change
            if inner_area.width != world_width || inner_area.height != world_height {
                world_width = inner_area.width;
                world_height = inner_area.height;

                if world_width > 0 && world_height > 0 {
                    stars = generate_stars(world_width, world_height, star_count);
                } else {
                    stars.clear();
                }
            }

            // Update the simulation
            if !paused && world_width > 0 {
                for star in &mut stars {
                    star.update(world_width, dt);
                }
            }

            // Render the border
            frame.render_widget(block, world_area);

            // Render the starfield
            frame.render_widget(Starfield { stars: &stars }, inner_area);

            // Render footer
            let status = if paused { "Paused" } else { "Running" };

            let footer = Paragraph::new(format!(
                "[q] Quit  [Space] Pause  |  Stars: {}  |  {}",
                stars.len(),
                status,
            ))
            .fg(Color::Gray);

            frame.render_widget(footer, footer_area);
        })?;

        thread::sleep(Duration::from_millis(33));
    }
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();

    let result = run(&mut terminal);

    ratatui::restore();

    result
}
