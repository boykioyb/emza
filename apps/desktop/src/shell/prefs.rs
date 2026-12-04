//! Device-local preferences (S1-3): sidebar width, inspector open and width, and the appearance
//! choices of Settings (theme, high contrast, compact density; `workspace.md` "Accessibility").
//! T22: the theme (Tự động / Sáng / Tối) is saved here too, so it survives a restart.
//! Plain `key=value` lines; loaded once before the first frame, written off the UI thread.

use std::path::{Path, PathBuf};

use super::layout::{INSPECTOR_DEFAULT, SIDEBAR_DEFAULT, clamp_inspector, clamp_sidebar};
use crate::i18n::LocalePref;

/// Colour scheme picked in Settings (T22: persisted as `theme=system|light|dark`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    System,
    Dark,
    Light,
}

impl Appearance {
    fn encode(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    fn decode(v: &str) -> Option<Self> {
        match v {
            "system" => Some(Self::System),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prefs {
    /// Theme from Settings; `System` follows the OS (T22).
    pub appearance: Appearance,
    pub sidebar_w: f32,
    pub inspector_open: bool,
    pub inspector_w: f32,
    /// AAA palettes, thicker focus ring and borders.
    pub high_contrast: bool,
    /// Compact density (tighter rows and gaps; hit targets stay 28 pt).
    pub compact: bool,
    /// Sidebar folded to the rail by its collapse button (T20); wide windows only.
    pub sidebar_collapsed: bool,
    /// The id of the project on screen when the app last ran (Lô 14.2): chosen again at the next
    /// start while the daemon still lists it. Device-local, like the rest.
    pub last_project: Option<String>,
    /// The interface language from Settings (M3-T21: `locale=system|vi|ja|en`). Temporary home: the
    /// settings wire of R2-22 does not exist yet; it moves there when it does.
    pub locale: LocalePref,
}

/// Longest project id kept in the prefs file (the daemon's are `p-` and 32 hex digits).
const MAX_PROJECT_ID: usize = 128;

/// A project id that is safe to keep as one `key=value` line: printable ASCII with no spaces.
fn project_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_PROJECT_ID && id.bytes().all(|b| b.is_ascii_graphic())
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            appearance: Appearance::System,
            sidebar_w: SIDEBAR_DEFAULT,
            inspector_open: false,
            inspector_w: INSPECTOR_DEFAULT,
            high_contrast: false,
            compact: false,
            sidebar_collapsed: false,
            last_project: None,
            locale: LocalePref::System,
        }
    }
}

impl Prefs {
    pub fn encode(&self) -> String {
        let mut out = format!(
            "theme={}\nsidebar_w={}\ninspector_open={}\ninspector_w={}\nhigh_contrast={}\ncompact={}\nsidebar_collapsed={}\nlocale={}\n",
            self.appearance.encode(),
            self.sidebar_w,
            self.inspector_open,
            self.inspector_w,
            self.high_contrast,
            self.compact,
            self.sidebar_collapsed,
            self.locale.encode()
        );
        if let Some(id) = self.last_project.as_deref().filter(|id| project_id_ok(id)) {
            out.push_str(&format!("last_project={id}\n"));
        }
        out
    }

    /// Unknown keys and bad values fall back to defaults; widths are clamped.
    pub fn decode(s: &str) -> Self {
        let mut p = Self::default();
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim() {
                "theme" => {
                    if let Some(v) = Appearance::decode(v.trim()) {
                        p.appearance = v;
                    }
                }
                "sidebar_w" => {
                    if let Ok(v) = v.trim().parse::<f32>() {
                        p.sidebar_w = clamp_sidebar(v);
                    }
                }
                "inspector_open" => {
                    if let Ok(v) = v.trim().parse::<bool>() {
                        p.inspector_open = v;
                    }
                }
                "inspector_w" => {
                    if let Ok(v) = v.trim().parse::<f32>() {
                        p.inspector_w = clamp_inspector(v);
                    }
                }
                "high_contrast" => {
                    if let Ok(v) = v.trim().parse::<bool>() {
                        p.high_contrast = v;
                    }
                }
                "compact" => {
                    if let Ok(v) = v.trim().parse::<bool>() {
                        p.compact = v;
                    }
                }
                "sidebar_collapsed" => {
                    if let Ok(v) = v.trim().parse::<bool>() {
                        p.sidebar_collapsed = v;
                    }
                }
                "locale" => {
                    if let Some(v) = LocalePref::decode(v.trim()) {
                        p.locale = v;
                    }
                }
                "last_project" => {
                    let id = v.trim();
                    if project_id_ok(id) {
                        p.last_project = Some(id.to_owned());
                    }
                }
                _ => {}
            }
        }
        p
    }

    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).map_or_else(|_| Self::default(), |s| Self::decode(&s))
    }

    /// Fire-and-forget write on a worker thread; a failed write only loses the preference.
    pub fn save_async(&self, path: PathBuf) {
        let data = self.encode();
        std::thread::spawn(move || {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(path, data);
        });
    }
}

/// `$EMZA_PREFS_DIR` or `~/Library/Application Support/Emza` (macOS) / `~/.config/emza`.
pub fn default_path() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("EMZA_PREFS_DIR") {
        return Some(PathBuf::from(d).join("shell-prefs.txt"));
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let dir = if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Emza")
    } else {
        home.join(".config/emza")
    };
    Some(dir.join("shell-prefs.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let p = Prefs {
            appearance: Appearance::Light,
            sidebar_w: 300.0,
            inspector_open: true,
            inspector_w: 400.0,
            high_contrast: true,
            compact: true,
            sidebar_collapsed: true,
            last_project: Some("p-0123abcd".into()),
            locale: LocalePref::Ja,
        };
        assert_eq!(Prefs::decode(&p.encode()), p);
    }

    /// The project the user had is kept as one safe line: an id that could break the file (a
    /// newline, a space, a control character, an absurd length) is not written and not read.
    #[test]
    fn the_last_project_is_kept_only_when_it_is_a_safe_id() {
        for bad in ["", "p x", "p\ny=1", "p\t1", "é", &"p".repeat(200)] {
            let p = Prefs {
                last_project: Some(bad.to_owned()),
                ..Prefs::default()
            };
            assert!(
                !p.encode().contains("last_project"),
                "{bad:?} is not written"
            );
            // (A newline ends the line: what follows it is another key, as in any prefs file.)
            if !bad.contains('\n') {
                assert_eq!(
                    Prefs::decode(&format!("last_project={bad}\n")).last_project,
                    None,
                    "{bad:?}"
                );
            }
        }
        assert_eq!(
            Prefs::decode("last_project=p-1234\nsidebar_w=300\n")
                .last_project
                .as_deref(),
            Some("p-1234")
        );
        assert_eq!(Prefs::decode("").last_project, None);
    }

    #[test]
    fn appearance_defaults_to_standard_and_bad_values_fall_back() {
        let p = Prefs::decode("high_contrast=yes\ncompact=1");
        assert!(!p.high_contrast && !p.compact);
        let p = Prefs::decode("high_contrast=true\ncompact=true");
        assert!(p.high_contrast && p.compact);
    }

    /// T22 item 3: every theme survives encode → decode, and so a restart (`load` reads the
    /// same text `save_async` writes). Older files without the key, and bad values, follow the
    /// system.
    #[test]
    fn theme_round_trips_and_falls_back_to_system() {
        for a in [Appearance::System, Appearance::Dark, Appearance::Light] {
            let p = Prefs {
                appearance: a,
                ..Prefs::default()
            };
            assert_eq!(Prefs::decode(&p.encode()).appearance, a, "{a:?}");
        }
        assert_eq!(Prefs::default().appearance, Appearance::System);
        assert_eq!(
            Prefs::decode("sidebar_w=300").appearance,
            Appearance::System
        );
        assert_eq!(Prefs::decode("theme=sepia").appearance, Appearance::System);
        assert_eq!(Prefs::decode(" theme = dark ").appearance, Appearance::Dark);
    }

    /// T22 item 3: the file written off the UI thread is read back the same on the next start.
    #[test]
    fn theme_survives_a_save_and_load_through_the_file() {
        let dir = std::env::temp_dir().join(format!("emza-t22-prefs-{}", std::process::id()));
        let path = dir.join("shell-prefs.txt");
        let p = Prefs {
            appearance: Appearance::Dark,
            high_contrast: true,
            ..Prefs::default()
        };
        p.save_async(path.clone());
        let mut loaded = Prefs::default();
        for _ in 0..200 {
            loaded = Prefs::load(&path);
            if loaded == p {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(loaded, p);
    }

    #[test]
    fn default_has_inspector_closed() {
        assert!(!Prefs::default().inspector_open);
        assert!(!Prefs::decode("").inspector_open);
    }

    #[test]
    fn garbage_falls_back_and_clamps() {
        let p = Prefs::decode("sidebar_w=abc\ninspector_w=9999\nx\ninspector_open=maybe");
        assert_eq!(p.sidebar_w, SIDEBAR_DEFAULT);
        assert_eq!(p.inspector_w, 480.0);
        assert!(!p.inspector_open);
    }

    #[test]
    fn missing_file_gives_defaults() {
        assert_eq!(
            Prefs::load(Path::new("/nonexistent/emza/prefs")),
            Prefs::default()
        );
    }
}
