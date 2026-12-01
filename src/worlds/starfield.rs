use rand::RngExt;

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use super::World;

const STAR_COUNT: usize = 100;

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

pub struct Starfield {
    stars: Vec<Star>,
    width: u16,
    height: u16,
}

impl Starfield {
    pub fn new() -> Self {
        Self {
            stars: Vec::new(),
            width: 0,
            height: 0,
        }
    }
}

impl World for Starfield {
    fn name(&self) -> &str {
        "Starfield"
    }

    fn resize(&mut self, width: u16, height: u16) {
        if self.width == width && self.height == height {
            return;
        }

        self.width = width;
        self.height = height;

        self.stars.clear();

        if width == 0 || height == 0 {
            return;
        }

        for _ in 0..STAR_COUNT {
            self.stars.push(Star::random(width, height));
        }
    }

    fn update(&mut self, dt: f32) {
        if self.width == 0 {
            return;
        }

        for star in &mut self.stars {
            star.update(self.width, dt);
        }
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        for star in &self.stars {
            let x = star.x as u16;
            let y = star.y;

            if x >= area.width || y >= area.height {
                continue;
            }

            buf[(area.x + x, area.y + y)]
                .set_char(star.symbol)
                .set_fg(star.color);
        }
    }
}
