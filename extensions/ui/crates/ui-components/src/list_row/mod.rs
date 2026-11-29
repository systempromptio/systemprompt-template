//! A dense, focusable row for a sidebar, picker or settings list: leading
//! element, title and subtitle, trailing element; selected and disabled
//! states. Composed from Rune primitives: rune-kit's list items live only
//! inside its own list.

use crate::theme::Tokens;
use crate::theme::rune::{El, col, row, text};

type Attach<T> = Box<dyn FnOnce(T) -> T>;

/// A list row. With a press handler and not disabled it is a tab stop that
/// Enter and Space activate.
pub struct ListRow {
    key: String,
    title: String,
    subtitle: Option<String>,
    leading: Option<El>,
    trailing: Option<El>,
    selected: bool,
    disabled: bool,
    tall: bool,
    press: Option<Attach<El>>,
}

impl ListRow {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: None,
            selected: false,
            disabled: false,
            tall: false,
            press: None,
        }
    }

    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    #[must_use]
    pub fn leading(mut self, element: El) -> Self {
        self.leading = Some(element);
        self
    }

    #[must_use]
    pub fn trailing(mut self, element: El) -> Self {
        self.trailing = Some(element);
        self
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn tall(mut self) -> Self {
        self.tall = true;
        self
    }

    #[must_use]
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |e: El| e.on_press(f)));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let (title_ink, detail_ink) = if self.disabled {
            (t.colors.text_disabled, t.colors.text_disabled)
        } else {
            (k.c.text_base, k.c.text_muted)
        };
        let mut copy = copy_column(t).a11y_hidden().child(
            text(self.title.clone())
                .key("title")
                .font(k.ty.ui)
                .color(title_ink)
                .truncate(),
        );
        let mut description = String::new();
        if let Some(subtitle) = self.subtitle {
            description.clone_from(&subtitle);
            copy = copy.child(
                text(subtitle)
                    .key("subtitle")
                    .font(k.ty.small)
                    .color(detail_ink)
                    .truncate(),
            );
        }
        let mut root = frame(t, self.key, self.tall)
            .role("option")
            .label(self.title)
            .description(description)
            .focus_selected(self.selected)
            .disabled(self.disabled);
        if self.selected {
            root = root.fill(t.colors.interaction_selected);
        }
        if let Some(leading) = self.leading {
            root = root.child(leading.a11y_hidden());
        }
        root = root.child(copy);
        if let Some(trailing) = self.trailing {
            root = root.child(trailing);
        }
        if self.disabled {
            return crate::motion::reflow(t, root);
        }
        // Why: the ring is drawn at the space scale's smallest step, flush
        // with the row's edge, so it never overlaps a neighbouring row.
        let root = k
            .interactive(root.focusable(true))
            .focus_ring(s.xxs, s.none, k.c.border_focus);
        let root = match self.press {
            Some(press) => crate::motion::pressable(t, press(root)),
            None => root,
        };
        crate::motion::reflow(t, root)
    }
}

// Why: The box every list row and its skeleton share: the same height, insets,
// gap and corner, so a skeleton swapped for the real row moves nothing.
pub(crate) fn frame(t: &Tokens, key: String, tall: bool) -> El {
    let s = &t.layout.space;
    let height = if tall {
        t.layout.row_tall
    } else {
        t.layout.min_hit_target
    };
    row()
        .key(key)
        .w_full()
        .min_h(height)
        .px(s.md)
        .py(s.xxs)
        .gap(s.md)
        .center_y()
        .radius(t.kit.radius.md)
}

// Why: The column a row's title and subtitle sit in, shared with the skeleton
// for the same reason as [`frame`].
pub(crate) fn copy_column(t: &Tokens) -> El {
    col()
        .key("copy")
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
}
