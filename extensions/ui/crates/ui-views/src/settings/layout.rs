//! The shape every settings page has on every host, desktop and phone: a
//! header with the page's title and one line on what it holds, then the
//! page scaffold's section cards, each a raised surface holding one group's
//! rows parted by hairlines, and each row keeping its own anatomy (a fact's
//! name and value, a choice, a switch with its words).

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::SettingsSection;
use super::push::heading;
use crate::governance::touch_height;
use super::strings::look;

pub(super) use systemprompt_ui_components::page::divided;

pub(crate) const DESCRIPTION_KEY: &str = "settings-description";

pub(super) fn header(
    t: &Tokens,
    (section, l): (SettingsSection, Locale),
    size: SizeClass,
    focusable: bool,
) -> El {
    col()
        .key("settings-header")
        .w_full()
        .gap(t.layout.space.xxs)
        .child(heading(t, (section, l), size, focusable))
        .child(
            typography::meta(t, size, look::about_section(l, section))
                .key(DESCRIPTION_KEY)
                .w_full()
                .wrap(),
        )
}

pub(super) fn card(t: &Tokens, key: &str, title: Option<&str>, rows: Vec<El>) -> El {
    page::section_card(t, key, (title, None), rows)
}

// Why: a pointer row sits in the 32-36pt band; a phone keeps its touch
// height.
pub(super) fn row_height(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        touch_height(t, size)
    } else {
        size.row_height(t)
    }
}
