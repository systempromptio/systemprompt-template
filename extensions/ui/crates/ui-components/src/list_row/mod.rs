//! The one list row anatomy, for the sidebar, pickers, the inbox, Drive, Brain
//! and settings: a leading glyph slot, a title, an optional subtitle, then a
//! trailing meta line and a trailing action slot.
//!
//! One line high, or two with a subtitle (`tall`): a desktop row is the theme's
//! compact row height, a phone row grows to the touch target. Selected, the row
//! fills with the selection colour and nothing else; hover is a colour change
//! and nothing moves. Composed from Rune primitives: rune-kit's list items live
//! only inside its own list.

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, MotionIntent, Transition, Tx, col, row, text};
use crate::typography::TextRole;

type Attach = Box<dyn FnOnce(El, String) -> El>;

crate::opaque_debug!(ListRow);

/// A list row.
///
/// With a press handler and not disabled it is a tab stop that Enter and
/// Space activate. A long title truncates inside its column, so
/// the meta and trailing parts keep their place at any width.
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
    flush: bool,
    middle: bool,
    lines: usize,
    class: SizeClass,
    press: Option<Attach>,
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
            flush: false,
            middle: false,
            lines: 1,
            class: SizeClass::Regular,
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
    pub const fn title_lines(mut self, lines: usize) -> Self {
        self.lines = lines;
        self
    }

    #[must_use]
    pub const fn tall(mut self) -> Self {
        self.tall = true;
        self
    }

    // Why: a list under a field or a heading starts its rows at that edge:
    // the row keeps its height and gap and drops its side insets.
    #[must_use]
    pub const fn flush(mut self) -> Self {
        self.flush = true;
        self
    }

    // Why: a subtitle that is an address or a path keeps its start and its
    // end and loses its middle when it does not fit.
    #[must_use]
    pub const fn subtitle_middle(mut self) -> Self {
        self.middle = true;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |e: El, _| e.on_press(f)));
        self
    }

    // Why: a press that also hands keyboard focus to the row, so the next
    // arrow or Tab starts from the row the pointer chose.
    #[must_use]
    pub fn on_press_focus<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |e: El, key: String| {
            e.on_press_tx(move |s: &mut S, tx: &mut Tx| {
                f(s);
                tx.focus(key.clone(), false);
            })
        }));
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
        let title = clamped(
            text(self.title.clone())
                .key("title")
                .font(title_role.style(t, SizeClass::Regular))
                .color(title_ink)
                .w_full(),
            self.lines,
        );
        let mut copy = copy_column(t).a11y_hidden().child(title);
        let mut description = String::new();
        if let Some(subtitle) = self.subtitle {
            description.clone_from(&subtitle);
            copy = copy.child(subtitle_line(
                t,
                subtitle,
                (self.middle, self.class),
                detail_ink,
            ));
        }
        let key = self.key.clone();
        let mut root = frame(t, self.key, self.tall)
            .role("option")
            .label(self.title)
            .description(description)
            .focus_selected(self.selected)
            .disabled(self.disabled);
        if self.class.is_compact() {
            root = root.min_h(self.class.hit_target(t));
        }
        if self.flush {
            root = root.px(s.none);
        }
        if self.selected {
            root = root.fill(t.colors.interaction_selected);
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
            return root;
        }
        // Why: a row's ring sits on its edge rather than off it, so it never
        // overlaps a neighbouring row; width and colour are the kit's one ring.
        let root = k.interactive(root.focusable(true)).focus_ring(
            crate::focus::width(t),
            s.none,
            crate::focus::color(t),
        );
        match self.press {
            Some(press) => press(root.press_on_return(), key),
            None => root,
        }
    }
}

fn clamped(title: El, lines: usize) -> El {
    if lines > 1 {
        title.max_lines(lines)
    } else {
        title.truncate()
    }
}

fn subtitle_line(
    t: &Tokens,
    subtitle: String,
    (middle, class): (bool, SizeClass),
    ink: Color,
) -> El {
    let line = text(subtitle).key("subtitle").w_full();
    let line = if middle {
        line.max_lines(1).elide_middle()
    } else {
        line.truncate()
    };
    // Why: the skeleton row's subtitle bar is sized from the kit's small
    // style (skeleton/rows.rs); both move to the meta role together.
    // Why: a phone row sets its subtitle in the compact meta step, raised to
    // the phone's floor, so it reads at arm's length under the title.
    let font = if class.is_compact() {
        TextRole::Meta.style(t, SizeClass::Compact)
    } else {
        t.kit.ty.small
    };
    line.font(font).color(ink)
}

// Why: The box every list row and its skeleton share: the same height, insets,
// gap and corner, so a skeleton swapped for the real row moves nothing.
pub(crate) fn frame(t: &Tokens, key: String, tall: bool) -> El {
    let s = &t.layout.space;
    let rows = &t.density.desktop;
    let height = if tall { rows.row_two_line } else { rows.row };
    // Why: a list's rows are not in the native bar's motion table (N1): an
    // inserted or removed row and the rows it moves land in one frame,
    // whatever the window around them animates, and the cut and the step
    // are marked as the design for the motion gate.
    row()
        .key(key)
        .transition(Transition::none())
        .instant_changes()
        .motion_intent(MotionIntent::CUT | MotionIntent::STEP)
        .w_full()
        .min_h(height)
        .px(s.md)
        .py(s.xxs)
        .gap(s.md)
        .center_y()
        .radius(t.layout.control_radius)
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
