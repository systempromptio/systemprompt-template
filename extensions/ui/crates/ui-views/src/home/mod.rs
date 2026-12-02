//! The Home page a desktop window with tabs opens on its Home button: a
//! wide search field at the top, then two columns. The narrow one lists the
//! project (its letter and its name, with Open a folder beside it), the
//! destinations and the account row; the wide one heads the sessions with
//! New session at its trailing edge and lists them by day. Search lives
//! here only. A row's press opens its session in a tab.

mod row;
mod strings;

use systemprompt_screens::sidebar::{DayBucket, SidebarModel, SidebarRow};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::{ScrollBar, ScrollBarStyle};
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_components::{glyphs, motion};

use crate::composer::INPUT_KEY;
use crate::frame::{
    AccountMenu, Destination, Dispatch, FrameIntent, SessionMenu, SizeClass, TitleBarStatus,
    account, account_with_menu, badge, destination_row, empty_line, failed_line, row_height, tip,
};

// Why: the page's measure and its narrow column, in the theme's 32 pt rows:
// 1080 pt, the reading column's wide measure, and 240 pt for the projects.
const PAGE_IN_ROWS: f32 = 33.75;
const SIDE_IN_ROWS: f32 = 7.5;

/// What the Home page shows beside the session rows: the caller's search
/// field, the open project's name, the destinations, the account row's
/// instance and sync, `failed`: why the session list did not load, and the
/// account menu where the host wires it (its popup goes to the layer).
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
    let field = parts.search.take();
    let menu = parts.account_menu.take();
    let search = row()
        .key("home-search")
        .role("search")
        .label(strings::SEARCH)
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
        .label(strings::HOME_PAGE)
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
    let k = &t.kit;
    let s = &t.layout.space;
    let name = parts.project.unwrap_or(strings::NO_PROJECT);
    let add = IconButtonProps::new("add-project", &glyphs::FOLDER_PLUS, strings::ADD_PROJECT)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::OpenProjectSwitcher);
        });
    let project = row()
        .key("home-project")
        .w_full()
        .min_h(row_height(t, size))
        .px(s.xs)
        .gap(s.sm)
        .center_y()
        .child(badge(t, parts.project, size))
        .child(
            text(name)
                .key("home-project-name")
                .font(TextRole::BodyStrong.style(t, size))
                .color(if parts.project.is_some() {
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
            strings::ADD_PROJECT,
            &FrameIntent::OpenProjectSwitcher,
        ));
    let places = (!parts.destinations.is_empty()).then(|| {
        col()
            .key("destinations")
            .role("list")
            .label(strings::GO_TO)
            .w_full()
            .focus_group()
            .children(
                parts
                    .destinations
                    .iter()
                    .map(|d| destination_row(t, d, size, send)),
            )
    });
    let account = parts.signed_in.then(|| match menu {
        Some(menu) => account_with_menu(t, &parts.status, menu, (size, send), layer),
        None => account(t, size, &parts.status, send),
    });
    col()
        .key("home-projects")
        .w(t.layout.row * SIDE_IN_ROWS)
        .h_full()
        .gap(s.md)
        .child(heading(t, "home-projects-label", strings::PROJECTS, size))
        .child(project)
        .children(places)
        .child(el().grow(1.0))
        .children(account.map(|a| col().key("account-slot").w_full().pb(s.md).child(a)))
}

fn sessions<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: &HomeParts<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let new = ButtonProps::new("home-new-session", strings::NEW_SESSION)
        .kind(ButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, FrameIntent::NewSession))
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            // Why: a new session is for typing in; its composer takes focus.
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        });
    let head = row()
        .key("home-sessions-head")
        .w_full()
        .min_h(row_height(t, size))
        .center_y()
        .child(heading(t, "home-sessions-label", strings::SESSIONS, size))
        .child(el().grow(1.0))
        .child(new);
    let body = match (parts.failed, model) {
        (Some(cause), _) => failed_line(t, cause, size, send),
        (None, SidebarModel::Empty(why)) => empty_line(t, *why, size),
        (None, SidebarModel::Rows(rows)) => {
            let at = Listing {
                project: parts.project,
                menu: parts.session_menu,
            };
            list(t, rows, at, (size, send), layer)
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

// Why: what each row of the list shares: the project and the session menu.
struct Listing<'a, S> {
    project: Option<&'a str>,
    menu: Option<SessionMenu<'a, S>>,
}

impl<S> Clone for Listing<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Listing<'_, S> {}

fn list<S: 'static>(
    t: &Tokens,
    rows: &[SidebarRow],
    at: Listing<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut days: Vec<(DayBucket, Vec<El>)> = Vec::new();
    // Why: Fluent's list entrance: on the list's first showing the rows
    // enter 20 ms apart, at most eight (section 4.1); a row already shown
    // stays mounted under its key and never enters again.
    let mut index = 0;
    for entry in rows {
        match entry {
            SidebarRow::Header(day) => days.push((*day, Vec::new())),
            SidebarRow::Session(session) if session.depth == 0 => {
                let drawn = row::session(t, session, at, (size, send), layer);
                let el = motion::staggered(t, drawn, index);
                index += 1;
                match days.last_mut() {
                    Some((_, list)) => list.push(el),
                    None => days.push((DayBucket::Today, vec![el])),
                }
            },
            SidebarRow::Session(_) => {},
        }
    }
    let style = ScrollBarStyle::native(t.colors.scrollbar_thumb, t.colors.scrollbar_thumb_hover);
    col()
        .key("home-session-list")
        .label(strings::SESSIONS)
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .children(days.into_iter().map(|(day, rows)| {
            let label = crate::frame::strings::day(day);
            col()
                .key(format!("home-day-{day:?}"))
                .w_full()
                .child(
                    text(label)
                        .key("label")
                        .role("heading")
                        .level(3)
                        .label(label)
                        .font(TextRole::Caption.style(t, size))
                        .color(k.c.text_muted)
                        .px(s.xs)
                        .pt(s.sm)
                        .pb(s.xxs),
                )
                .children(rows)
        }))
        .scroll_bar_styled(style)
        .role("listbox")
        .focus_group()
        .pb(s.sm)
}
