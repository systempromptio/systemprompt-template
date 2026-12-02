//! The inbox's line about notifications on this phone: ask for them, the
//! way to the system's settings once refused, the registration in flight
//! or done, and a failed one with a retry.

use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::theme::rune::El;

use super::super::Ctx;
use crate::model::PushLine;
use crate::state::PhoneState;

pub(super) fn line(c: &Ctx<'_>, line: &PushLine) -> El {
    let t = c.t;
    match line {
        PushLine::Ask => Callout::new(
            "push-ask",
            CalloutTone::Info,
            "Get notified on this phone",
            "Results, mentions and requests for you can reach this phone while the app is closed.",
        )
        .size_class(c.size)
        .action("Turn on notifications", PhoneState::request_push_permission)
        .build(t),
        PushLine::Denied => Callout::new(
            "push-denied",
            CalloutTone::Warning,
            "Notifications are off for this app",
            "Nothing reaches this phone while the app is closed.",
        )
        .next_step("Turn them on in the phone's settings.")
        .size_class(c.size)
        .action("Open settings", PhoneState::open_notification_settings)
        .build(t),
        PushLine::Registering => InlineNotice::new(
            "push-registering",
            "Turning on notifications for this phone.",
        )
        .size_class(c.size)
        .build(t)
        .busy(true),
        PushLine::Registered => {
            InlineNotice::new("push-registered", "Notifications reach this phone.")
                .size_class(c.size)
                .build(t)
        },
        PushLine::Failed { cause } => Callout::new(
            "push-failed",
            CalloutTone::Danger,
            "Notifications could not be turned on",
            cause.clone(),
        )
        .size_class(c.size)
        .action("Try again", |s: &mut PhoneState| {
            s.platform().request_push_token();
        })
        .build(t),
    }
}
