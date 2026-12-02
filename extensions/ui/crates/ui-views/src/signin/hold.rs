//! The steps that hold the person on the gate while the phone is busy or
//! waits on them outside a sign-in: a saved session restoring, an app below
//! the instance's minimum version (the two versions side by side, with the
//! update offer or who to ask for it), that update downloading, the manifest
//! key to trust (and a changed key, both fingerprints shown), and the first
//! sync with each way it can stop.

use super::strings::{HoldWords as H, SignInWords as W};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row};
use systemprompt_ui_components::{glyphs as marks, typography};

use super::steps::{Step, StepCx, button, words};
use super::{SignInIntent, SyncHold, strings};

fn progress<S>(c: StepCx<'_, S>, key: &str, label: &str, said: String) -> El {
    let (t, size) = (c.t, c.size);
    col()
        .key(key.to_owned())
        .role("status")
        .label(label.to_owned())
        .live_region(LiveRegion::Polite)
        .w_full()
        .gap(t.layout.space.xs)
        .child(words(t, size, "step-body", said))
        .child(
            ProgressBar::new(format!("{key}-progress"))
                .label(label.to_owned())
                .build(t),
        )
}

fn callout<S>(c: StepCx<'_, S>, tone: CalloutTone, title: &str, cause: &str, next: &str) -> El {
    Callout::new(
        "problem",
        tone,
        title.to_owned(),
        strings::sentence(c.locale, cause),
    )
    .next_step(next.to_owned())
    .size_class(c.size)
    .build(c.t)
    .live_region(LiveRegion::Assertive)
}

fn sign_out<S: 'static>(c: StepCx<'_, S>, kind: ButtonKind) -> El {
    button(
        c,
        "sign-out",
        H::SignOut.text(c.locale),
        kind,
        SignInIntent::SignOut,
    )
}

pub(super) fn restoring<S>(c: StepCx<'_, S>, instance: &str) -> Step {
    let (heading, said) = if instance.is_empty() {
        (
            H::Opening.text(c.locale),
            H::Opening.text(c.locale).to_owned(),
        )
    } else {
        (
            H::Restoring.text(c.locale),
            strings::say(c.locale, H::RestoringBody, "instance", instance),
        )
    };
    Step {
        heading: heading.to_owned(),
        body: vec![progress(c, "restoring", heading, said)],
        actions: Vec::new(),
    }
}

pub(super) fn updating<S>(c: StepCx<'_, S>, percent: Option<u8>) -> Step {
    Step {
        heading: W::Updating.text(c.locale).to_owned(),
        body: vec![progress(
            c,
            "updating",
            W::Updating.text(c.locale),
            strings::updating(c.locale, percent),
        )],
        actions: Vec::new(),
    }
}

pub(super) fn below_minimum<S: 'static>(
    c: StepCx<'_, S>,
    running: &str,
    floor: &str,
    update: bool,
) -> Step {
    let (t, size) = (c.t, c.size);
    let s = &t.layout.space;
    let mark = icon(&marks::UPDATE, t.icons.lg)
        .key("update-mark")
        .color(t.kit.c.icon_muted)
        .a11y_hidden();
    let facts = row()
        .key("versions")
        .w_full()
        .gap(s.xl)
        .child(fact(
            c,
            "this-app",
            W::ThisApp.text(c.locale),
            running.to_owned(),
        ))
        .child(fact(
            c,
            "instance-accepts",
            W::InstanceAccepts.text(c.locale),
            strings::say(c.locale, W::OrLater, "floor", floor),
        ));
    let mut body = vec![mark, facts];
    let mut actions = Vec::new();
    if update {
        actions.push(button(
            c,
            "update",
            W::Update.text(c.locale),
            ButtonKind::Primary,
            SignInIntent::OpenUpdate,
        ));
    } else {
        body.push(
            words(t, size, "ask-admin", W::AskAdmin.text(c.locale)).live_region(LiveRegion::Polite),
        );
        actions.push(button(
            c,
            "retry",
            W::CheckAgain.text(c.locale),
            ButtonKind::Secondary,
            SignInIntent::Retry,
        ));
    }
    actions.push(button(
        c,
        "other-instance",
        W::Other.text(c.locale),
        ButtonKind::Ghost,
        SignInIntent::Back,
    ));
    Step {
        heading: W::UpdateTitle.text(c.locale).to_owned(),
        body,
        actions,
    }
}

// Why: one version fact, its label in meta over its value as a figure, read
// as one line.
fn fact<S>(c: StepCx<'_, S>, key: &str, label: &str, value: String) -> El {
    let (t, size) = (c.t, c.size);
    col()
        .key(key.to_owned())
        .role("group")
        .label(strings::fact(c.locale, label, &value))
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, label.to_owned()).a11y_hidden())
        .child(typography::figure(t, size, value).a11y_hidden())
}

fn fingerprint<S>(c: StepCx<'_, S>, key: &str, which: &str, value: &str) -> El {
    typography::mono(c.t, c.size, strings::key_line(c.locale, which, value))
        .key(key.to_owned())
        .wrap()
        .w_full()
}

pub(super) fn key_trust<S: 'static>(
    c: StepCx<'_, S>,
    instance: &str,
    offered: &str,
    pinned: Option<&str>,
) -> Step {
    let (t, size) = (c.t, c.size);
    let offered_line = fingerprint(c, "offered-key", H::Offered.text(c.locale), offered);
    let (body, trust, leave) = match pinned {
        None => (
            vec![
                words(
                    t,
                    size,
                    "step-body",
                    strings::say(c.locale, H::KeyBody, "instance", instance),
                ),
                offered_line,
            ],
            H::Trust.text(c.locale),
            button(
                c,
                "cancel-key",
                W::Cancel.text(c.locale),
                ButtonKind::Ghost,
                SignInIntent::SignOut,
            ),
        ),
        Some(pinned) => (
            vec![
                callout(
                    c,
                    CalloutTone::Danger,
                    H::KeyChanged.text(c.locale),
                    H::KeyChangedCause.text(c.locale),
                    H::KeyChangedNext.text(c.locale),
                ),
                fingerprint(c, "pinned-key", H::Pinned.text(c.locale), pinned),
                offered_line,
            ],
            H::TrustNew.text(c.locale),
            sign_out(c, ButtonKind::Ghost),
        ),
    };
    Step {
        heading: H::KeyTitle.text(c.locale).to_owned(),
        body,
        actions: vec![
            button(
                c,
                "trust-key",
                trust,
                ButtonKind::Primary,
                SignInIntent::TrustKey,
            ),
            leave,
        ],
    }
}

pub(super) fn sync<S: 'static>(c: StepCx<'_, S>, instance: &str, hold: &SyncHold) -> Step {
    let retry = || {
        button(
            c,
            "retry",
            W::Retry.text(c.locale),
            ButtonKind::Primary,
            SignInIntent::Retry,
        )
    };
    let (body, actions) = match hold {
        SyncHold::Syncing => (
            progress(
                c,
                "syncing",
                H::Sync.text(c.locale),
                strings::say(c.locale, H::Syncing, "instance", instance),
            ),
            vec![sign_out(c, ButtonKind::Ghost)],
        ),
        SyncHold::Failed(cause) => {
            let (said, next) = strings::sync_cause(c.locale, *cause);
            (
                callout(
                    c,
                    CalloutTone::Warning,
                    H::SyncFailed.text(c.locale),
                    said,
                    next,
                ),
                vec![retry(), sign_out(c, ButtonKind::Ghost)],
            )
        },
        SyncHold::PinUnwritable => (
            callout(
                c,
                CalloutTone::Warning,
                H::PinUnwritable.text(c.locale),
                H::PinUnwritableCause.text(c.locale),
                H::PinUnwritableNext.text(c.locale),
            ),
            vec![retry(), sign_out(c, ButtonKind::Ghost)],
        ),
        SyncHold::BuildRefused { missing } => (
            callout(
                c,
                CalloutTone::Danger,
                H::BuildRefused.text(c.locale),
                &strings::build_refused(c.locale, instance, missing),
                H::BuildRefusedNext.text(c.locale),
            ),
            vec![sign_out(c, ButtonKind::Primary)],
        ),
    };
    Step {
        heading: H::Sync.text(c.locale).to_owned(),
        body: vec![body],
        actions,
    }
}
