//! The account section's row saying the app acts as the person in the
//! Drive, and until when: the person's own session, which renews itself and
//! asks to be renewed once it ends within a day.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipSize, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::layout::card;
use super::strings::{self, Words};
use super::{SettingsHost, SettingsIntent};
use crate::governance::touch_height;

/// The person's own session as the Settings row says it.
///
/// `person` is who the app acts as, `until` the end already written in
/// the app's language, `soon` once it ends within a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActingAs {
    pub person: String,
    pub until: String,
    pub renewing: bool,
    pub soon: bool,
}

// Why: once the session ends within a day the row offers Renew now, the
// expiry dialog's own renewal; while it renews, Cancel stops it.
fn control<S: 'static>(
    t: &Tokens,
    (a, l): (&ActingAs, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> Option<El> {
    let send = host.send;
    let (key, word, kind, intent) = if a.renewing {
        (
            "acting-cancel",
            Words::ActingCancel,
            ButtonKind::Ghost,
            SettingsIntent::CancelRenew,
        )
    } else if a.soon {
        (
            "acting-renew",
            Words::ActingRenew,
            ButtonKind::Secondary,
            SettingsIntent::RenewSession,
        )
    } else {
        return None;
    };
    let button = ButtonProps::new(key, word.text(l))
        .kind(kind)
        .view(t, move |st: &mut S| send(st, intent.clone()))
        .min_h(touch_height(t, size));
    Some(button)
}

pub(super) fn acting<S: 'static>(
    t: &Tokens,
    (a, l): (&ActingAs, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let said = strings::acting(l, a);
    let badge = if a.renewing {
        Chip::new("acting-badge", Words::ActingRenewing.text(l)).tone(ChipTone::Neutral)
    } else {
        Chip::new("acting-badge", Words::ActingBadgeOn.text(l)).tone(ChipTone::AccentSubtle)
    };
    let line = row()
        .key("acting-line")
        .w_full()
        .gap(s.md)
        .center_y()
        .child(
            typography::meta(t, size, said.clone())
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
        .child(badge.size(ChipSize::Sm).build(t))
        .children(control(t, (a, l), size, host));
    let body = col()
        .key("acting")
        .role("group")
        .label(said)
        .w_full()
        .child(line);
    card(t, "acting", Some(Words::ActingTitle.text(l)), vec![body])
}
