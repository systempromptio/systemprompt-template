//! The settings page's layout. Settings replaces the conversation in the
//! main area. At Regular and Wide it is one centred column: the page title,
//! the sections as a row of tabs, then the open section under its title, so
//! the sidebar stays the only column of navigation. At Compact the list is
//! a page of its own and a section is pushed over it from the trailing edge;
//! the row's title and the pushed page's header title share one matched id,
//! so the title flies between them each way, and a swipe from the leading
//! edge goes back. A push moves focus to the section's heading; going back
//! returns it to the row the person came from.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Transition, col};
use systemprompt_ui_components::typography;

use super::nav::{list, offered, tabs};
use super::push::{heading, pushed};
use super::{
    SettingsHost, SettingsIntent, SettingsModel, SettingsSection, about, account, appearance,
    rules, shortcuts, strings,
};
use crate::governance::{
    ASK_ACCESS, Failure, GovernanceIntent, PageLoad, failed, refused, skeleton_rows, touch_height,
};
use crate::transcript::RowRef;

pub const SETTINGS_KEY: &str = "settings";
pub const SECTION_HEADING: &str = "settings-heading";

const SKELETON_ROWS: usize = 5;

#[must_use]
pub fn section_match(section: SettingsSection) -> String {
    format!("settings-title/{}", section.id())
}

pub(super) fn row_key(section: SettingsSection) -> String {
    format!("section-{}", section.id())
}

pub(super) fn body<S: 'static>(
    t: &Tokens,
    section: SettingsSection,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let send = host.send;
    let governance = host.governance;
    let content = || match section {
        SettingsSection::Account => account::account(t, model, size, host),
        SettingsSection::Models => account::models(t, model, size, host),
        SettingsSection::Permissions => rules::rules(t, model, size, host),
        SettingsSection::Appearance => appearance::appearance(t, model, size, host),
        SettingsSection::Shortcuts => shortcuts::shortcuts(t, model, size, host),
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
        PageLoad::Offline | PageLoad::Ready => content(),
    }
}

// Why: the section the page shows: the one asked for when this size offers
// it, else the first.
fn open_section(model: &SettingsModel<'_>, size: SizeClass) -> Option<SettingsSection> {
    model.section.filter(|s| offered(size).contains(s))
}

pub fn settings<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let root = col()
        .key(SETTINGS_KEY)
        .fill(t.kit.c.layer_01)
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
        // Why: the list leaves the tree while a section is pushed, so only
        // the page takes focus and reading order, and the row's title, as
        // it leaves, hands its matched id to the page header. It fades on
        // the overlay token under the page sliding over it.
        let spring = t.motion.overlay;
        let open = open_section(model, size);
        let list = open.is_none().then(|| {
            col()
                .key("settings-list")
                .w_full()
                .px(s.md)
                .py(s.md)
                .gap(s.md)
                .transition(Transition::opacity())
                .token_motion(spring)
                .transition_motion(spring, spring)
                .child(title())
                .child(list(t, model, host))
        });
        let page = open.map(|section| {
            pushed(t, section, model, host).pin(
                Some(s.none),
                Some(s.none),
                Some(s.none),
                Some(s.none),
            )
        });
        return root.children(list).children(page);
    }
    let section = open_section(model, size).unwrap_or(SettingsSection::Account);
    let panel = col()
        .key("settings-section")
        .role("tabpanel")
        .label(strings::section(section))
        .w_full()
        .gap(s.md)
        .child(heading(t, section, size, false))
        .child(body(t, section, model, size, host));
    root.py(s.lg).child(crate::look::column(
        "settings-column",
        col()
            .w_full()
            .gap(s.lg)
            .child(title())
            .child(tabs(t, section, size, host))
            .child(panel),
    ))
}
