//! The Home page a desktop window with tabs opens on its Home button: a wide
//! search field at the top, then two columns.
//!
//! The narrow one lists the project (its letter and its name, with Open a
//! folder beside it), the destinations and the account row; the wide one heads
//! the sessions with New session at its trailing edge and lists them by day.
//! Search lives here only. A row's press opens its session in a tab.

pub mod hero;
mod list;
#[cfg(test)]
mod locale_tests;
mod row;
mod strings;

use systemprompt_screens::sidebar::SidebarModel;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row, text};
use systemprompt_ui_components::typography::TextRole;

use crate::composer::INPUT_KEY;
use crate::frame::{
    AccountMenu, Destination, Dispatch, FrameIntent, SessionMenu, SizeClass, TitleBarStatus,
    account, account_with_menu, badge, destination_row, empty_line, failed_line, row_height, tip,
};
use strings::HomeWords;

const PAGE_IN_ROWS: f32 = 33.75;
const SIDE_IN_ROWS: f32 = 7.5;

systemprompt_ui_components::opaque_debug!(HomeParts<'_, S>; S);

/// What the Home page shows beside the session rows.
pub struct HomeParts<'a, S> {
    pub search: Option<El>,
    pub project: Option<&'a str>,
    pub destinations: &'a [Destination],
    pub status: TitleBarStatus<'a>,
    pub signed_in: bool,
    pub failed: Option<&'a str>,
    pub account_menu: Option<AccountMenu<S>>,
    pub session_menu: Option<SessionMenu<'a, S>>,
}

pub fn home_page<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    mut parts: HomeParts<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let locale = parts.status.locale;
    let field = parts.search.take();
    let menu = parts.account_menu.take();
    let search = row()
        .key("home-search")
        .role("search")
        .label(HomeWords::Search.text(locale))
        .w_full()
        .children(field.map(|f| col().grow(1.0).shrink().min_w(s.none).child(f)));
    let columns = row()
        .key("home-columns")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .gap(s.xl)
        .child(side(t, &parts, menu, (size, send), layer))
        .child(sessions(t, model, &parts, (size, send), layer));
    let page = col()
        .key("home-column")
        .w(t.layout.row * PAGE_IN_ROWS)
        .shrink()
        .min_w(s.none)
        .h_full()
        .pt(s.xl)
        .gap(s.lg)
        .child(search)
        .child(columns);
    row()
        .key("home-page")
        .role("region")
        .label(HomeWords::HomePage.text(locale))
        .w_full()
        .h_full()
        .px(s.lg)
        .child(el().grow(1.0))
        .child(page)
        .child(el().grow(1.0))
}

fn heading(t: &Tokens, key: &str, words: &'static str, size: SizeClass) -> El {
    text(words)
        .key(key.to_owned())
        .role("heading")
        .level(2)
        .label(words)
        .font(TextRole::Caption.style(t, size))
        .color(t.kit.c.text_muted)
        .truncate()
}

fn side<S: 'static>(
    t: &Tokens,
    parts: &HomeParts<'_, S>,
    menu: Option<AccountMenu<S>>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let locale = parts.status.locale;
    let project = project_row(t, parts.project, (size, send), locale);
    let places = (!parts.destinations.is_empty()).then(|| {
        col()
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
            )
    });
    let account = parts.signed_in.then(|| {
        menu.map_or_else(
            || account(t, size, &parts.status, send),
            |menu| account_with_menu(t, &parts.status, menu, (size, send), layer),
        )
    });
    col()
        .key("home-projects")
        .w(t.layout.row * SIDE_IN_ROWS)
        .h_full()
        .gap(s.md)
        .child(heading(
            t,
            "home-projects-label",
            HomeWords::Projects.text(locale),
            size,
        ))
        .child(project)
        .children(places)
        .child(el().grow(1.0))
        .children(account.map(|a| col().key("account-slot").w_full().pb(s.md).child(a)))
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
        .px(s.xs)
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

fn sessions<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: &HomeParts<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let locale = parts.status.locale;
    let new = ButtonProps::new("home-new-session", HomeWords::NewSession.text(locale))
        .kind(ButtonKind::Ghost)
        // Why: the press is set once, below, with the transaction that moves
        // focus to the composer; the view's own slot would be overwritten.
        .view(t, |_: &mut S| {})
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        });
    let head = row()
        .key("home-sessions-head")
        .w_full()
        .min_h(row_height(t, size))
        .center_y()
        .child(heading(
            t,
            "home-sessions-label",
            HomeWords::Sessions.text(locale),
            size,
        ))
        .child(el().grow(1.0))
        .child(new);
    let body = match (parts.failed, model) {
        (Some(cause), _) => failed_line(t, cause, size, send, locale),
        (None, SidebarModel::Empty(why)) => empty_line(t, *why, size, locale),
        (None, SidebarModel::Rows(rows)) => {
            let at = Listing {
                project: parts.project,
                menu: parts.session_menu,
                locale,
            };
            list::list(t, rows, at, (size, send), layer)
        },
    };
    col()
        .key("home-sessions")
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .h_full()
        .gap(s.xs)
        .child(head)
        .child(body)
}

struct Listing<'a, S> {
    project: Option<&'a str>,
    menu: Option<SessionMenu<'a, S>>,
    locale: Locale,
}

impl<S> Clone for Listing<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Listing<'_, S> {}
