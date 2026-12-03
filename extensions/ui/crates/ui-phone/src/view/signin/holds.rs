//! The steps that hold the sign-in: an update the instance requires, a
//! refusal no field fixes (the key review is in `key`), the first sync and its
//! failure, and a phone that cannot sign in at all.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, col, icon, row};
use systemprompt_ui_components::typography::{figure, meta};

use super::{Step, back, button, strings, words};
use crate::model::{SignInProblem, SignInStage};
use crate::state::{Intent, PhoneState};
use crate::view::Ctx;

fn sign_out(c: &Ctx<'_>) -> El {
    button(
        c,
        ("signin-out", "Sign out"),
        ButtonKind::Ghost,
        |s: &mut PhoneState| {
            s.send(Intent::SignOut);
        },
    )
}

// Why: one version as a fact: what it is, then the number in the figure
// face so the two versions line up and read as values.
fn fact(c: &Ctx<'_>, key: &str, which: &str, value: String) -> El {
    let line = format!("{which}: {value}");
    col()
        .key(key.to_owned())
        .label(line)
        .w_full()
        .child(
            meta(c.t, c.size, which.to_owned())
                .color(c.t.phone.text_secondary)
                .a11y_hidden(),
        )
        .child(figure(c.t, c.size, value).a11y_hidden())
}

fn update(
    c: &Ctx<'_>,
    instance: &str,
    (floor, running): (&str, &str),
    location: Option<&String>,
) -> Step {
    let sp = &c.t.layout.space;
    let mark = icon(&glyphs::UPDATE, c.t.icons.lg)
        .key("update-mark")
        .color(c.t.phone.text_secondary)
        .a11y_hidden();
    let facts = row()
        .key("update-facts")
        .w_full()
        .gap(sp.lg)
        .child(fact(
            c,
            "update-running",
            strings::THIS_APP,
            running.to_owned(),
        ))
        .child(fact(
            c,
            "update-floor",
            strings::ACCEPTS,
            strings::floor(floor),
        ));
    let mut body = vec![mark, words(c, strings::update_body(instance)), facts];
    let mut actions = Vec::new();
    // Why: with no update on offer the next step is the administrator's,
    // and checking again is the one thing the phone itself can do.
    let again_kind = location.map_or_else(
        || {
            body.push(words(c, strings::ASK_FOR_UPDATE.to_owned()).key("update-ask"));
            ButtonKind::Primary
        },
        |location| {
            let location = location.clone();
            actions.push(button(
                c,
                ("update", strings::GET_UPDATE),
                ButtonKind::Primary,
                move |s: &mut PhoneState| s.platform().open_url(&location),
            ));
            ButtonKind::Secondary
        },
    );
    actions.push(button(
        c,
        ("check-again", strings::CHECK_AGAIN),
        again_kind,
        PhoneState::submit_address,
    ));
    actions.push(back(c, strings::OTHER));
    Step {
        heading: strings::UPDATE_TITLE.to_owned(),
        body,
        actions,
    }
}

fn problem(c: &Ctx<'_>, locale: Locale, problem: &SignInProblem) -> Step {
    match problem {
        SignInProblem::Denied { instance } => super::lapse::denied(c, locale, instance),
        SignInProblem::CleartextRefused { address } => Step {
            heading: "This address is not secure".to_owned(),
            body: vec![words(
                c,
                format!(
                    "{address} uses plain HTTP, which this app does not allow. Use the instance's https address."
                ),
            )],
            actions: vec![button(
                c,
                ("signin-back", "Use another address"),
                ButtonKind::Primary,
                |s: &mut PhoneState| s.signin = SignInStage::default(),
            )],
        },
        SignInProblem::CertificateRefused { address } => {
            let again = address.clone();
            Step {
                heading: "The instance's certificate was refused".to_owned(),
                body: vec![words(
                    c,
                    format!(
                        "This phone does not trust the certificate {address} presents. Ask your administrator, then try again."
                    ),
                )],
                actions: vec![
                    button(
                        c,
                        ("retry", "Try again"),
                        ButtonKind::Primary,
                        move |s: &mut PhoneState| {
                            s.send(Intent::SubmitAddress(again.clone()));
                        },
                    ),
                    back(c, "Use another instance"),
                ],
            }
        },
        SignInProblem::Incompatible { missing } => {
            let copy = if missing.is_empty() {
                "This app is too old for the instance. Update the app, then sign in.".to_owned()
            } else {
                format!(
                    "This app does not have what the instance needs on the phone: {}. Update the app, then sign in.",
                    missing.join(", ")
                )
            };
            let leave = if missing.is_empty() {
                back(c, "Use another instance")
            } else {
                sign_out(c)
            };
            Step {
                heading: "This app cannot sign in here".to_owned(),
                body: vec![words(c, copy)],
                actions: vec![leave],
            }
        },
    }
}

pub(super) fn step(c: &Ctx<'_>, s: &PhoneState) -> Step {
    match &s.signin {
        SignInStage::Update {
            floor,
            running,
            update: location,
        } => update(
            c,
            s.instance.as_deref().unwrap_or_default(),
            (floor, running),
            location.as_ref(),
        ),
        SignInStage::Trust { offered, pinned } => super::key::review(
            c,
            s.instance.as_deref().unwrap_or_default(),
            offered,
            pinned.as_ref(),
        ),
        SignInStage::Problem(refused) => problem(c, s.locale, refused),
        SignInStage::Lapsed { instance, address } => {
            super::lapse::lapsed(c, s.locale, instance, address)
        },
        SignInStage::SyncFailed { cause } => Step {
            heading: "Your workspace did not load".to_owned(),
            body: vec![
                Callout::new(
                    "sync-failed",
                    CalloutTone::Danger,
                    "The first sync failed",
                    cause.clone(),
                )
                .size_class(c.size)
                .build(c.t),
            ],
            actions: vec![
                button(
                    c,
                    ("retry", "Try again"),
                    ButtonKind::Primary,
                    |s: &mut PhoneState| {
                        s.send(Intent::SyncNow);
                    },
                ),
                sign_out(c),
            ],
        },
        SignInStage::Unavailable { cause } => Step {
            heading: "Sign-in is not available".to_owned(),
            body: vec![
                Callout::new(
                    "problem",
                    CalloutTone::Danger,
                    "This phone cannot sign in",
                    cause.clone(),
                )
                .next_step("Ask your administrator, or use a supported device.")
                .size_class(c.size)
                .build(c.t),
            ],
            actions: Vec::new(),
        },
        _ => Step {
            heading: "Getting your workspace".to_owned(),
            body: vec![
                words(
                    c,
                    "Reading what this instance lets you do on the phone.".to_owned(),
                ),
                Spinner::new()
                    .label("Syncing")
                    .reduced_motion(c.reduced)
                    .build(c.t),
            ],
            actions: Vec::new(),
        },
    }
}
