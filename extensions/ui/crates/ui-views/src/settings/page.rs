//! The settings page's layout. At Regular and Wide the section list sits
//! beside the open section. At Compact the list is a page of its own and a
//! section is pushed over it from the trailing edge; the row's title and the
//! pushed page's header title share one matched id, so the title flies
//! between them each way, and a swipe from the leading edge goes back. A
//! push moves focus to the section's heading; going back returns it to the
//! row the person came from.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Transition, Tx, col, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::push::{heading, pushed};
use super::{
    SettingsHost, SettingsIntent, SettingsModel, SettingsSection, about, account, appearance,
    rules, shortcuts, strings,
};
use crate::governance::{
    ASK_ACCESS, GovernanceIntent, PageLoad, failed, offline, refused, skeleton_rows, touch_height,
};
use crate::signin::flight;
use crate::transcript::{RowRef, reading_column};

pub const SETTINGS_KEY: &str = "settings";
pub const SECTION_HEADING: &str = "settings-heading";

// Why: the section list's width in the theme's tall rows, the sidebar's own
// measure less one, so the two columns read as one family.
const NAV_WIDTH_IN_ROWS: f32 = 6.0;
const SKELETON_ROWS: usize = 5;

#[must_use]
pub fn section_match(section: SettingsSection) -> String {
    format!("settings-title/{}", section.id())
}

pub(super) fn row_key(section: SettingsSection) -> String {
    format!("section-{}", section.id())
}

fn nav_row<S: 'static>(
    t: &Tokens,
    section: SettingsSection,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let selected = model.section == Some(section);
    let send = host.send;
    let mut title = text(strings::section(section))
        .key(format!("{}-title", row_key(section)))
        .font(k.ty.ui)
        .color(k.c.text_base)
        .grow(1.0)
        .truncate()
        .a11y_hidden();
    // Why: one element holds a section's matched id at a time: the row's
    // title while the section is not pushed, the header's while it is.
    if size.is_compact() && !selected {
        title = title
            .matched(section_match(section))
            .matched_motion(flight(t));
    }
    let mut item = row()
        .key(row_key(section))
        .role(if size.is_compact() { "link" } else { "tab" })
        .label(strings::section(section))
        .focusable(true)
        .focus_selected(selected && !size.is_compact())
        .w_full()
        .min_h(touch_height(t, size))
        .px(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(k.radius.md)
        .hover_fill(k.c.hover)
        .on_press_tx(move |st: &mut S, tx: &mut Tx| {
            send(st, SettingsIntent::OpenSection(section));
            tx.animated();
            tx.focus_when_shown(SECTION_HEADING, true);
        })
        .child(title);
    if selected && !size.is_compact() {
        item = item.fill(t.colors.accent_subtle);
    }
    if size.is_compact() {
        item = item.child(
            systemprompt_ui_components::theme::rune::icon(&glyphs::CARET_RIGHT, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    }
    k.interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

fn nav<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    col()
        .key("settings-sections")
        .role(if size.is_compact() { "list" } else { "tablist" })
        .label(strings::SECTIONS)
        .w_full()
        .gap(t.layout.space.xxs)
        .focus_group()
        .children(
            SettingsSection::ALL
                .into_iter()
                .map(|section| nav_row(t, section, model, size, host)),
        )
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
    let retry = || {
        ButtonProps::new("settings-retry", strings::RETRY)
            .kind(ButtonKind::Primary)
            .view(t, move |st: &mut S| send(st, SettingsIntent::RetryLoad))
            .min_h(touch_height(t, size))
    };
    let content = || match section {
        SettingsSection::Account => account::account(t, model, size, host),
        SettingsSection::Models => account::models(t, model, size, host),
        SettingsSection::Permissions => rules::rules(t, model, size, host),
        SettingsSection::Appearance => appearance::appearance(t, model, size, host),
        SettingsSection::Shortcuts => shortcuts::shortcuts(t, model, size, host),
        SettingsSection::About => about::about(t, model, size, host),
    };
    match &model.load {
        PageLoad::Loading => {
            skeleton_rows(t, "settings-loading", SKELETON_ROWS, touch_height(t, size))
        },
        PageLoad::Failed { cause } => {
            failed(t, "settings-failed", strings::UNAVAILABLE, cause, retry())
        },
        PageLoad::Refused(refusal) => {
            let ask = governance;
            let id = RowRef(format!(
                "{}:{}",
                refusal.rule.permission, refusal.rule.pattern
            ));
            let button = ButtonProps::new("settings-ask", ASK_ACCESS)
                .kind(ButtonKind::Primary)
                .view(t, move |st: &mut S| {
                    ask(st, GovernanceIntent::AskForAccess(id.clone()))
                })
                .min_h(touch_height(t, size));
            refused(t, "settings-refused", refusal, button)
        },
        PageLoad::Offline => col()
            .w_full()
            .gap(t.layout.space.md)
            .child(offline(t, "settings-offline"))
            .child(content()),
        PageLoad::Ready => content(),
    }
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
    if size.is_compact() {
        // Why: the list leaves the tree while a section is pushed, so only
        // the page takes focus and reading order, and the row's title, as
        // it leaves, hands its matched id to the page header. It fades on
        // the overlay token under the page sliding over it.
        let spring = t.motion.overlay;
        let list = model.section.is_none().then(|| {
            col()
                .key("settings-list")
                .w_full()
                .px(s.md)
                .py(s.md)
                .gap(s.md)
                .transition(Transition::opacity())
                .token_motion(spring)
                .transition_motion(spring, spring)
                .child(
                    text(strings::SETTINGS)
                        .key("settings-title")
                        .role("heading")
                        .level(1)
                        .label(strings::SETTINGS)
                        .font(t.headings.heading)
                        .color(t.kit.c.text_base),
                )
                .child(nav(t, model, size, host))
        });
        let page = model.section.map(|section| {
            pushed(t, section, model, host).pin(
                Some(s.none),
                Some(s.none),
                Some(s.none),
                Some(s.none),
            )
        });
        return root.children(list).children(page);
    }
    let section = model.section.unwrap_or(SettingsSection::Account);
    let side = col()
        .key("settings-nav")
        .w(t.layout.row_tall * NAV_WIDTH_IN_ROWS)
        .h_full()
        .px(s.sm)
        .py(s.lg)
        .gap(s.md)
        .border_sides([s.none, hairline(t), s.none, s.none], t.kit.c.border_muted)
        .child(
            text(strings::SETTINGS)
                .key("settings-title")
                .font(t.kit.ty.ui_medium)
                .color(t.kit.c.text_muted)
                .a11y_hidden(),
        )
        .child(nav(t, model, size, host));
    let main = col()
        .key("settings-section")
        .role("tabpanel")
        .label(strings::section(section))
        .grow(1.0)
        .h_full()
        .py(s.lg)
        .child(reading_column(
            t,
            size,
            "settings-column",
            col()
                .w_full()
                .gap(s.lg)
                .child(heading(t, section, false))
                .child(body(t, section, model, size, host)),
        ));
    root.child(
        row()
            .key("settings-panes")
            .w_full()
            .h_full()
            .child(side)
            .child(main),
    )
}
