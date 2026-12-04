//! Appearance preferences besides the color scheme: contrast, density and reduced motion
//! (`workspace.md`: "density modes ... high contrast ... reduced motion").

use crate::{size, space};

/// Contrast preference. `High` swaps in the AAA palettes (`HC_DARK` / `HC_LIGHT`), 1 px strong
/// borders and a thicker focus ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Contrast {
    #[default]
    Standard,
    High,
}

/// Information density. `Comfortable` is the default; `Compact` tightens row heights, gaps and
/// padding. Icon buttons keep a 28 pt hit target in both (S4-7), so density never makes a
/// control smaller than the minimum touch/click target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

/// Spacing values that depend on [`Density`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Sidebar / thread row height.
    pub row_height: f32,
    /// Gap between adjacent items in a row or toolbar.
    pub gap: f32,
    /// Horizontal padding of panels and rows.
    pub pad_x: f32,
    /// Vertical gap between messages in the chat column.
    pub message_gap: f32,
    /// Header (titlebar / thread header) height.
    pub header_height: f32,
}

impl Density {
    pub fn metrics(self) -> Metrics {
        match self {
            Self::Comfortable => Metrics {
                row_height: 34.0,
                gap: space::SM,
                pad_x: space::LG,
                message_gap: space::LG,
                header_height: size::HEADER,
            },
            Self::Compact => Metrics {
                row_height: 28.0,
                gap: space::XS,
                pad_x: space::MD,
                message_gap: space::SM,
                header_height: 36.0,
            },
        }
    }
}

/// Everything that selects a [`crate::Theme`]. `Appearance::new(cx.system_dark())` plus the
/// user's saved preferences; `reduce_motion` should come from `cx.is_reduced_motion()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    pub dark: bool,
    pub contrast: Contrast,
    pub density: Density,
    pub reduce_motion: bool,
}

impl Appearance {
    pub fn new(dark: bool) -> Self {
        Self {
            dark,
            contrast: Contrast::Standard,
            density: Density::Comfortable,
            reduce_motion: false,
        }
    }
    pub fn contrast(mut self, c: Contrast) -> Self {
        self.contrast = c;
        self
    }
    pub fn density(mut self, d: Density) -> Self {
        self.density = d;
        self
    }
    pub fn reduce_motion(mut self, on: bool) -> Self {
        self.reduce_motion = on;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_is_tighter_than_comfortable_in_every_dimension() {
        let (c, k) = (Density::Comfortable.metrics(), Density::Compact.metrics());
        assert!(k.row_height < c.row_height);
        assert!(k.gap < c.gap);
        assert!(k.pad_x < c.pad_x);
        assert!(k.message_gap < c.message_gap);
        assert!(k.header_height < c.header_height);
    }

    #[test]
    fn compact_rows_still_fit_a_28pt_hit_target() {
        assert!(Density::Compact.metrics().row_height >= 28.0);
    }
}
