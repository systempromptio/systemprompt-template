//! The Home page a desktop window with tabs opens on its Home button.
//!
//! It is laid out on the page scaffold: the title, one line on what it holds
//! and New session as the page's one primary action in the header, the search
//! as its toolbar when the host gives one, then two columns anchored to the
//! leading edge.
//!
//! The narrow column holds the project card (its letter and its name, with
//! Open a folder beside it), the destinations card while the sidebar is
//! closed, and the instance card under its own heading; the wide one holds
//! the sessions card, its rows by day, or the designed empty state with New
//! session when there are none. Only at the wide size do the columns stand
//! side by side; below it the project column stacks above the sessions so a
//! title keeps the row's width. A row's press opens its session in a tab.

pub mod hero;
mod list;
#[cfg(test)]
mod locale_tests;
mod row;
mod side;
mod strings;

use systemprompt_screens::sidebar::{EmptyList, SidebarModel};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{self, Page, Place};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use crate::composer::INPUT_KEY;
use crate::frame::{
    AccountMenu, Destination, Dispatch, FrameIntent, SessionMenu, SizeClass, TitleBarStatus,
    empty_line, failed_line,
};
use strings::HomeWords;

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
    let search = field.map(|f| {
        row()
            .key("home-search")
            .role("search")
            .label(HomeWords::Search.text(locale))
            .w(page::SEARCH_WIDTH)
            .shrink()
            .min_w(s.none)
            .child(col().grow(1.0).shrink().min_w(s.none).child(f))
    });
    let narrow = side::side(t, &parts, menu, (size, send), layer);
    let sessions = sessions(t, model, &parts, (size, send), layer);
    let columns = if page::is_tight(Place::Centre, size) || !size.is_wide() {
        col()
            .gap(page::rhythm(t, Place::Centre, size))
            .child(narrow)
            .child(sessions)
    } else {
        row()
            .items_start()
            .gap(page::rhythm(t, Place::Centre, size))
            .child(narrow.w(page::LIST_WIDTH))
            .child(sessions.grow(1.0).shrink().min_w(s.none))
    };
    let mut home = Page::new("home-page", HomeWords::HomePage.text(locale))
        .description(HomeWords::Description.text(locale))
        .action(new_session(t, send, locale))
        .size_class(size)
        .locale(locale)
        .child(columns.key("home-columns").w_full());
    if let Some(search) = search {
        home = home.toolbar(search);
    }
    home.build(t)
}

fn new_session<S: 'static>(t: &Tokens, send: Dispatch<S>, locale: Locale) -> El {
    ButtonProps::new("home-new-session", HomeWords::NewSession.text(locale))
        .kind(ButtonKind::Primary)
        // Why: the press is set once, below, with the transaction that moves
        // focus to the composer; the view's own slot would be overwritten.
        .view(t, |_: &mut S| {})
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        })
}

// Why: a section's name stands above its card, as the grouped lists of a
// native settings window do, so the card holds rows only.
fn heading(t: &Tokens, key: &str, words: &'static str, size: SizeClass) -> El {
    text(words)
        .key(key.to_owned())
        .role("heading")
        .level(2)
        .label(words)
        .font(TextRole::SectionTitle.style(t, size))
        .color(t.kit.c.text_base)
        .truncate()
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
    let body = match (parts.failed, model) {
        (Some(cause), _) => failed_line(t, cause, size, send, locale),
        (None, SidebarModel::Empty(EmptyList::NoSessions)) => no_sessions(t, size, send, locale),
        (None, SidebarModel::Empty(why)) => empty_line(t, *why, size, locale),
        (None, SidebarModel::Rows(rows)) => {
            let at = Listing {
                menu: parts.session_menu,
                locale,
            };
            list::list(t, rows, at, (size, send), layer)
        },
    };
    col()
        .key("home-sessions")
        .gap(s.sm)
        .child(heading(
            t,
            "home-sessions-label",
            HomeWords::Sessions.text(locale),
            size,
        ))
        .child(
            Card::new("home-sessions-card")
                .child(body)
                .build(t)
                .w_full(),
        )
}

// Why: a project with no session yet is the page's first-run moment, so it
// is a designed empty state: a glyph, what is missing, and the way to start.
// The header keeps the page's one primary; this one is secondary.
fn no_sessions<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let words = HomeWords::NewSession.text(locale);
    let start = ButtonProps::new("home-empty-new-session", words)
        .kind(ButtonKind::Secondary)
        .view(t, |_: &mut S| {})
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        });
    page::Empty::new(
        "sessions-empty",
        HomeWords::NoSessionsTitle.text(locale),
        HomeWords::NoSessionsLine.text(locale),
    )
    .glyph(&glyphs::CHAT)
    .action(start)
    .build(t, size)
}

struct Listing<'a, S> {
    menu: Option<SessionMenu<'a, S>>,
    locale: Locale,
}

impl<S> Clone for Listing<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Listing<'_, S> {}
