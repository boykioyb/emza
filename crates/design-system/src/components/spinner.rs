use rune::{Color, El};

use super::Icon;
use crate::{Theme, icons};

/// Busy indicator. Spins (rune-kit `Spinner`) unless the theme asks for reduced motion, in
/// which case it is a static Lucide `loader-circle` glyph: still readable as "working", no
/// looping animation (S1-6).
#[derive(Debug, Clone, Copy)]
pub struct Spinner {
    size: f32,
    color: Option<Color>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: 14.0,
            color: None,
        }
    }
    pub fn size(mut self, pts: f32) -> Self {
        self.size = pts;
        self
    }
    pub fn color(mut self, c: Color) -> Self {
        self.color = Some(c);
        self
    }
    pub fn view(&self, theme: &Theme) -> El {
        let color = self.color.unwrap_or(theme.info);
        if theme.animate() {
            rune_kit::Spinner::new()
                .size(self.size)
                .color(color)
                .build(&theme.kit())
        } else {
            Icon::new(&icons::LOADER_CIRCLE)
                .size(self.size)
                .color(color)
                .view(theme)
        }
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}
