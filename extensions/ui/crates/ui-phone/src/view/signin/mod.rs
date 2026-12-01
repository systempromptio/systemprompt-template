//! Sign-in as one card whose content changes by step, the brand mark its
//! one hero surface and each field on the raised surface with a hairline: the
//! instance address, the ways to sign in, the browser, the pairing code (typed
//! or scanned), an update the instance requires, the instance's key to trust,
//! and the first sync. Every refusal is drawn on the step that caused it. At
//! Compact the card is the page and its actions sit at the foot above the
//! keyboard; at Regular it is a centred card.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::surface::{Elevation, Notch, brand_mark, shape};
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::{body, mono, page_title};

use super::Ctx;
use crate::model::SignInStage;
use crate::state::{Intent, PhoneState};
use field::Field;

mod field;

pub const SIGNIN_KEY: &str = "signin";
pub const HEADING_KEY: &str = "signin-heading";
// Why: the card's measure at Regular in the theme's tall rows: an address
// and its error each fit one line.
const CARD_IN_ROWS: f32 = 11.0;

struct Step {
    heading: String,
    body: Vec<El>,
    actions: Vec<El>,
}

fn back(c: &Ctx<'_>, words: &str) -> El {
    super::touch(
        ButtonProps::new("signin-back", words)
            .size(super::control(c.size))
            .kind(ButtonKind::Ghost)
            .view(c.t, |s: &mut PhoneState| s.send(Intent::SignInBack)),
        c,
    )
}

fn step(c: &Ctx<'_>, s: &PhoneState) -> Step {
    let t = c.t;
    let words = |copy: String| {
        body(t, c.size, copy)
            .key("step-body")
            .color(t.phone.text_secondary)
            .wrap()
    };
    match &s.signin {
        SignInStage::Address { checking, problem } => Step {
            heading: "Sign in".to_owned(),
            body: vec![
                words("Type the address of your organisation's instance.".to_owned()),
                Field::new("address", "Instance address")
                    .placeholder("acme.systemprompt.io")
                    .problem(problem.clone())
                    .view(c, &s.address, |s: &mut PhoneState| &mut s.address),
            ],
            actions: vec![
                super::touch(ButtonProps::new("continue", "Continue")
            .size(super::control(c.size))
                    .kind(ButtonKind::Primary)
                    .busy(*checking)
                    .disabled(*checking)
                    .view(t, PhoneState::submit_address), c),
            ],
        },
        SignInStage::Options { instance, browser, pairing } => {
            let mut actions = Vec::new();
            if *browser {
                actions.push(
                    super::touch(ButtonProps::new("browser", "Continue in the browser")
            .size(super::control(c.size))
                        .kind(ButtonKind::Primary)
                        .view(t, |s: &mut PhoneState| s.send(Intent::ChooseBrowser)), c),
                );
            }
            if *pairing {
                actions.push(
                    super::touch(ButtonProps::new("pairing", "Use a pairing code")
            .size(super::control(c.size))
                        .view(t, |s: &mut PhoneState| s.send(Intent::ChoosePairing)), c),
                );
            }
            actions.push(back(c, "Use another instance"));
            Step {
                heading: format!("Sign in to {instance}"),
                body: vec![words("Choose how to sign in.".to_owned())],
                actions,
            }
        },
        SignInStage::Browser { instance } => Step {
            heading: "Finish in the browser".to_owned(),
            body: vec![
                words(format!(
                    "Sign in to {instance} in the browser sheet. This screen goes on when it returns."
                )),
                Spinner::new().label("Waiting for the browser").reduced_motion(c.reduced).build(t),
            ],
            actions: vec![
                super::touch(ButtonProps::new("browser-again", "Open the browser again")
            .size(super::control(c.size))
                    .view(t, |s: &mut PhoneState| s.send(Intent::ChooseBrowser)), c),
                back(c, "Back"),
            ],
        },
        SignInStage::Pairing { checking, problem } => Step {
            heading: "Enter the pairing code".to_owned(),
            body: vec![
                words("On your computer, open Devices on the instance, then type or scan the code it shows.".to_owned()),
                Field::new("pairing-code", "Pairing code")
                    .placeholder("KQ7-4MZ")
                    .problem(problem.clone())
                    .view(c, &s.pairing, |s: &mut PhoneState| &mut s.pairing),
            ],
            actions: vec![
                super::touch(ButtonProps::new("pair", "Sign in")
            .size(super::control(c.size))
                    .kind(ButtonKind::Primary)
                    .busy(*checking)
                    .disabled(*checking)
                    .view(t, PhoneState::submit_pairing), c),
                super::touch(ButtonProps::new("scan", "Scan the code")
            .size(super::control(c.size)).view(t, PhoneState::scan_pairing), c),
                back(c, "Back"),
            ],
        },
        SignInStage::Update { floor, running } => Step {
            heading: "Update the app".to_owned(),
            body: vec![words(format!(
                "This instance needs version {floor} or later. This phone has {running}. Update the app, then sign in."
            ))],
            actions: vec![back(c, "Use another instance")],
        },
        SignInStage::Trust { fingerprint, changed } => Step {
            heading: if *changed {
                "The instance's key changed".to_owned()
            } else {
                "Trust this instance".to_owned()
            },
            body: vec![
                words("Check that this fingerprint matches the one your administrator gave you.".to_owned()),
                mono(t, c.size, fingerprint.clone()).key("fingerprint").wrap(),
            ],
            actions: vec![
                super::touch(ButtonProps::new("trust", "Trust")
            .size(super::control(c.size))
                    .kind(ButtonKind::Primary)
                    .view(t, |s: &mut PhoneState| s.send(Intent::TrustKey)), c),
                super::touch(ButtonProps::new("signin-out", "Sign out")
            .size(super::control(c.size))
                    .kind(ButtonKind::Ghost)
                    .view(t, |s: &mut PhoneState| s.send(Intent::SignOut)), c),
            ],
        },
        SignInStage::Syncing => Step {
            heading: "Getting your workspace".to_owned(),
            body: vec![
                words("Reading what this instance lets you do on the phone.".to_owned()),
                Spinner::new().label("Syncing").reduced_motion(c.reduced).build(t),
            ],
            actions: Vec::new(),
        },
        SignInStage::Unavailable { cause } => Step {
            heading: "Sign-in is not available".to_owned(),
            body: vec![
                Callout::new("problem", CalloutTone::Danger, "This phone cannot sign in", cause.clone())
                    .next_step("Ask your administrator, or use a supported device.")
                    .size_class(c.size)
                    .build(t),
            ],
            actions: Vec::new(),
        },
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
