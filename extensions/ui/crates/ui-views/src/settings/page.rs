//! The settings page's layout, one anatomy on every host. At Regular and
//! Wide the page's title over a sidebar of its pages, beside the open page:
//! its header (title and what it holds) and its cards, in a column of
//! reading width that scrolls on its own while the sidebar stays. At
//! Compact the sidebar's rows are a list page of their own and a page
//! replaces it at once; a swipe from the leading edge goes back. Opening a
//! page moves focus to its heading; going back returns it to its row.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{self as scaffold, Measure, Place};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::layout::header;
use super::nav::{list, offered_in, sidebar};
use super::push::pushed;
use super::strings::{Words, look};
use super::{
    SettingsExtras, SettingsHost, SettingsIntent, SettingsModel, SettingsOffers, SettingsSection,
    about, account, agents, appearance, notifications, rules, servers, shortcuts, updates,
};
use crate::governance::{
    ASK_ACCESS, Failure, GovernanceIntent, PageLoad, failed, refused, skeleton_rows, stale_line,
    touch_height,
};
use crate::transcript::RowRef;

pub const SETTINGS_KEY: &str = "settings";
pub const SECTION_HEADING: &str = "settings-heading";

const SKELETON_ROWS: usize = 5;

// Why: the sidebar holds the longest short name (Notifications) with its
// glyph and padding at the theme's body size and no more; the page beside
// it keeps the scaffold's form measure.
const NAV_WIDTH: f32 = 196.0;

pub(super) fn row_key(section: SettingsSection) -> String {
    format!("section-{}", section.id())
}

pub(super) fn body<S: 'static>(
    t: &Tokens,
    (section, model): (SettingsSection, &SettingsModel<'_>),
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let send = host.send;
    let governance = host.governance;
    let l = extras.locale;
    let content = || match section {
        SettingsSection::Account => {
            account::account(t, (model, l), size, host, extras.acting.as_ref())
        },
        SettingsSection::Models => account::models(t, (model, l), size, host),
        SettingsSection::Agents => agents::agents(t, (model, l), size, host),
        SettingsSection::Servers => servers::servers(t, (model, l), size),
        SettingsSection::Permissions => rules::rules(t, (model, l), size, host),
        SettingsSection::Appearance => appearance::appearance_with(t, model, size, host, extras),
        SettingsSection::Notifications => notifications::notifications(t, size, extras),
        SettingsSection::Shortcuts => shortcuts::shortcuts(t, (model, l), size, host),
        SettingsSection::Updates => updates::updates(t, size, extras),
        SettingsSection::About => about::about(t, (model, l), size, host),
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
            let retry = ButtonProps::new("settings-retry", Words::Retry.text(l))
                .kind(ButtonKind::Secondary)
                .view(t, move |st: &mut S| send(st, SettingsIntent::RetryLoad))
                .min_h(touch_height(t, size));
            failed(
                t,
                &Failure {
                    key: "settings-failed",
                    title: Words::Unavailable.text(l),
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
                    governance(st, GovernanceIntent::AskForAccess(id.clone()));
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

pub fn settings_list<S: 'static>(
    t: &Tokens,
    offers: &SettingsOffers<'_>,
    host: SettingsHost<S>,
) -> El {
    settings_list_in(t, offers, Locale::En, host)
}

pub fn settings_list_in<S: 'static>(
    t: &Tokens,
    offers: &SettingsOffers<'_>,
    locale: Locale,
    host: SettingsHost<S>,
) -> El {
    list(t, offers, locale, host)
}

pub fn settings_section<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let s = &t.layout.space;
    let section = open_section(model, size)
        .or_else(|| offered_in(&model.offers, size).first().copied())
        .unwrap_or(SettingsSection::Account);
    col()
        .key(format!("settings-page-{}", section.id()))
        .w_full()
        .gap(s.md)
        .child(
            typography::meta(t, size, look::about_section(extras.locale, section))
                .key(super::layout::DESCRIPTION_KEY)
                .w_full()
                .wrap(),
        )
        .child(body(t, (section, model), size, host, extras))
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
fn settings_root(l: Locale) -> El {
    col()
        .key(SETTINGS_KEY)
        .role("main")
        .label(Words::Settings.text(l))
        .w_full()
        .h_full()
}

// Why: at Compact the list page is titled like any page; beside the open
// page the nav column carries a caption-weight title so the page's own
// heading leads.
fn settings_title(t: &Tokens, size: SizeClass, l: Locale) -> El {
    let words = Words::Settings.text(l);
    if size.is_compact() {
        typography::page_title(t, size, words)
    } else {
        typography::caption(t, size, words)
    }
    .key("settings-title")
    .role("heading")
    .level(1)
    .label(Words::Settings.text(l))
}

// Why: a compact page has no header layer and covers the conversation, so
// it keeps its own ground; the list leaves the tree while a section is
// open, so only the page takes focus and reading order.
fn compact_settings<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let s = &t.layout.space;
    let l = extras.locale;
    let open = open_section(model, size);
    let list = open.is_none().then(|| {
        col()
            .key("settings-list")
            .w_full()
            .px(s.md)
            .py(s.md)
            .gap(s.md)
            .child(settings_title(t, size, l))
            .child(list(t, &model.offers, l, host))
    });
    let page = open.map(|section| {
        pushed(t, section, model, host, extras).pin(
            Some(s.none),
            Some(s.none),
            Some(s.none),
            Some(s.none),
        )
    });
    settings_root(l)
        .fill(t.kit.c.layer_01)
        .children(list)
        .children(page)
}

pub fn settings_with<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    if size.is_compact() {
        return compact_settings(t, model, size, host, extras);
    }
    let s = &t.layout.space;
    let l = extras.locale;
    let section = open_section(model, size)
        .or_else(|| offered_in(&model.offers, size).first().copied())
        .unwrap_or(SettingsSection::Account);
    let nav = col()
        .key("settings-nav")
        .w(NAV_WIDTH)
        .h_full()
        .padding(s.md)
        .gap(s.sm)
        .border_sides([s.none, hairline(t), s.none, s.none], t.kit.c.border_muted)
        .child(settings_title(t, size, l))
        .child(sidebar(t, (section, l), &model.offers, size, host));
    let panel = col()
        .key("settings-section")
        .role("tabpanel")
        .label(look::section(l, section))
        .grow(1.0)
        .min_w(s.none)
        .h_full();
    let panel = scaffold::ground(t, panel)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .key("settings-column")
                .w_full()
                .max_w(Measure::Form.width())
                .px(scaffold::gutter(t, Place::Centre, size))
                .py(scaffold::gutter(t, Place::Centre, size))
                .gap(scaffold::rhythm(t, Place::Centre, size))
                .child(header(t, (section, l), size, false))
                .child(body(t, (section, model), size, host, extras)),
        );
    settings_root(l).child(
        row()
            .key("settings-body")
            .w_full()
            .h_full()
            .child(nav)
            .child(panel),
    )
}
