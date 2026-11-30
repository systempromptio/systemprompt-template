//! The one list row anatomy, for the sidebar, pickers, the inbox, Drive,
//! Brain and settings: a leading glyph slot, a title, an optional subtitle,
//! then a trailing meta line and a trailing action slot. One line high, or
//! two with a subtitle (`tall`), both from the theme's row tokens. Selected,
//! the row fills with the selection colour and carries an accent rule on its
//! leading edge, set apart from the text by the row's own inset. Composed
//! from Rune primitives: rune-kit's list items live only inside its own list.

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, row, text};
use crate::typography::TextRole;

type Attach<T> = Box<dyn FnOnce(T) -> T>;

/// A list row. With a press handler and not disabled it is a tab stop that
/// Enter and Space activate.
pub struct ListRow {
    key: String,
    title: String,
    subtitle: Option<String>,
    leading: Option<El>,
    meta: Option<String>,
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
            meta: None,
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

    // Why: a short trailing fact (a time, a size, a count) in the meta role.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    // Why: the trailing action slot: a button, a chip, a switch.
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
        let title_role = if self.selected {
            TextRole::BodyStrong
        } else {
            TextRole::Body
        };
        let mut copy = copy_column(t).a11y_hidden().child(
            text(self.title.clone())
                .key("title")
                .font(title_role.style(t, SizeClass::Regular))
                .color(title_ink)
                .truncate(),
        );
        let mut description = String::new();
        if let Some(subtitle) = self.subtitle {
            description.clone_from(&subtitle);
            copy = copy.child(
                text(subtitle)
                    .key("subtitle")
                    // Why: the skeleton row's subtitle bar is sized from the
                    // kit's small style (skeleton/rows.rs, held by another
                    // lane); both move to the meta role together.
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
            root = root
                .fill(t.colors.interaction_selected)
                .child(selection_rule(t));
        }
        if let Some(leading) = self.leading {
            root = root.child(leading.a11y_hidden());
        }
        root = root.child(copy);
        if let Some(meta) = self.meta {
            root = root.child(
                text(meta)
                    .key("meta")
                    .font(TextRole::Meta.style(t, SizeClass::Regular))
                    .color(detail_ink)
                    .a11y_hidden(),
            );
        }
        if let Some(trailing) = self.trailing {
            root = root.child(trailing);
        }
        if self.disabled {
            return crate::motion::reflow(t, root);
        }
        // Why: a row's ring sits on its edge rather than off it, so it never
        // overlaps a neighbouring row; width and colour are the kit's one ring.
        let root = k.interactive(root.focusable(true)).focus_ring(
            crate::focus::width(t),
            s.none,
            crate::focus::color(t),
        );
        let root = match self.press {
            Some(press) => crate::motion::pressable(t, press(root)),
            None => root,
        };
        crate::motion::reflow(t, root)
    }
}

// Why: The selected row's accent rule on its leading edge, inset from the
// top and bottom; the row's own horizontal inset keeps it off the text.
fn selection_rule(t: &Tokens) -> El {
    let s = &t.layout.space;
    el().key("selection-rule")
        .pin(Some(s.none), Some(s.xs), None, Some(s.xs))
        .w(crate::focus::width(t))
        .radius(t.layout.radius_full)
        .fill(t.kit.c.bg_accent)
        .a11y_hidden()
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
