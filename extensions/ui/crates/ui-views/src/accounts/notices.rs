//! What the person sees when a sign-in lapses or the person's session runs
//! out: the lapse banner over the work (why, what is paused, Sign in again
//! or Cancel while the browser waits, Switch instance, and Dismiss where the
//! host allows it, with how a failed sign-in ended), and the dialog shown
//! once per session when the person's session ends within a day (Renew now
//! or Not now).

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::words::AccountsWords as W;
use super::{AccountsIntent, Dispatch, ExpiryNotice, LapseCause, LapseNotice, SignInOutcome};
use crate::governance::touch_height;

pub const LAPSE_KEY: &str = "instance-lapse";
pub const EXPIRY_KEY: &str = "instance-expiry";

const fn title(cause: LapseCause) -> W {
    match cause {
        LapseCause::Expired => W::NoticeExpired,
        LapseCause::Revoked => W::NoticeRevoked,
        LapseCause::Refused => W::NoticeRefused,
        LapseCause::SessionEnded => W::NoticeSessionEnded,
    }
}

const fn outcome(o: SignInOutcome) -> W {
    match o {
        SignInOutcome::Denied => W::OutcomeDenied,
        SignInOutcome::TimedOut => W::OutcomeTimedOut,
        SignInOutcome::Unreachable => W::OutcomeUnreachable,
        SignInOutcome::Failed => W::OutcomeFailed,
    }
}

fn line(t: &Tokens, size: SizeClass, key: &str, words: &str, alert: bool) -> El {
    typography::meta(t, size, words)
        .key(key.to_owned())
        .role(if alert { "alert" } else { "status" })
        .label(words.to_owned())
        .live_region(if alert {
            LiveRegion::Assertive
        } else {
            LiveRegion::Polite
        })
        .wrap()
        .w_full()
}

fn press<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    (key, words, kind): (&str, &str, ButtonKind),
    (send, intent): (Dispatch<S>, AccountsIntent),
) -> El {
    ButtonProps::new(key.to_owned(), words.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

fn actions<S: 'static>(t: &Tokens, n: &LapseNotice, size: SizeClass, send: Dispatch<S>) -> El {
    let l: Locale = n.locale;
    let first = if n.waiting {
        press(
            t,
            size,
            ("lapse-cancel", W::Cancel.text(l), ButtonKind::Ghost),
            (send, AccountsIntent::CancelSignIn),
        )
    } else {
        let intent = AccountsIntent::SignInAgain(n.id.clone());
        press(
            t,
            size,
            ("lapse-sign-in", W::SignInAgain.text(l), ButtonKind::Primary),
            (send, intent),
        )
    };
    let switch = n.can_switch.then(|| {
        press(
            t,
            size,
            (
                "lapse-switch",
                W::SwitchInstance.text(l),
                ButtonKind::Secondary,
            ),
            (send, AccountsIntent::OpenInstances),
        )
    });
    let dismiss = n.dismissible.then(|| {
        press(
            t,
            size,
            ("lapse-dismiss", W::Dismiss.text(l), ButtonKind::Ghost),
            (send, AccountsIntent::DismissNotice),
        )
    });
    let bar = if size.is_compact() {
        col()
    } else {
        row().center_y()
    };
    bar.key("lapse-actions")
        .gap(t.layout.space.xs)
        .child(first)
        .children(switch)
        .children(dismiss)
}

pub fn lapse_banner<S: 'static>(
    t: &Tokens,
    n: &LapseNotice,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let l = n.locale;
    let label = [("label", n.label.as_str())];
    let body = if n.cause == LapseCause::SessionEnded {
        W::NoticeSessionBody
    } else {
        W::NoticeBody
    };
    let callout = Callout::new(
        "instance-lapse-callout",
        CalloutTone::Warning,
        title(n.cause).say(l, &label),
        body.say(l, &label),
    )
    .size_class(size)
    .build(t);
    let waiting = n
        .waiting
        .then(|| line(t, size, "lapse-waiting", W::Waiting.text(l), false));
    let failed = n
        .outcome
        .filter(|_| !n.waiting)
        .map(|o| line(t, size, "lapse-outcome", outcome(o).text(l), true));
    col()
        .key(LAPSE_KEY)
        .role("region")
        .label(W::NoticeRegion.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(callout)
        .children(waiting)
        .children(failed)
        .child(actions(t, n, size, send))
}

// Why: drawn while the host holds a notice; Not now stands first and takes
// focus, so a stray Enter starts no browser sign-in.
pub fn expiry_dialog<S: 'static>(
    t: &Tokens,
    notice: Option<&ExpiryNotice>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) {
    let Some(n) = notice else {
        return;
    };
    let l = n.locale;
    let mut dialog = Dialog::new(EXPIRY_KEY, W::ExpiryTitle.text(l))
        .open(true)
        .description(W::ExpiryBody.say(l, &[("time", &n.until)]))
        .on_close(move |s: &mut S| send(s, AccountsIntent::DismissExpiry));
    if n.renewing {
        dialog = dialog.child(line(t, size, "expiry-waiting", W::Waiting.text(l), false));
    } else if let Some(o) = n.outcome {
        dialog = dialog.child(line(t, size, "expiry-outcome", outcome(o).text(l), true));
    }
    dialog
        .action(
            DialogAction::new("expiry-later", W::NotNow.text(l))
                .on_press(move |s: &mut S| send(s, AccountsIntent::DismissExpiry)),
        )
        .action(
            DialogAction::new("expiry-renew", W::Renew.text(l))
                .kind(ActionKind::Primary)
                .busy(n.renewing)
                .on_press(move |s: &mut S| send(s, AccountsIntent::RenewSession)),
        )
        .build(t, layer);
}
