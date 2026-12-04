//! Pure responsive layout for S1 (`slice-1-screens.md` §2). Breakpoints: below 1100 the
//! inspector floats over the main pane, below 800 the sidebar is a 48 px rail, below 560 the
//! sidebar is a drawer. No view code here so it is testable without a window.

pub const SIDEBAR_MIN: f32 = 200.0;
pub const SIDEBAR_MAX: f32 = 360.0;
/// The sidebar's default width: 256, so the panel starts where the owner-approved mockup's does (the
/// sidebar's 248 and the panel's 8 pt inset; Lô 21). It was 260.
pub const SIDEBAR_DEFAULT: f32 = 256.0;
pub const INSPECTOR_MIN: f32 = 320.0;
pub const INSPECTOR_MAX: f32 = 480.0;
pub const INSPECTOR_DEFAULT: f32 = 360.0;
pub const RAIL: f32 = 48.0;
pub const MAIN_MIN: f32 = 400.0;
pub const BP_INSPECTOR_DOCK: f32 = 1100.0;
pub const BP_RAIL: f32 = 800.0;
pub const BP_SINGLE: f32 = 560.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SidebarMode {
    Docked(f32),
    Rail,
    /// Single pane; the sidebar slides over the main pane when opened.
    Drawer,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InspectorMode {
    Hidden,
    Docked(f32),
    Overlay(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub sidebar: SidebarMode,
    pub inspector: InspectorMode,
}

/// Width the rail is drawn at (T20-fix). The rail is 48 pt (§2), but the window's own controls
/// sit over its top row: `leading` is `Cx::chrome_insets().leading`, where the macOS traffic
/// lights end (76 pt with Emza's titlebar, 0 in full screen and off macOS). A 48 pt rail put
/// the content panel's edge (rail + `PANEL_INSET` = 56) under the zoom button, so the rail
/// widens to `leading` and the panel starts `PANEL_INSET` past the lights. T20-FIX-F01: the inspector
/// rule in [`compute_with`] uses this same width (it kept the 48 pt figure, which gave the same
/// answer only because a rail meets a docked inspector on windows ≥ `BP_INSPECTOR_DOCK`; lowering that
/// breakpoint would have needed the real width).
pub fn rail_width(leading: f32) -> f32 {
    if leading.is_finite() {
        RAIL.max(leading)
    } else {
        RAIL
    }
}

pub fn clamp_sidebar(w: f32) -> f32 {
    w.clamp(SIDEBAR_MIN, SIDEBAR_MAX)
}

pub fn clamp_inspector(w: f32) -> f32 {
    w.clamp(INSPECTOR_MIN, INSPECTOR_MAX)
}

/// [`compute_with`] without the collapse button (the responsive rules alone).
#[cfg(test)]
pub fn compute(width: f32, sidebar_w: f32, inspector_open: bool, inspector_w: f32) -> Layout {
    compute_with(width, sidebar_w, false, 0.0, inspector_open, inspector_w)
}

/// [`compute`] plus the sidebar's collapse button (T20): `collapsed` folds a docked sidebar to
/// the rail; narrower windows already show the rail or the drawer, so it changes nothing there.
/// `leading` is `Cx::chrome_insets().leading` (see [`rail_width`]): the rail's real width counts
/// against the room the inspector may dock in.
pub fn compute_with(
    width: f32,
    sidebar_w: f32,
    collapsed: bool,
    leading: f32,
    inspector_open: bool,
    inspector_w: f32,
) -> Layout {
    let sidebar = if width < BP_SINGLE {
        SidebarMode::Drawer
    } else if width < BP_RAIL || collapsed {
        SidebarMode::Rail
    } else {
        SidebarMode::Docked(clamp_sidebar(sidebar_w))
    };
    let sidebar_used = match sidebar {
        SidebarMode::Docked(w) => w,
        SidebarMode::Rail => rail_width(leading),
        SidebarMode::Drawer => 0.0,
    };
    let iw = clamp_inspector(inspector_w);
    let inspector = if !inspector_open {
        InspectorMode::Hidden
    } else if width >= BP_INSPECTOR_DOCK && width - sidebar_used - iw >= MAIN_MIN {
        InspectorMode::Docked(iw)
    } else {
        InspectorMode::Overlay(iw.min(width))
    };
    Layout { sidebar, inspector }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsed_sidebar_folds_to_the_rail_only_when_docked() {
        let l = compute_with(1440.0, 260.0, true, 0.0, true, 360.0);
        assert_eq!(l.sidebar, SidebarMode::Rail);
        assert_eq!(l.inspector, InspectorMode::Docked(360.0));
        assert_eq!(
            compute_with(500.0, 260.0, true, 0.0, false, 360.0).sidebar,
            SidebarMode::Drawer
        );
        assert_eq!(
            compute_with(1440.0, 260.0, false, 0.0, false, 360.0),
            compute(1440.0, 260.0, false, 360.0)
        );
    }

    #[test]
    fn rail_widens_to_clear_the_window_controls() {
        assert_eq!(rail_width(0.0), RAIL, "full screen / no traffic lights");
        assert_eq!(rail_width(30.0), RAIL);
        assert_eq!(rail_width(76.0), 76.0, "macOS traffic lights end at 76");
        assert_eq!(rail_width(f32::NAN), RAIL);
        // The wider rail never flips the inspector rule computed with the 48 pt figure.
        for width in [1100.0f32, 1200.0, 1440.0] {
            assert!(width - rail_width(76.0) - INSPECTOR_MAX >= MAIN_MIN);
        }
    }

    #[test]
    fn wide_window_docks_both_panes() {
        let l = compute(1440.0, 260.0, true, 360.0);
        assert_eq!(l.sidebar, SidebarMode::Docked(260.0));
        assert_eq!(l.inspector, InspectorMode::Docked(360.0));
    }

    #[test]
    fn inspector_closed_by_default_layout() {
        assert_eq!(
            compute(1440.0, 260.0, false, 360.0).inspector,
            InspectorMode::Hidden
        );
    }

    #[test]
    fn breakpoints_collapse_sidebar_then_drawer() {
        assert_eq!(
            compute(799.0, 260.0, false, 360.0).sidebar,
            SidebarMode::Rail
        );
        assert_eq!(
            compute(559.0, 260.0, false, 360.0).sidebar,
            SidebarMode::Drawer
        );
    }

    #[test]
    fn inspector_overlays_below_1100() {
        assert_eq!(
            compute(1000.0, 260.0, true, 360.0).inspector,
            InspectorMode::Overlay(360.0)
        );
    }

    #[test]
    fn widths_are_clamped() {
        assert_eq!(clamp_sidebar(10.0), SIDEBAR_MIN);
        assert_eq!(clamp_sidebar(999.0), SIDEBAR_MAX);
        assert_eq!(clamp_inspector(10.0), INSPECTOR_MIN);
        assert_eq!(clamp_inspector(999.0), INSPECTOR_MAX);
    }

    #[test]
    fn overlay_never_wider_than_window() {
        if let InspectorMode::Overlay(w) = compute(400.0, 260.0, true, 480.0).inspector {
            assert!(w <= 400.0);
        } else {
            panic!("expected overlay");
        }
    }

    /// T20-FIX-F01: the inspector's dock rule counts the rail's real width. With the macOS lights'
    /// 76 pt nothing changes at the breakpoint (the extra 28 pt never decides), but a leading inset
    /// wide enough to matter does: the same window docks the inspector with none and overlays it with
    /// that much, so the rule really reads `leading`.
    #[test]
    fn t20_fix_f01_the_dock_rule_uses_the_real_rail_width() {
        let docked = |leading: f32| {
            compute_with(BP_INSPECTOR_DOCK, 260.0, true, leading, true, 360.0).inspector
        };
        assert!(matches!(docked(0.0), InspectorMode::Docked(_)));
        assert!(
            matches!(docked(76.0), InspectorMode::Docked(_)),
            "the real lights"
        );
        assert!(
            matches!(docked(700.0), InspectorMode::Overlay(_)),
            "a rail this wide leaves no room to dock"
        );
    }
}
