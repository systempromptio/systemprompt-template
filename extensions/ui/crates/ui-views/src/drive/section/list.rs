//! The Drive's list: the scopes, the search, the path back, the order and
//! New (or the selection's actions), what is in flight or was just undone,
//! and the folder's rows in each of their states.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::glyphs::CHEVRON_LEFT;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, el, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::model::DriveScope;
use systemprompt_ui_sections::drive::{DriveIntent, DrivePort, DriveState};

use super::bar::{banners, toolbar};
use super::kit::{act, choice, failure, held, press, props};
use super::rows::rows;
use super::words::DriveWords as W;
use super::{Cx, DRIVE_SECTION_KEY};

// Why: the skeleton fills a phone's first screen of rows.
const SKELETON_ROWS: usize = 6;

fn search_field<P: DrivePort>(port: &mut P) -> &mut TextEdit {
    &mut port.drive().search
}

const fn scope_words(scope: DriveScope) -> W {
    match scope {
        DriveScope::Recent => W::Recent,
        DriveScope::Mine => W::Mine,
        DriveScope::Shared => W::Shared,
    }
}

fn scopes<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, (size, send): Cx<P>) -> El {
    let l = state.locale;
    let options = DriveScope::ALL
        .iter()
        .map(|scope| scope_words(*scope).text(l).to_owned())
        .collect();
    let selected = DriveScope::ALL.iter().position(|s| *s == state.scope);
    let pick = move |port: &mut P, index: usize| {
        if let Some(scope) = DriveScope::ALL.get(index) {
            send(port, DriveIntent::Show(*scope));
        }
    };
    choice(
        t,
        ("drive-scopes", W::Scopes.text(l)),
        options,
        selected,
        size,
        pick,
    )
}

fn search<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, (size, send): Cx<P>) -> El {
    let l = state.locale;
    let field = TextFieldProps::new("drive-search", W::Search.text(l))
        .placeholder(W::Search.text(l))
        .leading_icon(&glyphs::SEARCH)
        .labelless();
    let field = if size.is_compact() {
        field.soft()
    } else {
        field
    };
    let field = field.view_with(t, &state.search, search_field::<P>, |input| {
            input.on_submit(move |port: &mut P, _| send(port, DriveIntent::Search))
    });
    let mut line = row()
        .key("drive-search-row")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            el().grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .child(field),
        );
    if state.is_searching() {
        let clear =
            IconButtonProps::new("drive-search-clear", &glyphs::CLOSE, W::ClearSearch.text(l))
                .kind(IconButtonKind::Ghost)
                .view(t, press(send, DriveIntent::ClearSearch));
        line = line.child(held(t, size, clear));
    }
    line
}

// Why: at Compact the path is one way back, named for where it leads, over
// the folder's own name; wider, every folder on the path is a step.
fn path<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, cx: Cx<P>) -> Option<El> {
    let l = state.locale;
    let (size, _) = cx;
    let here = state.trail.last()?;
    let s = &t.layout.space;
    if !size.is_compact() {
        let mut steps = row()
            .key("drive-path")
            .role("navigation")
            .label(W::Path.text(l))
            .w_full()
            .gap(s.xxs)
            .center_y()
            .child(act(
                t,
                ("drive-crumb-top", W::Top.text(l), ButtonKind::Ghost),
                None,
                cx,
                DriveIntent::OpenCrumb(None),
            ));
        for crumb in &state.trail {
            let key = format!("drive-crumb-{}", crumb.id);
            let step = DriveIntent::OpenCrumb(Some(crumb.id.clone()));
            steps = steps.child(act(
                t,
                (&key, &crumb.name, ButtonKind::Ghost),
                None,
                cx,
                step,
            ));
        }
        return Some(steps);
    }
    let above = state
        .trail
        .iter()
        .rev()
        .nth(1)
        .map_or_else(|| W::Top.text(l).to_owned(), |crumb| crumb.name.clone());
    let back = W::BackTo.say(l, &[("folder", &above)]);
    Some(
        col()
            .key("drive-path")
            .role("navigation")
            .label(W::Path.text(l))
            .w_full()
            .child(row().w_full().child(act(
                t,
                ("drive-up", &back, ButtonKind::Ghost),
                Some(&CHEVRON_LEFT),
                cx,
                DriveIntent::Up,
            )))
            .child(
                typography::section_title(t, size, here.name.clone())
                    .key("drive-folder-name")
                    .role("heading")
                    .level(2)
                    .px(s.md),
            ),
    )
}

// Why: at Compact the list is the page, so its empty state is the headed
// block; in a pane it stays the one line.
fn empty(t: &Tokens, state: &DriveState, size: SizeClass) -> El {
    let l = state.locale;
    let searching = state.is_searching();
    let line = if searching {
        W::NoMatches.say(l, &[("query", &state.query)])
    } else {
        let words = match state.scope {
            DriveScope::Recent => W::EmptyRecent,
            DriveScope::Shared => W::EmptyShared,
            DriveScope::Mine => W::EmptyFolder,
        };
        words.text(l).to_owned()
    };
    if !size.is_compact() {
        return EmptyState::new("drive-empty", line).build(t);
    }
    let glyph = if searching {
        &glyphs::SEARCH
    } else {
        &glyphs::FOLDER
    };
    EmptyState::new("drive-empty", "")
        .headed(glyph, line)
        .build(t)
}

fn listing<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, cx: Cx<P>) -> Vec<El> {
    let l = state.locale;
    let read_failed = |key| {
        state.failed.map(|problem| {
            failure(
                t,
                (key, W::ListFailed),
                problem,
                l,
                cx,
                Some(DriveIntent::Refresh),
            )
        })
    };
    if state.entries.is_none() {
        let loading = || {
            skeleton_list(
                t,
                "drive-loading",
                W::Loading.text(l),
                RowKind::Tall,
                SKELETON_ROWS,
            )
        };
        return vec![read_failed("drive-failed").unwrap_or_else(loading)];
    }
    let shown = state.shown();
    let mut out: Vec<El> = read_failed("drive-stale").into_iter().collect();
    if shown.is_empty() {
        out.push(empty(t, state, cx.0));
        return out;
    }
    out.push(rows(t, state, &shown, cx));
    if state.more {
        let more = props(
            ("drive-more", W::More.text(l), ButtonKind::Secondary),
            None,
            cx.0,
        )
        .busy(state.loading_more)
        .view(t, press(cx.1, DriveIntent::More));
        out.push(held(t, cx.0, more));
    }
    out
}

pub(super) fn page<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    cx: Cx<P>,
    under_title: Vec<El>,
) -> El {
    let s = &t.layout.space;
    let (size, _) = cx;
    let head = if size.is_compact() {
        col()
            .key("drive-head")
            .w_full()
            .gap(s.sm)
            .child(scopes(t, state, cx))
            .child(search(t, state, cx))
    } else {
        row()
            .key("drive-head")
            .w_full()
            .gap(s.md)
            .center_y()
            .child(scopes(t, state, cx))
            .child(el().grow(1.0).child(search(t, state, cx)))
    };
    col()
        .key(DRIVE_SECTION_KEY)
        .w_full()
        .gap(s.md)
        .children(under_title)
        .child(head)
        .children(path(t, state, cx))
        .child(toolbar(t, state, cx))
        .children(banners(t, state, cx))
        .children(listing(t, state, cx))
}
