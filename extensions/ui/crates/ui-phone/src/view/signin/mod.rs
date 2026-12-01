//! Sign-in as one card whose content changes by step, the brand mark its
//! one hero surface and each field on the raised surface with a hairline: the
//! instance address (or the one a managed phone is locked to), the ways to
//! sign in, the browser, a kept sign-in being restored, the pairing code
//! (typed, or scanned once the camera's reason is shown), an update the
//! instance requires, the instance's key to trust, a refusal no field fixes,
//! and the first sync. Every refusal is drawn on the step that caused it. At
//! Compact the card is the page and its actions sit at the foot above the
//! keyboard; at Regular it is a centred card.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::surface::{Elevation, Notch, brand_mark, shape};
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::{body, page_title};

use super::Ctx;
use crate::model::SignInStage;
use crate::state::{Intent, PhoneState};

mod field;
mod holds;
mod key;
mod steps;

pub const SIGNIN_KEY: &str = "signin";
pub const HEADING_KEY: &str = "signin-heading";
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
    super::touch(
        ButtonProps::new(key, label)
            .size(super::control(c.size))
            .kind(kind)
            .view(c.t, press),
        c,
    )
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

fn step(c: &Ctx<'_>, s: &PhoneState) -> Step {
    match &s.signin {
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
        | SignInStage::Unavailable { .. } => holds::step(c, s),
    }
}

pub fn sign_in(c: &Ctx<'_>, s: &PhoneState) -> El {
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
                .action("Dismiss", |s: &mut PhoneState| s.notice = None)
                .build(c.t),
        );
    }
    let id = s.signin.id();
    let top = col()
        .key("signin-top")
        .w_full()
        .gap(sp.lg)
        .child(brand_mark(c.t, "signin-mark", c.t.icons.lg * 2.0))
        .child(
            col()
                .key(format!("signin-step-{id}"))
                .w_full()
                .gap(sp.md)
                .child(
                    page_title(c.t, c.size, heading.clone())
                        .font(c.t.headings.heading)
                        .color(c.t.phone.text_strong)
                        .key(HEADING_KEY)
                        .role("heading")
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
            .label("Sign in")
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
        .label("Sign in")
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .fill(c.t.phone.grouped_canvas)
        .child(shape(c.t, card, Elevation::Floating, Notch::Large))
}
