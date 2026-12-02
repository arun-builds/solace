use rand::RngExt;

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use super::World;

const DEFAULT_WIND: f32 = 4.0;

struct Raindrop {
    x: f32,
    y: f32,
    speed: f32,
    depth: u8,
    color: Color,
}

impl Raindrop {
    fn random(width: u16, height: u16) -> Self {
        let mut rng = rand::rng();

        let depth = rng.random_range(1..=3);

        let (speed, color) = match depth {
            1 => (rng.random_range(6.0..10.0), Color::Rgb(52, 77, 101)),

            2 => (rng.random_range(12.0..18.0), Color::Rgb(100, 134, 161)),

            3 => (rng.random_range(20.0..28.0), Color::Rgb(160, 189, 213)),

            _ => unreachable!(),
        };

        Self {
            x: rng.random_range(0.0..width as f32),
            y: rng.random_range(0.0..height as f32),
            speed,
            depth,
            color,
        }
    }

    fn update(&mut self, width: u16, height: u16, wind: f32, dt: f32) {
        // Horizontal movement
        self.x = (self.x + wind * dt).rem_euclid(width as f32);

        // Vertical movement
        self.y += self.speed * dt;

        // Recycle the particle
        if self.y >= height as f32 {
            let mut rng = rand::rng();

            self.y = self.y.rem_euclid(height as f32);

            self.x = rng.random_range(0.0..width as f32);
        }
    }

    fn symbol(&self, wind: f32) -> char {
        if self.depth == 1 {
            return '.';
        }

        if wind > 1.0 {
            '\\'
        } else if wind < -1.0 {
            '/'
        } else {
            '|'
        }
    }
}

pub struct RainWorld {
    drops: Vec<Raindrop>,
    width: u16,
    height: u16,
    wind: f32,
}

impl RainWorld {
    pub fn new() -> Self {
        Self {
            drops: Vec::new(),
            width: 0,
            height: 0,
            wind: DEFAULT_WIND,
        }
    }
}

impl World for RainWorld {
    fn name(&self) -> &str {
        "Rainfall"
    }

    fn resize(&mut self, width: u16, height: u16) {
        if self.width == width && self.height == height {
            return;
        }

        self.width = width;
        self.height = height;

        self.drops.clear();

        if width == 0 || height == 0 {
            return;
        }

        // Calculate particle count based on area
        let area = width as usize * height as usize;

        let drop_count = (area / 12).max(1);

        self.drops.reserve(drop_count);

        // Generate raindrops
        for _ in 0..drop_count {
            self.drops.push(Raindrop::random(width, height));
        }

        // Render distant particles first
        self.drops.sort_by_key(|drop| drop.depth);
    }

    fn update(&mut self, dt: f32) {
        if self.width == 0 || self.height == 0 {
            return;
        }

        for drop in &mut self.drops {
            drop.update(self.width, self.height, self.wind, dt);
        }
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        for drop in &self.drops {
            let x = drop.x as u16;
            let y = drop.y as u16;

            if x >= area.width || y >= area.height {
                continue;
            }

            buf[(area.x + x, area.y + y)]
                .set_char(drop.symbol(self.wind))
                .set_fg(drop.color);
        }
    }

    fn ambient_sound(&self) -> Option<&str> {
        Some("assets/sounds/rain.mp3")
    }
}
