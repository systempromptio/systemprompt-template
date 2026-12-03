//! The inbox's words in English.

use super::NoticeWords;

#[must_use]
pub(super) const fn text(key: NoticeWords) -> &'static str {
    match key {
        NoticeWords::Inbox => "Inbox",
        NoticeWords::List => "Notifications",
        NoticeWords::MarkAll => "Mark all read",
        NoticeWords::More => "Show older",
        NoticeWords::Empty => "Nothing new.",
        NoticeWords::Unavailable => "Inbox unavailable",
        NoticeWords::Retry => "Try again",
        NoticeWords::Toasts => "Notifications while you work",
        NoticeWords::Open => "Open",
        NoticeWords::UnreadRow => "Unread: {{title}}",
        NoticeWords::AllRead => "All read",
        NoticeWords::UnreadOne | NoticeWords::UnreadOther => "{{count}} unread",
        NoticeWords::UnreadCappedOne | NoticeWords::UnreadCappedOther => "{{count}}+ unread",
        NoticeWords::Today => "Today",
        NoticeWords::Yesterday => "Yesterday",
        NoticeWords::PreviousWeek => "Previous 7 days",
        NoticeWords::PreviousMonth => "Previous 30 days",
        NoticeWords::Older => "Older",
        NoticeWords::Marking => "Saving",
        NoticeWords::MarkRefused => "Not saved",
        NoticeWords::ActionFailed => "That change was not saved. {{cause}}",
        NoticeWords::PushAsk => "Allow notifications to hear about approvals and finished runs.",
        NoticeWords::PushAllow => "Allow",
        NoticeWords::PushDenied => "Notifications are off for this app.",
        NoticeWords::PushSettings => "Open settings",
        NoticeWords::PushUnavailable => "This build cannot receive notifications.",
        NoticeWords::PushReady => "This phone is not registered for notifications.",
        NoticeWords::PushRegister => "Register",
        NoticeWords::PushRegistering => "Registering this phone for notifications",
        NoticeWords::PushRevoke => "Stop",
        NoticeWords::PushRevoked => "Notifications are stopped on this phone.",
        NoticeWords::PushFailed => {
            "This phone could not be registered for notifications. {{cause}}"
        },
        NoticeWords::PushRefused => "The notification token this phone gave was refused.",
        NoticeWords::PushRegistered => {
            "Registered for notifications through {{provider}} {{when}}."
        },
        NoticeWords::Opening => "Opening the notification",
        NoticeWords::OpenUnknown => "This notification is no longer on the instance.",
        NoticeWords::OpenFailed => "The notification could not be opened.",
        NoticeWords::OpenUnavailable => {
            "This notification leads to {{destination}}, which this device does not offer."
        },
        NoticeWords::BackToInbox => "Back to the inbox",
        NoticeWords::NotStated => "The instance has not said yet whether it offers this here.",
        NoticeWords::Closed => "{{destination}} unavailable",
        NoticeWords::CmdOpen => "Open the focused notification",
        NoticeWords::CmdRead => "Mark the focused notification read",
        NoticeWords::CmdAll => "Mark all notifications read",
        NoticeWords::CmdRefresh => "Refresh the inbox",
        NoticeWords::CmdMore => "Show older notifications",
        NoticeWords::CmdAsk => "Ask for access to the inbox",
        NoticeWords::CmdAllowPush => "Allow notifications on this device",
        NoticeWords::CmdOsPush => "Open the system's notification settings",
        NoticeWords::CmdRegisterPush => "Turn on push notifications",
        NoticeWords::CmdRevokePush => "Turn off push notifications",
        NoticeWords::CmdRetryMark => "Mark the notification read again",
        NoticeWords::CmdRetryOpening => "Open the notification again",
        NoticeWords::CmdOpenReference => "Open the referenced conversation",
    }
}
