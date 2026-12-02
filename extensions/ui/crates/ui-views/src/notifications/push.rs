//! The quiet lines the feed draws over its rows: where this device's push
//! notifications stand (the permission first, then the registration of its
//! token) and a mark the instance refused. Each is one muted line with at
//! most one action, never a boxed or red block: the feed stays the content.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};
use systemprompt_ui_components::typography;

use super::{Dispatch, NotificationIntent, PushBanner, strings};
use crate::governance::{ago_words, touch_height};

pub(super) struct LineAction {
    pub key: &'static str,
    pub words: &'static str,
    pub kind: ButtonKind,
    pub intent: NotificationIntent,
}

#[expect(clippy::too_many_arguments, reason = "view parameters, to bundle")]
pub(super) fn quiet_line<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    key: &str,
    words: String,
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

const fn register(can: bool) -> Option<LineAction> {
    if can {
        act(
            "push-register",
            strings::PUSH_REGISTER,
            ButtonKind::Secondary,
            NotificationIntent::RegisterPush,
        )
    } else {
        None
    }
}

// Why: the banner's key names its state, so a test and the tour find the
// state they expect by key alone.
fn parts(banner: &PushBanner) -> (&'static str, String, Option<LineAction>) {
    match banner {
        PushBanner::Ask => (
            "push-ask",
            strings::PUSH_ASK.to_owned(),
            act(
                "push-allow",
                strings::PUSH_ALLOW,
                ButtonKind::Primary,
                NotificationIntent::AllowPush,
            ),
        ),
        PushBanner::Denied => (
            "push-denied",
            strings::PUSH_DENIED.to_owned(),
            act(
                "push-settings",
                strings::PUSH_SETTINGS,
                ButtonKind::Secondary,
                NotificationIntent::OpenPushSettings,
            ),
        ),
        PushBanner::Unavailable => (
            "push-unavailable",
            strings::PUSH_UNAVAILABLE.to_owned(),
            None,
        ),
        PushBanner::Ready => ("push-ready", strings::PUSH_READY.to_owned(), register(true)),
        PushBanner::Registering => (
            "push-registering",
            strings::PUSH_REGISTERING.to_owned(),
            None,
        ),
        PushBanner::Registered { provider, ago } => (
            "push-registered",
            strings::push_registered(provider, &ago_words(*ago)),
            act(
                "push-revoke",
                strings::PUSH_REVOKE,
                ButtonKind::Ghost,
                NotificationIntent::RevokePush,
            ),
        ),
        PushBanner::Revoked { can_register } => (
            "push-revoked",
            strings::PUSH_REVOKED.to_owned(),
            register(*can_register),
        ),
        PushBanner::Failed {
            cause,
            can_register,
        } => (
            "push-failed",
            format!("{} {cause}", strings::PUSH_FAILED),
            register(*can_register),
        ),
        PushBanner::Refused => (
            "push-refused",
            strings::PUSH_REFUSED.to_owned(),
            register(true),
        ),
    }
}

pub(super) fn push_banner<S: 'static>(
    t: &Tokens,
    banner: &PushBanner,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let (key, words, action) = parts(banner);
    quiet_line(t, size, key, words, action, send)
}

pub(super) fn action_failed<S: 'static>(
    t: &Tokens,
    cause: &str,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    quiet_line(
        t,
        size,
        "inbox-action-failed",
        strings::action_failed(cause),
        act(
            "inbox-retry-mark",
            strings::RETRY,
            ButtonKind::Secondary,
            NotificationIntent::RetryMark,
        ),
        send,
    )
}
