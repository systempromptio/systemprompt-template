//! The settings page's layout. Settings replaces the conversation in the
//! main area. At Regular and Wide it is one centred column holding the open
//! section under its title, on the window's material; the sections are the
//! header's centre layer (`nav::layer_tabs`), so the sidebar stays the only
//! column of navigation. At Compact the list is a page of
//! its own and a section replaces it at once; a swipe from the leading edge
//! goes back. Opening a section moves focus to its heading; going back
//! returns it to the row the person came from.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::nav::{list, offered_in};
use super::push::{heading, pushed};
use super::{
    SettingsExtras, SettingsHost, SettingsIntent, SettingsModel, SettingsSection, about, account,
    agents, appearance, rules, servers, shortcuts, strings, updates,
};
use crate::governance::{
    ASK_ACCESS, Failure, GovernanceIntent, PageLoad, failed, refused, skeleton_rows, stale_line,
    touch_height,
};
use crate::transcript::RowRef;

pub const SETTINGS_KEY: &str = "settings";
pub const SECTION_HEADING: &str = "settings-heading";

const SKELETON_ROWS: usize = 5;

pub(super) fn row_key(section: SettingsSection) -> String {
    format!("section-{}", section.id())
}

pub(super) fn body<S: 'static>(
    t: &Tokens,
    section: SettingsSection,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let send = host.send;
    let governance = host.governance;
    let content = || match section {
        SettingsSection::Account => account::account(t, model, size, host),
        SettingsSection::Models => account::models(t, model, size, host),
        SettingsSection::Agents => agents::agents(t, model, size, host),
        SettingsSection::Servers => servers::servers(t, model, size),
        SettingsSection::Permissions => rules::rules(t, model, size, host),
        SettingsSection::Appearance => appearance::appearance_with(t, model, size, host, extras),
        SettingsSection::Shortcuts => shortcuts::shortcuts(t, model, size, host),
        SettingsSection::Updates => updates::updates(t, size, extras),
        SettingsSection::About => about::about(t, model, size, host),
    };
    match &model.load {
        PageLoad::Loading => skeleton_rows(
            t,
            "settings-loading",
            SKELETON_ROWS,
            touch_height(t, size),
            t.kit.c.layer_01,
        ),
        PageLoad::Failed { cause } => {
            let retry = ButtonProps::new("settings-retry", strings::RETRY)
                .kind(ButtonKind::Secondary)
                .view(t, move |st: &mut S| send(st, SettingsIntent::RetryLoad))
                .min_h(touch_height(t, size));
            failed(
                t,
                &Failure {
                    key: "settings-failed",
                    title: strings::UNAVAILABLE,
                    cause,
                },
                size,
                retry,
            )
        },
        PageLoad::Refused(refusal) => {
            let id = RowRef(format!(
                "{}:{}",
                refusal.rule.permission, refusal.rule.pattern
            ));
            let button = ButtonProps::new("settings-ask", ASK_ACCESS)
                .kind(ButtonKind::Secondary)
                .view(t, move |st: &mut S| {
                    governance(st, GovernanceIntent::AskForAccess(id.clone()))
                })
                .min_h(touch_height(t, size));
            refused(t, "settings-refused", refusal, size, button)
        },
        PageLoad::Offline | PageLoad::Ready | PageLoad::Empty => content(),
        PageLoad::Stale { since, cause } => col()
            .key("settings-stale-page")
            .w_full()
            .gap(t.layout.space.sm)
            .child(stale_line(t, "settings-stale", *since, cause, size))
            .child(content()),
    }
}

// Why: the section the page shows: the one asked for when the host and this
// size offer it, else none.
fn open_section(model: &SettingsModel<'_>, size: SizeClass) -> Option<SettingsSection> {
    model
        .section
        .filter(|s| offered_in(&model.offers, size).contains(s))
}

pub fn settings<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    settings_with(t, model, size, host, &SettingsExtras::default())
}

// Why: the page with what a host adds to it: its preferences draw the
// Appearance groups; with none the page is as `settings` draws it.
pub fn settings_with<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let s = &t.layout.space;
    let root = col()
        .key(SETTINGS_KEY)
        .role("main")
        .label(strings::SETTINGS)
        .w_full()
        .h_full();
    let title = || {
        typography::page_title(t, size, strings::SETTINGS)
            .key("settings-title")
            .role("heading")
            .level(1)
            .label(strings::SETTINGS)
    };
    if size.is_compact() {
        // Why: a compact page has no header layer and covers the
        // conversation, so it keeps its own ground.
        let root = root.fill(t.kit.c.layer_01);
        // Why: the list leaves the tree while a section is open, so only
        // the page takes focus and reading order.
        let open = open_section(model, size);
        let list = open.is_none().then(|| {
            col()
                .key("settings-list")
                .w_full()
                .px(s.md)
                .py(s.md)
                .gap(s.md)
                .child(title())
                .child(list(t, &model.offers, host))
        });
        let page = open.map(|section| {
            pushed(t, section, model, host, extras).pin(
                Some(s.none),
                Some(s.none),
                Some(s.none),
                Some(s.none),
            )
        });
        return root.children(list).children(page);
    }
    let section = open_section(model, size)
        .or_else(|| offered_in(&model.offers, size).first().copied())
        .unwrap_or(SettingsSection::Account);
    let panel = col()
        .key("settings-section")
        .role("tabpanel")
        .label(strings::section(section))
        .w_full()
        .gap(s.md)
        .child(heading(t, section, size, false))
        .child(body(t, section, model, size, host, extras));
    root.py(s.lg)
        .child(crate::look::column("settings-column", panel))
}
