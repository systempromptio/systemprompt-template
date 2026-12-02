//! The steps that hold the person on the gate while the phone is busy or
//! waits on them outside a sign-in: a saved session restoring, an app below
//! the instance's minimum version (the two versions side by side, with the
//! update offer or who to ask for it), that update downloading, the manifest
//! key to trust (and a changed key, both fingerprints shown), and the first
//! sync with each way it can stop.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::indicators::ProgressBar;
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

#[expect(
    clippy::needless_pass_by_value,
    reason = "a callback signature takes it by value"
)]
fn callout<S>(c: StepCx<'_, S>, tone: CalloutTone, title: &str, cause: String, next: &str) -> El {
    Callout::new("problem", tone, title.to_owned(), format!("{cause}."))
        .next_step(next.to_owned())
        .size_class(c.size)
        .build(c.t)
        .live_region(LiveRegion::Assertive)
}

fn sign_out<S: 'static>(c: StepCx<'_, S>, kind: ButtonKind) -> El {
    button(
        c,
        "sign-out",
        strings::SIGN_OUT,
        kind,
        SignInIntent::SignOut,
    )
}

pub(super) fn restoring<S>(c: StepCx<'_, S>, instance: &str) -> Step {
    let (heading, said) = if instance.is_empty() {
        (strings::OPENING, strings::OPENING.to_owned())
    } else {
        (strings::RESTORING, strings::restoring(instance))
    };
    Step {
        heading: heading.to_owned(),
        body: vec![progress(c, "restoring", heading, said)],
        actions: Vec::new(),
    }
}

pub(super) fn updating<S>(c: StepCx<'_, S>, percent: Option<u8>) -> Step {
    Step {
        heading: strings::UPDATING.to_owned(),
        body: vec![progress(
            c,
            "updating",
            strings::UPDATING,
            strings::updating(percent),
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
        .child(fact(c, "this-app", strings::THIS_APP, running.to_owned()))
        .child(fact(
            c,
            "instance-accepts",
            strings::INSTANCE_ACCEPTS,
            strings::or_later(floor),
        ));
    let mut body = vec![mark, facts];
    let mut actions = Vec::new();
    if update {
        actions.push(button(
            c,
            "update",
            strings::UPDATE,
            ButtonKind::Primary,
            SignInIntent::OpenUpdate,
        ));
    } else {
        body.push(words(t, size, "ask-admin", strings::ASK_ADMIN).live_region(LiveRegion::Polite));
        actions.push(button(
            c,
            "retry",
            strings::CHECK_AGAIN,
            ButtonKind::Secondary,
            SignInIntent::Retry,
        ));
    }
    actions.push(button(
        c,
        "other-instance",
        strings::OTHER,
        ButtonKind::Ghost,
        SignInIntent::Back,
    ));
    Step {
        heading: strings::UPDATE_TITLE.to_owned(),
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
        .label(strings::fact(label, &value))
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, label.to_owned()).a11y_hidden())
        .child(typography::figure(t, size, value).a11y_hidden())
}

fn fingerprint<S>(c: StepCx<'_, S>, key: &str, which: &str, value: &str) -> El {
    typography::mono(c.t, c.size, strings::key_line(which, value))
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
    let offered_line = fingerprint(c, "offered-key", strings::OFFERED, offered);
    let (body, trust, leave) = match pinned {
        None => (
            vec![
                words(t, size, "step-body", strings::key_body(instance)),
                offered_line,
            ],
            strings::TRUST,
            button(
                c,
                "cancel-key",
                strings::CANCEL,
                ButtonKind::Ghost,
                SignInIntent::SignOut,
            ),
        ),
        Some(pinned) => (
            vec![
                callout(
                    c,
                    CalloutTone::Danger,
                    strings::KEY_CHANGED,
                    strings::KEY_CHANGED_CAUSE.to_owned(),
                    strings::KEY_CHANGED_NEXT,
                ),
                fingerprint(c, "pinned-key", strings::PINNED, pinned),
                offered_line,
            ],
            strings::TRUST_NEW,
            sign_out(c, ButtonKind::Ghost),
        ),
    };
    Step {
        heading: strings::KEY_TITLE.to_owned(),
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
            strings::RETRY,
            ButtonKind::Primary,
            SignInIntent::Retry,
        )
    };
    let (body, actions) = match hold {
        SyncHold::Syncing => (
            progress(c, "syncing", strings::SYNC, strings::syncing(instance)),
            vec![sign_out(c, ButtonKind::Ghost)],
        ),
        SyncHold::Failed(cause) => {
            let (said, next) = strings::sync_cause(*cause);
            (
                callout(
                    c,
                    CalloutTone::Warning,
                    strings::SYNC_FAILED,
                    said.to_owned(),
                    next,
                ),
                vec![retry(), sign_out(c, ButtonKind::Ghost)],
            )
        },
        SyncHold::PinUnwritable => (
            callout(
                c,
                CalloutTone::Warning,
                strings::PIN_UNWRITABLE,
                strings::PIN_UNWRITABLE_CAUSE.to_owned(),
                strings::PIN_UNWRITABLE_NEXT,
            ),
            vec![retry(), sign_out(c, ButtonKind::Ghost)],
        ),
        SyncHold::BuildRefused { missing } => (
            callout(
                c,
                CalloutTone::Danger,
                strings::BUILD_REFUSED,
                strings::build_refused(instance, missing),
                strings::BUILD_REFUSED_NEXT,
            ),
            vec![sign_out(c, ButtonKind::Primary)],
        ),
    };
    Step {
        heading: strings::SYNC.to_owned(),
        body: vec![body],
        actions,
    }
}
