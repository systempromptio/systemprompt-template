//! A bottom sheet: the Compact presentation of a menu or a picker.
//!
//! It rises from the foot on the `sheet` spring over a scrim that dims the
//! page with the falloff, keeps the home indicator's area clear and rides
//! the keyboard, and follows a finger that drags its grabber down: a release
//! past halfway, by position and velocity, dismisses it. Back, Escape and a
//! press on the scrim dismiss it too. Under reduced motion it lands at once.
//! Whether it is open is the caller's state; its pull is the overlay's.

use std::rc::Rc;

use systemprompt_ui_components::action_sheet::ActionRow;
use systemprompt_ui_components::layout::hairline_rule;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::rune::{
    Drag, El, Phase, TextStyle, Transition, Tx, col, el, text,
};

use super::super::Ctx;
use crate::state::PhoneState;

pub const SHEET_SUFFIX: &str = "-sheet";
pub const SHEET_GRABBER_SUFFIX: &str = "-grabber";

// Why: the share of the window's height a pull is measured against, so half
// of it (a quarter of the screen) or a flick lets the sheet go.
const PULL_SHARE: f32 = 0.5;

// Why: a title a person wrote (a chat's first prompt) wraps once and is then
// cut with an ellipsis, so the sheet keeps its width.
const TITLE_LINES: usize = 2;

type Dismiss = Rc<dyn Fn(&mut PhoneState)>;

/// A bottom sheet's title, content and the way it closes.
// Why: lint-ok: core-duplicate the phone's bottom sheet widget, not an ODF spreadsheet sheet
pub struct Sheet {
    key: String,
    title: String,
    children: Vec<El>,
    dismiss: Dismiss,
}

impl std::fmt::Debug for Sheet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sheet")
            .field("key", &self.key)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Sheet {
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        dismiss: impl Fn(&mut PhoneState) + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            children: Vec::new(),
            dismiss: Rc::new(dismiss),
        }
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    // Why: one command of a menu, drawn as the shared action row; a
    // destructive one after others stands under a rule. The command's own
    // handler closes the sheet by changing the state that opened it.
    #[must_use]
    pub fn command(mut self, c: &Ctx<'_>, command: ActionRow) -> Self {
        if command.is_danger() && !self.children.is_empty() {
            self.children.push(hairline_rule(c.t, command.rule_key()));
        }
        self.child(command.build(c.t))
    }

    #[must_use]
    pub fn action(
        self,
        c: &Ctx<'_>,
        key: impl Into<String>,
        label: impl Into<String>,
        press: impl Fn(&mut PhoneState) + 'static,
    ) -> Self {
        self.command(c, ActionRow::new(key, label).on_press(press))
    }

    fn grabber(&self, c: &Ctx<'_>, travel: f32) -> El {
        let sp = &c.t.layout.space;
        let lookahead = c.t.motion.release_lookahead;
        let dismiss = Rc::clone(&self.dismiss);
        col()
            .key(format!("{}{SHEET_GRABBER_SUFFIX}", self.key))
            .w_full()
            .min_h(c.size.hit_target(c.t))
            .center()
            .a11y_hidden()
            .child(
                el().key("pill")
                    .w(sp.xl)
                    .h(sp.xxs)
                    .radius(c.t.layout.radius_full)
                    .fill(c.t.phone.hairline),
            )
            .on_drag(move |s: &mut PhoneState, d: &mut Drag, tx: &mut Tx| {
                let share = d.dy / travel;
                if d.phase != Phase::Up {
                    s.overlay.pull(share, tx.clock());
                } else if d.cancelled() {
                    s.overlay.cancel_pull();
                } else if s.overlay.release(share, tx.clock(), lookahead) {
                    dismiss(s);
                }
            })
    }

    fn title(&self, c: &Ctx<'_>) -> El {
        let t = c.t;
        text(self.title.clone())
            .key("sheet-title")
            .font(TextStyle {
                weight: t.headings.title.weight,
                ..t.kit.ty.body
            })
            .color(t.phone.text_strong)
            .w_full()
            .wrap()
            .max_lines(TITLE_LINES)
            .a11y_hidden()
    }

    pub(super) fn build(self, c: &Ctx<'_>, s: &PhoneState) -> [El; 2] {
        let sp = &c.t.layout.space;
        let height = s.viewport.1.max(1.0);
        let travel = height * PULL_SHARE;
        let cover = motion::Cover {
            shown: 1.0 - s.overlay.pulled(),
            width: travel,
            dragging: s.overlay.is_pulling(),
            settle: motion::sheet(c.t, c.reduced),
        };
        let scrim = motion::dim(c.t, format!("{}-scrim", self.key), c.t.phone.scrim, cover);
        let round = c.t.layout.surface_radius;
        let grabber = self.grabber(c, travel);
        let title = self.title(c);
        let dismiss = self.dismiss;
        // Why: the sheet's foot keeps the home indicator's area or the
        // keyboard clear, on the keyboard's own spring, as a dock does.
        let panel = motion::moving(
            col()
                .key(format!("{}{SHEET_SUFFIX}", self.key))
                .role("dialog")
                .label(self.title)
                .w_full()
                .max_h(height - c.insets.top - c.size.bar_height(c.t))
                .px(sp.md)
                .pb(c.insets.lift() + sp.sm)
                .token_motion(c.keyboard)
                .fill(c.t.phone.sheet)
                .corners([round, round, sp.none, sp.none])
                .child(grabber)
                .child(title)
                .child(motion::still(
                    col()
                        .key("sheet-body")
                        .w_full()
                        .shrink()
                        .min_h(sp.none)
                        .pt(sp.sm)
                        .gap(sp.xs)
                        .children(self.children),
                ))
                .modal(true, move |s: &mut PhoneState| {
                    s.overlay.cancel_pull();
                    dismiss(s);
                }),
        );
        let place = motion::moving(
            col()
                .key(format!("{}-layer", self.key))
                .absolute(sp.none, sp.none)
                .w_full()
                .h_full()
                .justify_end()
                .child(panel),
        )
        .offset(sp.none, (1.0 - cover.shown) * travel)
        .offset_motion(cover.curve())
        .transition(Transition::offset(sp.none, height))
        .transition_motion(cover.settle, cover.settle);
        [scrim, place]
    }
}
