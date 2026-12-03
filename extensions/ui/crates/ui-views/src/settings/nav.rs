//! The two ways settings lists its pages, one row anatomy for both: the
//! page's glyph and short name. At Regular and Wide a sidebar beside the
//! open page, the open one filled, so a page is one press away from every
//! other. At Compact the same rows in a card, each opening its page at
//! once. The shortcuts page is not offered at Compact: a phone has no
//! keyboard.

use systemprompt_ui_components::glyphs as kit_glyphs;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, Tx, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::layout::{divided, row_height};
use super::page::{SECTION_HEADING, row_key};
use super::strings::{Words, look};
use super::{SettingsHost, SettingsIntent, SettingsOffers, SettingsSection};

#[must_use]
pub fn offered(size: SizeClass) -> Vec<SettingsSection> {
    SettingsSection::ALL
        .into_iter()
        .filter(|s| !(size.is_compact() && *s == SettingsSection::Shortcuts))
        .collect()
}

#[must_use]
pub fn offered_in(offers: &SettingsOffers<'_>, size: SizeClass) -> Vec<SettingsSection> {
    offered(size)
        .into_iter()
        .filter(|s| offers.sections.contains(s))
        .collect()
}

pub(crate) const fn glyph(section: SettingsSection) -> &'static Icon {
    match section {
        SettingsSection::Account => &kit_glyphs::INSTANCE,
        SettingsSection::Models => &glyphs::SPARKLE,
        SettingsSection::Agents => &kit_glyphs::AGENT,
        SettingsSection::Servers => &kit_glyphs::TERMINAL,
        SettingsSection::Permissions => &kit_glyphs::SHIELD_CHECK,
        SettingsSection::Appearance => &kit_glyphs::MONITOR,
        SettingsSection::Notifications => &kit_glyphs::INBOX,
        SettingsSection::Shortcuts => &glyphs::KEYBOARD,
        SettingsSection::Updates => &kit_glyphs::UPDATE,
        SettingsSection::About => &glyphs::FILE_TEXT,
    }
}

// Why: one row for both lists; `current` is the open page in the sidebar
// and None in the Compact list, where a row opens its page instead.
fn page_row<S: 'static>(
    t: &Tokens,
    (section, l): (SettingsSection, Locale),
    current: Option<SettingsSection>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let send = host.send;
    let compact = current.is_none();
    let selected = current == Some(section);
    let words = if compact {
        look::section(l, section)
    } else {
        look::tab(l, section)
    };
    // Why: the app sidebar's one selection style: the shared selection
    // ground, the title in the base ink where the rest are muted and the
    // glyph in the accent ink, so it reads without colour alone.
    let ink = if selected || compact {
        k.c.text_base
    } else {
        k.c.text_muted
    };
    let title = text(words.to_owned())
        .font(TextRole::Body.style(t, size))
        .color(ink)
        .key(format!("{}-title", row_key(section)))
        .grow(1.0)
        .truncate()
        .a11y_hidden();
    let mut item = row()
        .key(row_key(section))
        .role(if compact { "link" } else { "tab" })
        .label(look::section(l, section))
        .focusable(true)
        .w_full()
        .min_h(row_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press_tx(move |st: &mut S, tx: &mut Tx| {
            send(st, SettingsIntent::OpenSection(section));
            tx.focus_when_shown(SECTION_HEADING, true);
        })
        .child(
            icon(glyph(section), t.icons.md)
                .color(if selected {
                    k.c.icon_accent
                } else {
                    k.c.icon_muted
                })
                .a11y_hidden(),
        )
        .child(title);
    if selected {
        item = item
            .fill(t.colors.interaction_selected)
            .focus_selected(true);
    }
    if compact {
        item = item.child(
            icon(&glyphs::CARET_RIGHT, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    }
    k.interactive(item)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
}

pub(super) fn list<S: 'static>(
    t: &Tokens,
    offers: &SettingsOffers<'_>,
    l: Locale,
    host: SettingsHost<S>,
) -> El {
    let size = SizeClass::Compact;
    let rows = offered_in(offers, size)
        .into_iter()
        .map(|section| page_row(t, (section, l), None, size, host))
        .collect();
    let list = col()
        .key("settings-sections")
        .role("list")
        .label(Words::Sections.text(l))
        .w_full()
        .focus_group()
        .children(divided(t, "settings-sections", rows));
    super::layout::card(t, "sections", None, vec![list])
}

pub(super) fn sidebar<S: 'static>(
    t: &Tokens,
    (current, l): (SettingsSection, Locale),
    offers: &SettingsOffers<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    col()
        .key("settings-sections")
        .role("tablist")
        .label(Words::Sections.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .focus_group()
        .children(
            offered_in(offers, size)
                .into_iter()
                .map(|section| page_row(t, (section, l), Some(current), size, host)),
        )
}
