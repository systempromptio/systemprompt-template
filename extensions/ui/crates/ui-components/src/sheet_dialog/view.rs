//! The sheet dialog drawn: a centred card up to its widest measure at
//! Regular and Wide, a full sheet with its buttons pinned to the foot at
//! Compact. Escape, a press on the backdrop and the close button each ask the
//! guard and hand its outcome to the caller; while the guard asks, the foot
//! holds the question and its two answers, and Escape keeps editing.

use std::rc::Rc;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, Key, KeyEvent, ScrollSpec, Tx, col, el, row, text};
use systemprompt_ui_theme::rune_kit::{ControlSize, IconButton, IconButtonVariant};

use super::action::{Handler, SheetAction, line, question};
use super::strings::SheetWords;
use super::{Guard, Leave, Outcome, Presentation, presentation};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::typography::TextRole;

// Why: the card's widest measure in body-text ems, a form's two columns.
const MEASURE: f32 = 40.0;

type LeaveHandler<S> = Rc<dyn Fn(&mut S, Outcome)>;


/// A dialog that is a card or a sheet by size class, behind a dirty guard.
pub struct SheetDialog<S> {
    key: String,
    title: String,
    description: Option<String>,
    locale: Locale,
    class: SizeClass,
    open: bool,
    guard: Guard,
    asking: bool,
    measure: f32,
    body: Vec<El>,
    actions: Vec<SheetAction<S>>,
    leave: Option<LeaveHandler<S>>,
    discard: Option<Handler<S>>,
    keep: Option<Handler<S>>,
}

impl<S: 'static> SheetDialog<S> {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            locale: Locale::En,
            class: SizeClass::Regular,
            open: false,
            guard: Guard::default(),
            asking: false,
            measure: MEASURE,
            body: Vec::new(),
            actions: Vec::new(),
            leave: None,
            discard: None,
            keep: None,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn guard(mut self, guard: Guard) -> Self {
        self.guard = guard;
        self
    }

    // Why: the guard said Confirm and the caller is asking: the foot holds
    // the question until it is answered.
    #[must_use]
    pub const fn asking(mut self, asking: bool) -> Self {
        self.asking = asking;
        self
    }

    // Why: the card's widest measure in body-text ems.
    #[must_use]
    pub const fn measure(mut self, ems: f32) -> Self {
        self.measure = ems;
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    #[must_use]
    pub fn action(mut self, action: SheetAction<S>) -> Self {
        self.actions.push(action);
        self
    }

    #[must_use]
    pub fn on_leave(mut self, f: impl Fn(&mut S, Outcome) + 'static) -> Self {
        self.leave = Some(Rc::new(f));
        self
    }

    #[must_use]
    pub fn on_discard(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.discard = Some(Rc::new(f));
        self
    }

    #[must_use]
    pub fn on_keep(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.keep = Some(Rc::new(f));
        self
    }

    // Why: a way of leaving while the question shows keeps editing; else
    // the guard answers, and a question it raises takes focus on Keep.
    fn ask(&self, via: Leave) -> impl Fn(&mut S, &mut Tx) + 'static {
        let (leave, keep, guard, asking) = (
            self.leave.clone(),
            self.keep.clone(),
            self.guard,
            self.asking,
        );
        move |s: &mut S, tx: &mut Tx| match (&keep, &leave) {
            (Some(keep), _) if asking => keep(s),
            (_, Some(leave)) if !asking => {
                let outcome = guard.leave(via);
                leave(s, outcome);
                if outcome == Outcome::Confirm {
                    tx.focus("keep", true);
                }
            },
            _ => {},
        }
    }

    pub fn build(mut self, t: &Tokens, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        let s = &t.layout.space;
        let sheet = presentation(self.class) == Presentation::Sheet;
        let escape = self.ask(Leave::Escape);
        let backdrop = self.ask(Leave::Backdrop);
        let body = col()
            .key("body")
            .w_full()
            .gap(s.sm)
            .children(std::mem::take(&mut self.body));
        let body = if sheet {
            col()
                .key("scroll")
                .w_full()
                .grow(1.0)
                .min_h(s.none)
                .scroll(ScrollSpec::default())
                .child(body)
        } else {
            body
        };
        let mut panel = col()
            .key(format!("{}-dialog", self.key))
            .role("dialog")
            .label(self.title.clone())
            .description(self.description.clone().unwrap_or_default())
            .w_full()
            .padding(s.lg)
            .gap(s.md)
            .child(self.header(t))
            .child(body)
            .child(self.foot(t))
            .on_key(move |st: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                if !matches!(ev.key, Key::Escape) {
                    return false;
                }
                escape(st, tx);
                true
            })
            .modal_tx(!sheet, backdrop);
        panel = if sheet {
            panel
                .h_full()
                .fill(crate::surface::fill(t, crate::surface::Elevation::Overlay))
        } else {
            let card = panel
                .max_w(t.kit.ty.ui.size * self.measure)
                .shrink()
                .min_h(s.none);
            crate::dialog::shape(t, card)
        };
        layer.push(crate::motion::overlay(
            t,
            el().key(format!("{}-scrim", self.key))
                .absolute(s.none, s.none)
                .w_full()
                .h_full()
                .fill(t.kit.c.scrim)
                .a11y_hidden(),
        ));
        let mut place = col()
            .key(format!("{}-layer", self.key))
            .absolute(s.none, s.none)
            .w_full()
            .h_full();
        if !sheet {
            place = place.padding(s.md).center();
        }
        layer.push(crate::motion::dialog(
            t,
            place.child(crate::motion::still(panel)),
        ));
    }

    fn header(&self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let mut copy = col().grow(1.0).shrink().gap(s.xxs).child(
            text(self.title.clone())
                .key("title")
                .font(TextRole::PageTitle.style(t, self.class))
                .color(k.c.text_base)
                .a11y_hidden(),
        );
        if let Some(d) = &self.description {
            copy = copy.child(
                text(d.clone())
                    .key("description")
                    .font(TextRole::Body.style(t, self.class))
                    .color(k.c.text_muted)
                    .wrap()
                    .w_full()
                    .a11y_hidden(),
            );
        }
        let close = IconButton::new(k.glyph.close)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Regular)
            .label(SheetWords::Close.text(self.locale))
            .build(k)
            .key("close")
            .on_press_tx(self.ask(Leave::CloseButton));
        row()
            .key(format!("{}-header", self.key))
            .w_full()
            .gap(s.sm)
            .items_start()
            .child(copy)
            .child(crate::focus::ring(t, close))
    }

    fn foot(&mut self, t: &Tokens) -> El {
        let class = self.class;
        if !self.asking {
            let actions = std::mem::take(&mut self.actions);
            return line(
                t,
                class,
                actions.into_iter().map(|a| a.build(t, class)).collect(),
            );
        }
        let noop: Handler<S> = Rc::new(|_: &mut S| {});
        let keep = self.keep.clone().unwrap_or_else(|| Rc::clone(&noop));
        let discard = self.discard.clone().unwrap_or(noop);
        question(t, (class, self.locale), keep, discard)
    }
}

impl<S> std::fmt::Debug for SheetDialog<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SheetDialog")
            .field("key", &self.key)
            .field("title", &self.title)
            .field("open", &self.open)
            .field("actions", &self.actions)
            .finish_non_exhaustive()
    }
}
