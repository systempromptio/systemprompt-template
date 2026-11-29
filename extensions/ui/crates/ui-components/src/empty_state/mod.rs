//! A centred placeholder for an empty list or view: icon, title, description
//! and actions.

use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, col, icon, row, text};

/// An empty list or view, named by its title.
pub struct EmptyState {
    key: String,
    title: String,
    icon: Option<&'static Icon>,
    description: Option<String>,
    actions: Vec<El>,
}

impl EmptyState {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            description: None,
            actions: Vec::new(),
        }
    }

    #[must_use]
    pub const fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let mut root = col()
            .key(self.key)
            .role("group")
            .label(self.title.clone())
            .description(self.description.clone().unwrap_or_default())
            .w_full()
            .padding(s.xl)
            .gap(s.sm)
            .center();
        if let Some(glyph) = self.icon {
            root = root.child(icon(glyph, t.icons.lg).color(k.c.icon_faint).a11y_hidden());
        }
        root = root.child(
            text(self.title)
                .key("title")
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .a11y_hidden(),
        );
        if let Some(description) = self.description {
            root = root.child(
                text(description)
                    .key("description")
                    .font(k.ty.ui)
                    .color(k.c.text_muted)
                    .wrap()
                    .a11y_hidden(),
            );
        }
        if !self.actions.is_empty() {
            root = root.child(
                row()
                    .key("actions")
                    .gap(s.sm)
                    .pt(s.sm)
                    .children(self.actions),
            );
        }
        root
    }
}
