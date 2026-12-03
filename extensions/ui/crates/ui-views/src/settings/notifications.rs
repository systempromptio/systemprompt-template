//! The notifications page: the device's one switch for what reaches it
//! while the app is not in front, in a card like every other page; a host
//! that takes no notifications shows the page's designed empty state in
//! its place: a glyph, what is missing and why.

use systemprompt_ui_components::glyphs as kit_glyphs;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::SettingsExtras;
use super::layout::card;
use super::strings::Words;

pub const PUSH_KEY: &str = "push-notifications";

pub(super) fn notifications<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let l = extras.locale;
    let Some(n) = extras.notifications.as_ref() else {
        let empty = Empty::new(
            "notifications-none",
            Words::NoPushTitle.text(l),
            Words::NoPush.text(l),
        )
        .glyph(&kit_glyphs::INBOX)
        .build(t, size);
        return card(t, "notifications", None, vec![empty]);
    };
    let (on, set) = (n.on, n.set);
    let row = SwitchProps::new(PUSH_KEY, Words::Push.text(l), on)
        .description(Words::PushAbout.text(l))
        .row(t, size, move |st: &mut S| set(st, !on));
    card(t, "notifications", None, vec![row])
}
