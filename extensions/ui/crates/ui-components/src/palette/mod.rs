//! The command palette: a centred overlay on the overlay elevation over a
//! scrim,
//!
//! listing every intent the app offers under its group, ranked by subsequence
//! over the label and the group, drawn with virtual rows so a long list mounts
//! only what shows.
//!
//! The active row carries the accent, the characters the query matched are
//! emphasised, each binding shows as keycaps, an empty result says so, and a
//! footer names the keys. Choosing an entry hands its intent id to the caller.
//! Opening it on a key binding is the caller's: [`open`] does it from a
//! handler.

mod entry;
mod list;
mod rank;
mod strings;
mod view;

pub use entry::PaletteEntry;
pub use rank::{Hit, Line, lines, rank};
pub use strings::PaletteWords;
pub use view::{footer, keycaps};

use std::rc::Rc;

use crate::button::{self, ButtonKind};
use crate::locale::{Catalogue, Locale};
use crate::motion;
use crate::surface::{self, Elevation};
use crate::theme::Tokens;
use crate::theme::rune::{El, TextEdit, col, el};

// Why: the panel's width in body-text ems, about 640 points at the
// systemprompt brand's body size.
const MEASURE: f32 = 46.0;

/// Whether the palette is open, its query and its active row, owned by the
/// caller.
#[derive(Debug, Clone, Default)]
pub struct PaletteState {
    search: TextEdit,
    open: bool,
    active: usize,
}

impl PaletteState {
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub fn query(&self) -> &str {
        &self.search.text
    }

    // Why: the active row's position among the rows the query lists.
    #[must_use]
    pub const fn active(&self) -> usize {
        self.active
    }

    pub const fn close(&mut self) {
        self.open = false;
        self.search.focused = false;
    }
}

// Why: Opens the palette with an empty query and its search field focused.
pub fn open(state: &mut PaletteState) {
    if !state.open {
        state.search.clear();
        state.search.focused = true;
        state.open = true;
        state.active = 0;
    }
}

/// Receives the chosen entry's intent id.
pub type OnIntent<S> = Box<dyn Fn(&mut S, &str)>;

crate::opaque_debug!(PaletteEvents<S>; S);

/// What the palette calls:
///
/// `access` reaches its state in the caller's, `intent` receives the id of the
/// entry chosen, and `on_close` runs when the palette is dismissed without a
/// choice (Escape or the scrim), so the caller can put focus back where it
/// belongs.
pub struct PaletteEvents<S> {
    pub access: fn(&mut S) -> &mut PaletteState,
    pub intent: OnIntent<S>,
    pub on_close: fn(&mut S),
}

impl<S> PaletteEvents<S> {
    // Why: most callers have nothing to do on a dismissal beyond the close.
    pub fn new(access: fn(&mut S) -> &mut PaletteState, intent: OnIntent<S>) -> Self {
        Self {
            access,
            intent,
            on_close: |_| {},
        }
    }

    #[must_use]
    pub fn on_close(mut self, on_close: fn(&mut S)) -> Self {
        self.on_close = on_close;
        self
    }
}

/// The palette's trigger in place and its panel in the overlay layer.
#[derive(Debug)]
pub struct CommandPalette<'a> {
    key: String,
    label: String,
    trigger: String,
    placeholder: Option<String>,
    empty: Option<String>,
    locale: Locale,
    entries: &'a [PaletteEntry],
}

impl<'a> CommandPalette<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        entries: &'a [PaletteEntry],
    ) -> Self {
        let label = label.into();
        Self {
            key: key.into(),
            trigger: label.clone(),
            label,
            placeholder: None,
            empty: None,
            locale: Locale::default(),
            entries,
        }
    }

    // Why: the trigger reads as the command that opens the palette, with
    // its binding (`Commands  Ctrl+K`), so a pointer user learns the key.
    #[must_use]
    pub fn trigger_label(mut self, label: impl Into<String>) -> Self {
        self.trigger = label.into();
        self
    }

    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    #[must_use]
    pub fn empty_message(mut self, text: impl Into<String>) -> Self {
        self.empty = Some(text.into());
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    pub fn build<S: 'static>(
        self,
        t: &Tokens,
        state: &PaletteState,
        events: PaletteEvents<S>,
        layer: &mut Vec<El>,
    ) -> El {
        let PaletteEvents {
            access,
            intent,
            on_close,
        } = events;
        let trigger =
            button::kit_button(t, ButtonKind::Secondary, self.trigger.clone()).build(&t.kit);
        let trigger = button::skin(t, ButtonKind::Secondary, trigger)
            .key(format!("{}-trigger", self.key))
            .label(self.label.clone())
            .on_press(move |s: &mut S| open(access(s)));
        if state.open {
            let ctx = list::Ctx {
                t: Rc::new(t.clone()),
                key: self.key.clone(),
                label: self.label.clone(),
                access,
                intent: Rc::new(intent),
                on_close,
            };
            self.overlay(&ctx, state, layer);
        }
        motion::pressable(t, trigger)
    }

    fn overlay<S: 'static>(self, ctx: &list::Ctx<S>, state: &PaletteState, layer: &mut Vec<El>) {
        let t = &*ctx.t;
        let access = ctx.access;
        let on_close = ctx.on_close;
        let s = &t.layout.space;
        let width = t.kit.ty.ui.size * MEASURE;
        let lines = lines(self.entries, rank(self.entries, state.query()));
        let ids = row_ids(self.entries, &lines);
        let locale = self.locale;
        let placeholder = self
            .placeholder
            .as_deref()
            .unwrap_or_else(|| PaletteWords::Search.text(locale));
        let field = list::field(ctx, state, placeholder, Rc::clone(&ids));
        let results = if ids.is_empty() {
            let message = self
                .empty
                .as_deref()
                .unwrap_or_else(|| PaletteWords::NoMatch.text(locale));
            view::empty(t, message, state.query())
        } else {
            list::results(ctx, state, self.entries, lines)
        };
        let panel = col()
            .key(format!("{}-panel", self.key))
            .role("dialog")
            .label(self.label.clone())
            .w(width)
            .max_w(width)
            .shrink()
            .fill(surface::fill(t, Elevation::Overlay))
            .clip_rounded(t.kit.radius.md)
            .child(field)
            .child(
                el().w_full()
                    .h(crate::layout::hairline(t))
                    .fill(t.kit.c.border_base)
                    .a11y_hidden(),
            )
            .child(results)
            .child(footer(
                t,
                &[
                    ("Enter", PaletteWords::Run.text(locale)),
                    ("Up+Down", PaletteWords::Move.text(locale)),
                    ("Esc", PaletteWords::Close.text(locale)),
                ],
            ));
        // Why: the palette is a list of text, so it stays opaque over a live
        // material: the dialog shape's frosted skin gives way to the overlay
        // fill and nothing behind shows through the rows.
        let panel = crate::dialog::shape(t, panel)
            .fill(surface::fill(t, Elevation::Overlay))
            .modal(true, move |s: &mut S| {
                access(s).close();
                on_close(s);
            });
        let scrim = el()
            .key(format!("{}-scrim", self.key))
            .absolute(s.none, s.none)
            .w_full()
            .h_full()
            .fill(t.kit.c.scrim)
            .a11y_hidden();
        layer.push(motion::overlay(t, scrim));
        let centre = col()
            .key(format!("{}-layer", self.key))
            .absolute(s.none, s.none)
            .w_full()
            .h_full()
            .padding(s.md)
            .center()
            .child(motion::still(panel));
        layer.push(motion::flyout(t, centre));
    }
}

// Why: each listed row's intent id and whether it can run, in list order,
// which the field's key handling walks.
fn row_ids(entries: &[PaletteEntry], lines: &[Line]) -> Rc<Vec<(String, bool)>> {
    Rc::new(
        lines
            .iter()
            .filter_map(|l| match l {
                Line::Row(h) => {
                    let entry = &entries[h.index];
                    Some((entry.id.clone(), entry.unavailable.is_none()))
                },
                Line::Header(_) => None,
            })
            .collect(),
    )
}
