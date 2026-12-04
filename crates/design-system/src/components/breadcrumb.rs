use rune::{El, row, text};

use super::{Avatar, MIN_TARGET};
use crate::{Theme, space};

/// Thread header: `[avatar] project / thread title` on the left, free `trailing` slot on the
/// right (run status, usage). The title is truncated; the project part is secondary text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breadcrumb {
    pub project: String,
    pub title: String,
    /// Optional dim note after the title ("Simulated data").
    pub note: Option<String>,
}

impl Breadcrumb {
    pub fn aria_label(&self) -> String {
        format!("{} / {}", self.project, self.title)
    }

    /// The crumb alone (`[avatar] project / title [note]`), keyed `thread-header` with role
    /// heading and the "project / title" name, sized to its content (shrinks and truncates).
    /// For headers that put other controls on the same row (T20 panel header: tabs, actions).
    pub fn crumb(&self, theme: &Theme) -> El {
        let f = theme.fonts();
        let mut left = row()
            .key("thread-header")
            .role("heading")
            .label(self.aria_label())
            .h(MIN_TARGET)
            .gap(space::SM)
            .items_center()
            .min_w(0.0)
            .shrink()
            .child(Avatar::new(self.project.clone()).view(theme))
            .child(
                text(self.project.clone())
                    .font(f.ui)
                    .color(theme.text_secondary)
                    .truncate(),
            )
            .child(text("/").font(f.ui).color(theme.text_secondary))
            .child(
                text(self.title.clone())
                    .font(f.ui_medium)
                    .color(theme.text)
                    .truncate()
                    .min_w(0.0),
            );
        if let Some(note) = &self.note {
            left = left.child(
                text(note.clone())
                    .font(f.caption)
                    .color(theme.text_secondary)
                    .truncate(),
            );
        }
        left
    }

    /// Full-width header bar: the crumb on the left, free `trailing` slot on the right.
    pub fn view(&self, theme: &Theme, trailing: Option<El>) -> El {
        let mut bar = row()
            .key("thread-header-bar")
            .w_full()
            .h(theme.metrics().header_height.max(MIN_TARGET))
            .px(theme.metrics().pad_x)
            .gap(space::MD)
            .items_center()
            .child(self.crumb(theme))
            .child(rune::spacer());
        if let Some(t) = trailing {
            bar = bar.child(t);
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_names_project_and_thread() {
        let b = Breadcrumb {
            project: "Project mẫu".into(),
            title: "Thiết kế shell".into(),
            note: None,
        };
        assert_eq!(b.aria_label(), "Project mẫu / Thiết kế shell");
    }
}
