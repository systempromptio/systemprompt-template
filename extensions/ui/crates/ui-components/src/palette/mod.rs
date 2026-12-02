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

mod list;
mod rank;
mod view;

pub use rank::{Hit, Line, lines, rank};
pub use view::{footer, keycaps};

use std::rc::Rc;

use crate::button::{self, ButtonKind};
use crate::motion;
use crate::surface::{self, Elevation};
use crate::theme::Tokens;
use crate::theme::rune::{El, TextEdit, col, el};

// Why: the panel's width in body-text ems, about 640 points at the
// systemprompt brand's body size.
const MEASURE: f32 = 46.0;

/// One intent the palette lists.
///
/// `keybind` is the binding's display text (`Ctrl+K`) when it has one; `group`
/// heads the row's section and is searched too. `unavailable` is why the entry
/// cannot run here: the row is listed muted with that reason and takes no
/// choice (N11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteEntry {
    pub id: String,
    pub label: String,
    pub keybind: Option<String>,
    pub group: String,
    pub unavailable: Option<String>,
}

impl PaletteEntry {
    pub fn new(id: impl Into<String>, label: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            keybind: None,
            group: group.into(),
            unavailable: None,
        }
    }

    #[must_use]
    pub fn keybind(mut self, keybind: impl Into<String>) -> Self {
        self.keybind = Some(keybind.into());
        self
    }

    #[must_use]
    pub fn unavailable(mut self, reason: impl Into<String>) -> Self {
        self.unavailable = Some(reason.into());
        self
    }
}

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

/// What the palette calls:
///
/// `access` reaches its state in the caller's, `intent` receives the id of the
/// entry chosen, and `on_close` runs when the palette is dismissed without a
/// choice (Escape or the scrim), so the caller can put focus back where it
/// belongs.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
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
    placeholder: String,
    empty: String,
    hints: [(&'static str, &'static str); 3],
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
            placeholder: "Search commands".to_owned(),
            empty: "No command matches".to_owned(),
            hints: [
                ("Enter", "to run"),
                ("Up+Down", "to move"),
                ("Esc", "to close"),
            ],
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
        self.placeholder = text.into();
        self
    }

    #[must_use]
    pub fn empty_message(mut self, text: impl Into<String>) -> Self {
        self.empty = text.into();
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
        let ids: Rc<Vec<(String, bool)>> = Rc::new(
            lines
                .iter()
                .filter_map(|l| match l {
                    Line::Row(h) => {
                        let entry = &self.entries[h.index];
                        Some((entry.id.clone(), entry.unavailable.is_none()))
                    },
                    Line::Header(_) => None,
                })
                .collect(),
        );
        let field = list::field(ctx, state, &self.placeholder, Rc::clone(&ids));
        let results = if ids.is_empty() {
            view::empty(t, &self.empty, state.query())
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
            .child(footer(t, &self.hints));
        let panel = crate::dialog::shape(t, panel).modal(true, move |s: &mut S| {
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
