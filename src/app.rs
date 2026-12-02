use std::io;
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use ratatui::{DefaultTerminal, layout::Rect};

use crate::audio::AudioEngine;
use crate::ui;
use crate::worlds::{World, WorldKind};

pub struct App {
    pub running: bool,
    pub paused: bool,

    pub world: Box<dyn World>,
    pub audio: AudioEngine,

    world_kind: WorldKind,
}

impl App {
    pub fn new(audio: AudioEngine) -> Self {
        let world_kind = WorldKind::Starfield;

        Self {
            running: true,
            paused: false,

            world: world_kind.create(),
            audio,

            world_kind,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut last_frame = Instant::now();

        while self.running {
            // Handle input
            self.handle_events()?;

            if !self.running {
                break;
            }

            // Retrieve terminal dimensions
            let size = terminal.size()?;

            let area = Rect::new(0, 0, size.width, size.height);

            let world_area = ui::world_area(area);

            // Synchronize the active world
            self.world.resize(world_area.width, world_area.height);

            // Calculate delta time
            let now = Instant::now();

            let dt = now.duration_since(last_frame).as_secs_f32();

            last_frame = now;

            // Update simulation
            self.update(dt);

            // Render the current state
            terminal.draw(|frame| {
                ui::render(frame, self);
            })?;

            thread::sleep(Duration::from_millis(33));
        }

        Ok(())
    }

    fn update(&mut self, dt: f32) {
        if !self.paused {
            self.world.update(dt);
        }
    }

    fn switch_world(&mut self) {
        self.world_kind = self.world_kind.next();

        self.world = self.world_kind.create();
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

                    KeyCode::Char('w') => {
                        self.switch_world();
                    }

                    _ => {}
                }
            }
        }

        Ok(())
    }
}
