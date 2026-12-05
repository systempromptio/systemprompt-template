//! Sign-in as one card whose content changes by step, the brand mark its one
//! hero surface and each field in the kit's text field shell.
//!
//! The instance address (or the one a managed phone is locked to), the ways to
//! sign in, the browser, a kept sign-in being restored, the pairing code
//! (typed, or scanned once the camera's reason is shown), an update the
//! instance requires, the instance's key to trust, a refusal no field fixes,
//! and the first sync. Every refusal is drawn on the step that caused it. At
//! Compact the card is the page and its actions sit at the foot above the
//! keyboard; at Regular it is a centred card.

use systemprompt_ui_components::button::{self as kit_button, ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::surface::{Elevation, Notch, brand_mark, shape};
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::{body, page_title};

use super::Ctx;
use super::words::ShellWords;
use crate::model::SignInStage;
use crate::state::{Intent, PhoneState};

mod holds;
mod key;
mod lapse;
mod steps;
mod words;

pub(super) const SIGNIN_KEY: &str = "signin";
pub(super) const HEADING_KEY: &str = "signin-heading";
// Why: the card's measure at Regular in the theme's tall rows: an address
// and its error each fit one line.
const CARD_IN_ROWS: f32 = 11.0;

// Why: one step's heading, what it shows and its actions.
struct Step {
    heading: String,
    body: Vec<El>,
    actions: Vec<El>,
}

fn words(c: &Ctx<'_>, copy: String) -> El {
    body(c.t, c.size, copy)
        .key("step-body")
        .color(c.t.phone.text_secondary)
        .wrap()
}

fn button(
    c: &Ctx<'_>,
    (key, label): (&str, &str),
    kind: ButtonKind,
    press: impl Fn(&mut PhoneState) + 'static,
) -> El {
    let props = ButtonProps::new(key, label)
        .size(super::control(c.size))
        .kind(kind);
    // Why: each step has one primary action, and Return (or the keyboard's
    // Go) presses it.
    let props = if kind == ButtonKind::Primary {
        props.default_action()
    } else {
        props
    };
    action(c, props.view(c.t, press))
}

// Why: an action spans the page at Compact, a touch target under the thumb,
// and is as wide as its label in the Regular card.
fn action(c: &Ctx<'_>, el: El) -> El {
    kit_button::fit(c.size, super::touch(el, c))
}

fn back(c: &Ctx<'_>, label: &str) -> El {
    button(
        c,
        ("signin-back", label),
        ButtonKind::Ghost,
        |s: &mut PhoneState| {
            s.send(Intent::SignInBack);
        },
    )
}

// Why: the brand mark, one end of the flight that carries it into home.
fn mark(c: &Ctx<'_>) -> El {
    let mark = brand_mark(c.t, "signin-mark", c.t.icons.lg * 2.0);
    motion::connected_mark(c.t, mark, "launch")
}

// Why: a live phone's first frames: the launch screen's ground with the
// mark on it and nothing to press, until the client says what comes next.
fn launch(c: &Ctx<'_>, s: &PhoneState) -> El {
    let words = ShellWords::Starting.text(s.locale);
    col()
        .key(SIGNIN_KEY)
        .role("main")
        .label(words)
        .busy(true)
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .fill(c.t.phone.canvas)
        .child(mark(c))
}

fn step(c: &Ctx<'_>, s: &PhoneState) -> Step {
    match &s.signin {
        SignInStage::Launching => Step {
            heading: ShellWords::Starting.text(s.locale).to_owned(),
            body: Vec::new(),
            actions: Vec::new(),
        },
        SignInStage::Address { .. }
        | SignInStage::Managed { .. }
        | SignInStage::Options { .. }
        | SignInStage::Browser { .. }
        | SignInStage::Restoring { .. }
        | SignInStage::Pairing { .. } => steps::step(c, s),
        SignInStage::Update { .. }
        | SignInStage::Trust { .. }
        | SignInStage::Problem(_)
        | SignInStage::Syncing
        | SignInStage::SyncFailed { .. }
        | SignInStage::Unavailable { .. }
        | SignInStage::Lapsed { .. } => holds::step(c, s),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn sign_in(c: &Ctx<'_>, s: &PhoneState) -> El {
    if s.signin == SignInStage::Launching {
        return launch(c, s);
    }
    let sp = &c.t.layout.space;
    let Step {
        heading,
        mut body,
        actions,
    } = step(c, s);
    // Why: a call the client made for this card that failed (no reply from
    // the instance, a refused request) lands in `notice`; the frame that
    // draws it elsewhere is not on screen before sign-in.
    if let Some(words) = &s.notice {
        body.push(
            InlineNotice::new("notice", words.clone())
                .size_class(c.size)
                .action(
                    words::PhoneSignInWords::Dismiss.text(c.locale),
                    |s: &mut PhoneState| s.notice = None,
                )
                .build(c.t),
        );
    }
    let id = s.signin.id();
    let top = col()
        .key("signin-top")
        .w_full()
        .gap(sp.lg)
        .child(mark(c))
        .child(
            col()
                .key(format!("signin-step-{id}"))
                .w_full()
                .gap(sp.md)
                .child(
                    page_title(c.t, c.size, heading.clone())
                        .key(HEADING_KEY)
                        .level(1)
                        .label(heading)
                        .wrap(),
                )
                .children(body),
        );
    let buttons = col()
        .key(format!("signin-actions-{id}"))
        .w_full()
        .gap(sp.xs)
        .children(actions);
    if c.size.is_compact() {
        return col()
            .key(SIGNIN_KEY)
            .role("main")
            .label(ShellWords::SignIn.text(c.locale))
            .w_full()
            .h_full()
            .px(sp.md)
            .pt(c.insets.top + sp.xl)
            .pb(sp.md)
            .justify_between()
            .fill(c.t.phone.canvas)
            .child(top)
            .child(super::keyboard_lift(buttons, c));
    }
    let card = col()
        .key("signin-card")
        .w(c.t.layout.row_tall * CARD_IN_ROWS)
        .fill(c.t.phone.sheet)
        .padding(sp.xl)
        .gap(sp.xl)
        .child(top)
        .child(buttons);
    col()
        .key(SIGNIN_KEY)
        .role("main")
        .label(ShellWords::SignIn.text(c.locale))
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .fill(c.t.phone.canvas)
        .child(shape(c.t, card, Elevation::Floating, Notch::Large))
}
