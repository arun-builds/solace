pub mod rain;
pub mod starfield;

use ratatui::{buffer::Buffer, layout::Rect};

use self::{rain::RainWorld, starfield::Starfield};
use serde::{Deserialize, Serialize};

pub trait World {
    fn name(&self) -> &str;

    fn resize(&mut self, width: u16, height: u16);

    fn update(&mut self, dt: f32);

    fn render(&self, area: Rect, buf: &mut Buffer);

    fn ambient_sound(&self) -> Option<&str> {
        None
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorldKind {
    Starfield,
    Rain,
}

impl WorldKind {
    pub fn next(self) -> Self {
        match self {
            Self::Starfield => Self::Rain,
            Self::Rain => Self::Starfield,
        }
    }

    pub fn create(self) -> Box<dyn World> {
        match self {
            Self::Starfield => Box::new(Starfield::new()),

            Self::Rain => Box::new(RainWorld::new()),
        }
    }
}
