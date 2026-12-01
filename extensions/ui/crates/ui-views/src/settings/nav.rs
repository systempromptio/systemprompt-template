//! The two ways settings lists its sections. At Compact a list of rows,
//! each opening its section as a page at once. At Regular and Wide a row of
//! tabs under the page title in the main column, so the sidebar stays the one
//! column of navigation and settings reads as one page with its sections. The
//! shortcuts section is not offered at Compact: a phone has no keyboard.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Tx, col, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::page::{SECTION_HEADING, row_key};
use super::{SettingsHost, SettingsIntent, SettingsOffers, SettingsSection, strings};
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

pub(super) fn tabs<S: 'static>(
    t: &Tokens,
    current: SettingsSection,
    offers: &SettingsOffers<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let send = host.send;
    row()
        .key("settings-sections")
        .role("tablist")
        .label(strings::SECTIONS)
        .w_full()
        .gap(t.layout.space.xs)
        .focus_group()
        .children(offered_in(offers, size).into_iter().map(|section| {
            let selected = section == current;
            Chip::new(row_key(section), strings::tab(section))
                .selected(selected)
                .size_class(size)
                .on_press(move |st: &mut S| send(st, SettingsIntent::OpenSection(section)))
                .build(t)
                .role("tab")
                .label(strings::section(section))
                .focus_selected(selected)
        }))
}
