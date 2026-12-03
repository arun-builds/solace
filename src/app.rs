use std::{
    error::Error,
    thread,
    time::{Duration, Instant},
};

use crate::config::Config;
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
    pub fn new(audio: AudioEngine, world_kind: WorldKind) -> Self {
        Self {
            running: true,
            paused: false,

            world: world_kind.create(),
            audio,

            world_kind,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn Error>> {
        // Initialize sound for the starting world
        self.audio.set_ambient(self.world.ambient_sound())?;

        let mut last_frame = Instant::now();

        while self.running {
            self.handle_events()?;

            if !self.running {
                break;
            }

            let size = terminal.size()?;

            let area = Rect::new(0, 0, size.width, size.height);

            let world_area = ui::world_area(area);

            self.world.resize(world_area.width, world_area.height);

            let now = Instant::now();

            let dt = now.duration_since(last_frame).as_secs_f32();

            last_frame = now;

            self.update(dt)?;

            terminal.draw(|frame| {
                ui::render(frame, self);
            })?;

            thread::sleep(Duration::from_millis(33));
        }

        Ok(())
    }

    fn update(&mut self, dt: f32) -> Result<(), Box<dyn Error>> {
        self.audio.update()?;

        if !self.paused {
            self.world.update(dt);
        }

        Ok(())
    }

    pub fn save_preferences(&self, config: &mut Config) {
        // General preferences
        config.general.default_world = self.world_kind;

        // Music preferences
        config.audio.volume = self.audio.volume();
        config.audio.muted = self.audio.is_muted();

        // Environmental audio preferences
        config.audio.ambient_volume = self.audio.ambient_volume();

        config.audio.ambient_muted = self.audio.is_ambient_muted();
    }

    fn switch_world(&mut self) -> Result<(), Box<dyn Error>> {
        let next_kind = self.world_kind.next();
        let next_world = next_kind.create();

        // Load sound for the next world
        self.audio.set_ambient(next_world.ambient_sound())?;

        // Replace the active world
        self.world_kind = next_kind;
        self.world = next_world;

        Ok(())
    }

    fn handle_events(&mut self) -> Result<(), Box<dyn Error>> {
        while event::poll(Duration::ZERO)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    // App
                    KeyCode::Char('q') => {
                        self.running = false;
                    }

                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        self.running = false;
                    }

                    // World
                    KeyCode::Char(' ') => {
                        self.paused = !self.paused;
                    }

                    KeyCode::Char('w') => {
                        self.switch_world()?;
                    }

                    // Music
                    KeyCode::Char('p') => {
                        self.audio.toggle_pause();
                    }

                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        self.audio.increase_volume();
                    }

                    KeyCode::Char('-') => {
                        self.audio.decrease_volume();
                    }

                    KeyCode::Char('m') => {
                        self.audio.toggle_mute();
                    }

                    KeyCode::Char('n') => {
                        self.audio.next_track()?;
                    }

                    KeyCode::Char('b') => {
                        self.audio.previous_track()?;
                    }

                    // Ambient
                    KeyCode::Char(']') => {
                        self.audio.increase_ambient_volume();
                    }

                    KeyCode::Char('[') => {
                        self.audio.decrease_ambient_volume();
                    }

                    KeyCode::Char('a') => {
                        self.audio.toggle_ambient_mute();
                    }

                    KeyCode::Char('r') => {
                        self.audio.toggle_radio()?;
                    }

                    _ => {}
                }
            }

            if !self.running {
                break;
            }
        }

        Ok(())
    }
}
