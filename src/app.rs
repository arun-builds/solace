use std::io;
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use ratatui::{DefaultTerminal, layout::Rect};

use crate::ui;
use crate::worlds::starfield::Starfield;

pub struct App {
    pub running: bool,
    pub paused: bool,
    pub starfield: Starfield,
}

impl App {
    pub fn new() -> Self {
        Self {
            running: true,
            paused: false,
            starfield: Starfield::new(),
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut last_frame = Instant::now();

        while self.running {
            // Handle keyboard input
            self.handle_events()?;

            if !self.running {
                break;
            }

            // Retrieve terminal dimensions
            let size = terminal.size()?;

            let area = Rect::new(0, 0, size.width, size.height);

            let world_area = ui::world_area(area);

            // Synchronize world dimensions
            self.starfield.resize(world_area.width, world_area.height);

            // Calculate delta time
            let now = Instant::now();

            let dt = now.duration_since(last_frame).as_secs_f32();

            last_frame = now;

            // Update simulation
            self.update(dt);

            // Render application
            terminal.draw(|frame| {
                ui::render(frame, self);
            })?;

            thread::sleep(Duration::from_millis(33));
        }

        Ok(())
    }

    fn update(&mut self, dt: f32) {
        if !self.paused {
            self.starfield.update(dt);
        }
    }

    fn handle_events(&mut self) -> io::Result<()> {
        while event::poll(Duration::ZERO)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') => {
                        self.running = false;
                    }

                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        self.running = false;
                    }

                    KeyCode::Char(' ') => {
                        self.paused = !self.paused;
                    }

                    _ => {}
                }
            }
        }

        Ok(())
    }
}
