//! The Home page's narrow column: the project card, the destinations card
//! while the sidebar is closed, and the instance under its own heading in a
//! card of its own, so it reads as a section and not a stray row.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::section_card;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::strings::HomeWords;
use super::{HomeParts, heading};
use crate::frame::{
    AccountMenu, Dispatch, FrameIntent, SizeClass, account, account_with_menu, badge,
    destination_row, row_height, tip,
};

fn places<S: 'static>(
    t: &Tokens,
    parts: &HomeParts<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    if parts.destinations.is_empty() {
        return None;
    }
    let s = &t.layout.space;
    let locale = parts.status.locale;
    let list = col()
        .key("destinations")
        .role("list")
        .label(HomeWords::GoTo.text(locale))
        .w_full()
        .focus_group()
        .children(
            parts
                .destinations
                .iter()
                .map(|d| destination_row(t, d, size, send, locale)),
        );
    let places = col()
        .key("home-places")
        .w_full()
        .gap(s.sm)
        .child(heading(
            t,
            "home-places-label",
            HomeWords::GoTo.text(locale),
            size,
        ))
        .child(section_card(
            t,
            "home-places-card",
            (None, None),
            vec![list],
        ));
    Some(places)
}

pub(super) fn side<S: 'static>(
    t: &Tokens,
    parts: &HomeParts<'_, S>,
    menu: Option<AccountMenu<S>>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let locale = parts.status.locale;
    let project = section_card(
        t,
        "home-project-card",
        (None, None),
        vec![project_row(t, parts.project, (size, send), locale)],
    );
    let places = places(t, parts, size, send);
    let account = parts.signed_in.then(|| {
        menu.map_or_else(
            || account(t, size, &parts.status, send),
            |menu| account_with_menu(t, &parts.status, menu, (size, send), layer),
        )
    });
    col()
        .key("home-projects")
        .gap(s.lg)
        .child(
            col()
                .key("home-project-section")
                .w_full()
                .gap(s.sm)
                .child(heading(
                    t,
                    "home-projects-label",
                    HomeWords::Projects.text(locale),
                    size,
                ))
                .child(project),
        )
        .children(places)
        .children(account.map(|a| {
            col()
                .key("home-instance")
                .w_full()
                .gap(s.sm)
                .child(heading(
                    t,
                    "home-instance-label",
                    HomeWords::Instance.text(locale),
                    size,
                ))
                .child(section_card(
                    t,
                    "home-instance-card",
                    (None, None),
                    vec![col().key("account-slot").w_full().child(a)],
                ))
        }))
}

// Why: the project's letter and name, with Open a folder beside them.
fn project_row<S: 'static>(
    t: &Tokens,
    project: Option<&str>,
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let name = project.unwrap_or_else(|| HomeWords::NoProject.text(locale));
    let add = IconButtonProps::new(
        "add-project",
        &glyphs::FOLDER_PLUS,
        HomeWords::AddProject.text(locale),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::OpenProjectSwitcher);
    });
    row()
        .key("home-project")
        .w_full()
        .min_h(row_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(badge(t, project, size))
        .child(
            text(name)
                .key("home-project-name")
                .font(TextRole::BodyStrong.style(t, size))
                .color(if project.is_some() {
                    k.c.text_base
                } else {
                    k.c.text_muted
                })
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate(),
        )
        .child(tip(
            add,
            HomeWords::AddProject.text(locale),
            &FrameIntent::OpenProjectSwitcher,
        ))
}
