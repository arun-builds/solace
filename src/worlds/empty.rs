use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Paragraph, Widget},
};

use super::World;

pub struct EmptyWorld;

impl EmptyWorld {
    pub fn new() -> Self {
        Self
    }
}

impl World for EmptyWorld {
    fn name(&self) -> &str {
        "Empty"
    }

    fn resize(&mut self, _width: u16, _height: u16) {
        // No simulation state to resize.
    }

    fn update(&mut self, _dt: f32) {
        // Nothing to simulate.
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        Paragraph::new("Empty world")
            .style(Style::default())
            .centered()
            .render(area, buf);
    }
}
