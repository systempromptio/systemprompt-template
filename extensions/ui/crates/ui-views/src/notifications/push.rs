//! The quiet lines the feed draws over its rows: where this device's push
//! notifications stand (the permission first, then the registration of its
//! token) and a mark the instance refused. Each is one muted line with at
//! most one action, never a boxed or red block: the feed stays the content.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};
use systemprompt_ui_components::typography;

use systemprompt_ui_components::locale::Locale;

use super::strings::{self, NoticeWords as W, word};
use super::{Dispatch, NotificationIntent, PushBanner, age};
use crate::governance::{ago_in, touch_height};

pub(super) struct LineAction {
    pub key: &'static str,
    pub words: &'static str,
    pub kind: ButtonKind,
    pub intent: NotificationIntent,
}

pub(super) fn quiet_line<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    (key, words): (&str, String),
    action: Option<LineAction>,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let mut line = row()
        .key(key.to_owned())
        .role("status")
        .label(words.clone())
        .live_region(LiveRegion::Polite)
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(
            typography::meta(t, size, words)
                .key(format!("{key}-words"))
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        );
    if let Some(LineAction {
        key,
        words,
        kind,
        intent,
    }) = action
    {
        line = line.child(
            ButtonProps::new(key.to_owned(), words.to_owned())
                .kind(kind)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| send(state, intent.clone()))
                .min_h(touch_height(t, size)),
        );
    }
    line
}

#[expect(clippy::unnecessary_wraps, reason = "a hook signature")]
const fn act(
    key: &'static str,
    words: &'static str,
    kind: ButtonKind,
    intent: NotificationIntent,
) -> Option<LineAction> {
    Some(LineAction {
        key,
        words,
        kind,
        intent,
    })
}

fn register(can: bool, l: Locale) -> Option<LineAction> {
    if can {
        act(
            "push-register",
            word(l, W::PushRegister),
            ButtonKind::Secondary,
            NotificationIntent::RegisterPush,
        )
    } else {
        None
    }
}

// Why: the banner's key names its state, so a test and the tour find the
// state they expect by key alone.
fn parts(banner: &PushBanner, l: Locale) -> (&'static str, String, Option<LineAction>) {
    let say = |key: W| word(l, key).to_owned();
    match banner {
        PushBanner::Ask => (
            "push-ask",
            say(W::PushAsk),
            act(
                "push-allow",
                word(l, W::PushAllow),
                ButtonKind::Primary,
                NotificationIntent::AllowPush,
            ),
        ),
        PushBanner::Denied => (
            "push-denied",
            say(W::PushDenied),
            act(
                "push-settings",
                word(l, W::PushSettings),
                ButtonKind::Secondary,
                NotificationIntent::OpenPushSettings,
            ),
        ),
        PushBanner::Unavailable => ("push-unavailable", say(W::PushUnavailable), None),
        PushBanner::Ready => ("push-ready", say(W::PushReady), register(true, l)),
        PushBanner::Registering => ("push-registering", say(W::PushRegistering), None),
        PushBanner::Registered { provider, ago } => (
            "push-registered",
            strings::push_registered(l, provider, &ago_in(l, age(*ago))),
            act(
                "push-revoke",
                word(l, W::PushRevoke),
                ButtonKind::Ghost,
                NotificationIntent::RevokePush,
            ),
        ),
        PushBanner::Revoked { can_register } => (
            "push-revoked",
            say(W::PushRevoked),
            register(*can_register, l),
        ),
        PushBanner::Failed {
            cause,
            can_register,
        } => (
            "push-failed",
            strings::with_cause(l, W::PushFailed, cause),
            register(*can_register, l),
        ),
        PushBanner::Refused => ("push-refused", say(W::PushRefused), register(true, l)),
    }
}

pub(super) fn push_banner<S: 'static>(
    t: &Tokens,
    banner: &PushBanner,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let (key, words, action) = parts(banner, l);
    quiet_line(t, size, (key, words), action, send)
}

pub(super) fn action_failed<S: 'static>(
    t: &Tokens,
    cause: &str,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    quiet_line(
        t,
        size,
        (
            "inbox-action-failed",
            strings::with_cause(l, W::ActionFailed, cause),
        ),
        act(
            "inbox-retry-mark",
            word(l, W::Retry),
            ButtonKind::Secondary,
            NotificationIntent::RetryMark,
        ),
        send,
    )
}
