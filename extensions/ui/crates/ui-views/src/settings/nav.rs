//! The two ways settings lists its sections. At Compact a list of rows in
//! the page, each opening its section as a page at once. At Regular and
//! Wide the sections are tabs in the header's centre layer, over the page,
//! so the page holds only the open section and the sidebar stays the one
//! column of navigation. The shortcuts section is not offered at Compact: a
//! phone has no keyboard.

use systemprompt_ui_components::glyphs as own_glyphs;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, Tx, col, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::page::{SECTION_HEADING, row_key};
use super::{SettingsHost, SettingsIntent, SettingsOffers, SettingsSection, strings};
use crate::frame::{LayerTab, SETTINGS_LAYER};
use crate::governance::touch_height;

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

fn list_row<S: 'static>(t: &Tokens, section: SettingsSection, host: SettingsHost<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let size = SizeClass::Compact;
    let send = host.send;
    let title = typography::body(t, size, strings::section(section))
        .key(format!("{}-title", row_key(section)))
        .grow(1.0)
        .truncate()
        .a11y_hidden();
    let item = row()
        .key(row_key(section))
        .role("link")
        .label(strings::section(section))
        .focusable(true)
        .w_full()
        .min_h(touch_height(t, size))
        .px(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press_tx(move |st: &mut S, tx: &mut Tx| {
            send(st, SettingsIntent::OpenSection(section));
            tx.focus_when_shown(SECTION_HEADING, true);
        })
        .child(title)
        .child(
            icon(&glyphs::CARET_RIGHT, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    k.interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

pub(super) fn list<S: 'static>(
    t: &Tokens,
    offers: &SettingsOffers<'_>,
    host: SettingsHost<S>,
) -> El {
    col()
        .key("settings-sections")
        .role("list")
        .label(strings::SECTIONS)
        .w_full()
        .gap(t.layout.space.xxs)
        .focus_group()
        .children(
            offered_in(offers, SizeClass::Compact)
                .into_iter()
                .map(|section| list_row(t, section, host)),
        )
}

// Why: nine sections share the centre zone with the project chip, so a tab
// that is not selected draws its glyph alone and every section fits in one
// row at 1000 pt; the glyph is what the section holds.
fn tab_glyph(section: SettingsSection) -> &'static Icon {
    match section {
        SettingsSection::Account => &glyphs::LOCK,
        SettingsSection::Models => &glyphs::SPARKLE,
        SettingsSection::Agents => &own_glyphs::AGENT,
        SettingsSection::Servers => &own_glyphs::INSTANCE,
        SettingsSection::Permissions => &own_glyphs::SHIELD_CHECK,
        SettingsSection::Appearance => &glyphs::EYE,
        SettingsSection::Shortcuts => &glyphs::KEYBOARD,
        SettingsSection::Updates => &own_glyphs::UPDATE,
        SettingsSection::About => &glyphs::FILE_TEXT,
    }
}

// Why: the sections as the header's centre layer at Regular and Wide, the
// one shown selected: the one asked for when offered, else the first, as
// the page picks it.
#[must_use]
pub fn layer_tabs(
    current: Option<SettingsSection>,
    offers: &SettingsOffers<'_>,
    size: SizeClass,
) -> Vec<LayerTab> {
    let offered = offered_in(offers, size);
    let shown = current
        .filter(|s| offered.contains(s))
        .or_else(|| offered.first().copied());
    offered
        .into_iter()
        .map(|section| {
            LayerTab::new(
                format!("{SETTINGS_LAYER}{}", section.id()),
                strings::tab(section),
            )
            .glyph(tab_glyph(section))
            .selected(Some(section) == shown)
        })
        .collect()
}
