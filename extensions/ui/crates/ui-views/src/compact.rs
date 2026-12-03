//! What the grouped Compact pages share: the placeholder card a list shows
//! while it loads, the headed block of an empty list and a control held to
//! the touch target, for a host whose chrome owns the title and the scroll.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::grouped::{self, GroupedCard};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, TextStyle, col, el, row, text};
use systemprompt_ui_components::typography::TextRole;

// Why: enough placeholder rows to fill a phone's first screen.
const SKELETON_ROWS: usize = 6;
const TITLE_SHARE: f32 = 2.0;
const SUBTITLE_SHARE: f32 = 0.5;

fn bar(t: &Tokens, key: &str, font: TextStyle, share: f32) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .h(font.line_height)
        .center_y()
        .child(
            el().h(font.size)
                .radius(t.kit.radius.xs)
                .fill(t.phone.pressed)
                .grow(share),
        )
        .child(el().grow(1.0))
}

fn skeleton_row(t: &Tokens, key: String, leading: Option<f32>) -> El {
    let mut root = grouped::frame(t, key).a11y_hidden();
    if let Some(side) = leading {
        root = root.child(
            el().size(side, side)
                .radius(t.layout.control_radius)
                .fill(t.phone.pressed),
        );
    }
    root.child(
        col()
            .key("copy")
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
            .child(bar(t, "title", t.kit.ty.body, TITLE_SHARE))
            .child(bar(t, "subtitle", t.kit.ty.text_small, SUBTITLE_SHARE)),
    )
}

// Why: a list still loading keeps the geometry of its rows; `leading` is
// the side of the rows' leading slot.
pub(crate) fn skeleton_card(t: &Tokens, key: &str, label: &str, leading: Option<f32>) -> El {
    col()
        .key(key.to_owned())
        .label(label.to_owned())
        .busy(true)
        .w_full()
        .child(
            GroupedCard::new(format!("{key}-card"), grouped::inset(t, leading))
                .rows((0..SKELETON_ROWS).map(|i| skeleton_row(t, format!("row-{i}"), leading)))
                .build(t),
        )
}

/// An empty list of a Compact page: its glyph over what it is and what
/// fills it.
pub(crate) struct Nothing<'a> {
    pub key: &'a str,
    pub glyph: &'static Icon,
    pub title: &'a str,
    pub next: &'a str,
}

impl Nothing<'_> {
    pub(crate) fn build(&self, t: &Tokens) -> El {
        EmptyState::new(self.key.to_owned(), self.next.to_owned())
            .headed(self.glyph, self.title.to_owned())
            .build(t)
    }
}

// Why: a line inside a card that has nothing under one of its headings,
// where a headed block would outweigh the card.
pub(crate) fn empty_line(t: &Tokens, key: &str, words: String) -> El {
    text(words.clone())
        .key(key.to_owned())
        .role("status")
        .label(words)
        .font(TextRole::Body.style(t, SizeClass::Compact))
        .color(t.phone.text_tertiary)
        .wrap()
        .w_full()
        .px(t.layout.space.md)
}

// Why: the kit sizes a button for the desktop's dense rows; a Compact page
// holds everything pressable to the touch minimum.
pub(crate) fn touch(t: &Tokens, size: SizeClass, el: El) -> El {
    let hit = size.hit_target(t);
    el.min_h(hit).min_w(hit)
}

pub(crate) const fn control(size: SizeClass) -> ButtonSize {
    if size.is_compact() {
        ButtonSize::Large
    } else {
        ButtonSize::Medium
    }
}

/// One full-width action of a Compact page.
pub(crate) struct Action<'a> {
    pub key: &'a str,
    pub words: &'a str,
    pub kind: ButtonKind,
    pub busy: bool,
    pub disabled: bool,
}

impl Action<'_> {
    pub(crate) fn build<S: 'static>(
        &self,
        t: &Tokens,
        size: SizeClass,
        on_press: impl Fn(&mut S) + 'static,
    ) -> El {
        let button = ButtonProps::new(self.key.to_owned(), self.words.to_owned())
            .kind(self.kind)
            .size(control(size))
            .busy(self.busy)
            .disabled(self.disabled || self.busy)
            .view(t, on_press);
        touch(t, size, button).w_full()
    }
}
