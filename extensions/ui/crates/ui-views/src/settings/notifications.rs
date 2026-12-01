//! The notifications page: the device's one switch for what reaches it
//! while the app is not in front, in a card like every other page; a host
//! that takes no notifications says so in its place.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::layout::card;
use super::{SettingsExtras, strings};
use crate::governance::muted_line;

pub const PUSH_KEY: &str = "push-notifications";

pub(super) fn notifications<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let row = extras.notifications.as_ref().map_or_else(
        || muted_line(t, "notifications-none", strings::NO_PUSH, size),
        |n| {
            let (on, set) = (n.on, n.set);
            SwitchProps::new(PUSH_KEY, strings::PUSH.0, on)
                .description(strings::PUSH.1)
                .view(t, move |st: &mut S| set(st, !on))
        },
    );
    card(t, "notifications", None, vec![row])
}
