pub mod empty;
pub mod starfield;

use self::{empty::EmptyWorld, starfield::Starfield};
use ratatui::{buffer::Buffer, layout::Rect};

pub trait World {
    fn name(&self) -> &str;

    fn resize(&mut self, width: u16, height: u16);

    fn update(&mut self, dt: f32);

    fn render(&self, area: Rect, buf: &mut Buffer);
}

#[derive(Clone, Copy)]
pub enum WorldKind {
    Starfield,
    Empty,
}

impl WorldKind {
    pub fn next(self) -> Self {
        match self {
            Self::Starfield => Self::Empty,
            Self::Empty => Self::Starfield,
        }
    }

    pub fn create(self) -> Box<dyn World> {
        match self {
            Self::Starfield => Box::new(Starfield::new()),
            Self::Empty => Box::new(EmptyWorld::new()),
        }
    }
}
