//! The line about this device's push notifications over the Compact inbox:
//! the ask with what allowing brings, a denial with the way to Settings, a
//! registration in flight, held, revoked or failed, each with its one way
//! forward.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::strings::{self, NoticeWords as W, word};
use super::{Dispatch, NotificationIntent, PushBanner, age};
use crate::governance::ago_in;

// Why: allowing is the one thing the ask is for, so it is its primary.
const PUSH_ALLOW_KEY: &str = "push-allow";

pub(super) fn quiet(key: &str, words: String, size: SizeClass) -> InlineNotice {
    InlineNotice::new(key.to_owned(), words).size_class(size)
}

pub(super) fn call<S: 'static>(
    send: Dispatch<S>,
    intent: NotificationIntent,
) -> impl Fn(&mut S) + 'static {
    move |state: &mut S| send(state, intent.clone())
}

// Why: the banner's key names its state, as the page's line does.
pub(super) fn push_line<S: 'static>(
    t: &Tokens,
    banner: &PushBanner,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let say = |key: W| word(l, key).to_owned();
    let register = |notice: InlineNotice, can: bool| {
        if can {
            notice.action(
                say(W::PushRegister),
                call(send, NotificationIntent::RegisterPush),
            )
        } else {
            notice
        }
    };
    match banner {
        PushBanner::Ask => Callout::new(
            "push-ask",
            CalloutTone::Info,
            say(W::PushAskTitle),
            say(W::PushAsk),
        )
        .size_class(size)
        .action_keyed(
            PUSH_ALLOW_KEY,
            ButtonKind::Primary,
            say(W::PushAllow),
            call(send, NotificationIntent::AllowPush),
        )
        .build(t),
        PushBanner::Denied => Callout::new(
            "push-denied",
            CalloutTone::Warning,
            say(W::PushDeniedTitle),
            say(W::PushDenied),
        )
        .size_class(size)
        .action(
            say(W::PushSettings),
            call(send, NotificationIntent::OpenPushSettings),
        )
        .build(t),
        PushBanner::Unavailable => {
            quiet("push-unavailable", say(W::PushUnavailable), size).build(t)
        },
        PushBanner::Ready => register(quiet("push-ready", say(W::PushReady), size), true).build(t),
        PushBanner::Registering => quiet("push-registering", say(W::PushRegistering), size)
            .build(t)
            .busy(true),
        PushBanner::Registered { provider, ago } => quiet(
            "push-registered",
            strings::push_registered(l, provider, &ago_in(l, age(*ago))),
            size,
        )
        .action(
            say(W::PushRevoke),
            call(send, NotificationIntent::RevokePush),
        )
        .build(t),
        PushBanner::Revoked { can_register } => register(
            quiet("push-revoked", say(W::PushRevoked), size),
            *can_register,
        )
        .build(t),
        PushBanner::Failed {
            cause,
            can_register,
        } => {
            let callout = Callout::new(
                "push-failed",
                CalloutTone::Danger,
                say(W::PushFailedTitle),
                cause.clone(),
            )
            .size_class(size);
            if *can_register {
                callout
                    .action(say(W::Retry), call(send, NotificationIntent::RegisterPush))
                    .build(t)
            } else {
                callout.build(t)
            }
        },
        PushBanner::Refused => {
            register(quiet("push-refused", say(W::PushRefused), size), true).build(t)
        },
    }
}
