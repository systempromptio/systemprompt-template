//! Where the browser looks and how a person finds a document: the scopes (Mine,
//! Shared with me, Recent, and this chat's when one is open) as one compact
//! segmented control, the search field, and inside a folder the way back (up
//! one folder and the path as breadcrumbs).

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::super::crumbs::{ROOT_ID, crumbs};
use super::super::model::Crumb;
use super::super::states::button;
use super::items::touch;
use super::model::{BrowserPage, BrowserScope};
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserInput, BrowserIntent};
use crate::drive::strings::DrivePageWords as D;
use crate::transcript::RowRef;

pub(super) const SEARCH_KEY: &str = "browser-search";

// Why: the segmented control draws at a desktop control's height, under the
// touch minimum, so at Compact the scopes are touch-sized buttons in one group.
fn scope_buttons<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    labels: Vec<String>,
    current: usize,
    (size, send): (SizeClass, super::Send<S>),
) -> El {
    row()
        .key("browser-scopes")
        .role("group")
        .label(W::Scopes.text(page.locale))
        .gap(t.layout.space.xs)
        .wrap()
        .children(labels.into_iter().enumerate().map(|(index, label)| {
            let kind = if index == current {
                ButtonKind::Primary
            } else {
                ButtonKind::Ghost
            };
            button(
                t,
                &ButtonProps::new(format!("browser-scope-{index}"), label).kind(kind),
                size,
                move |s: &mut S| send(s, scope_intent(index)),
            )
            .checked(index == current)
        }))
}

const fn scope_intent(index: usize) -> BrowserIntent {
    match index {
        1 => BrowserIntent::ShowShared,
        2 => BrowserIntent::ShowRecent,
        3 => BrowserIntent::ShowConversation,
        _ => BrowserIntent::ShowMine,
    }
}

pub(super) fn scopes<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let mut labels = vec![
        W::ScopeMine.text(locale).to_owned(),
        W::ScopeShared.text(locale).to_owned(),
        W::ScopeRecent.text(locale).to_owned(),
    ];
    if page.chat {
        labels.push(W::ScopeChat.text(locale).to_owned());
    }
    let current = match page.scope {
        BrowserScope::Mine | BrowserScope::Folder { .. } => 0,
        BrowserScope::Shared => 1,
        BrowserScope::Recent => 2,
        BrowserScope::Conversation { .. } => 3,
    };
    let send = host.send;
    if size.is_compact() {
        return scope_buttons(t, page, labels, current, (size, send));
    }
    SegmentedProps::new("browser-scopes", W::Scopes.text(locale), labels)
        .selected(Some(current))
        .view(t, move |s: &mut S, index| send(s, scope_intent(index)))
}

// Why: Enter in the field searches, so the list answers what was typed and
// not every key; a field with words in it offers its own clear.
pub(super) fn search<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    (input, host): (&BrowserInput<'_>, BrowserHost<S>),
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let send = host.send;
    let field = TextFieldProps::new(SEARCH_KEY, D::Search.text(locale))
        .placeholder(D::SearchHint.text(locale))
        .labelless()
        .view_with(t, input.search, host.search, |field| {
            field.on_submit(move |s: &mut S, _| send(s, BrowserIntent::Search))
        })
        .grow(1.0)
        .min_w(t.layout.row_tall * 6.0)
        .min_h(super::super::row_height(t, size));
    let mut line = row()
        .key("browser-search-line")
        .role("search")
        .label(D::Search.text(locale))
        .grow(1.0)
        .gap(t.layout.space.xs)
        .center_y()
        .child(field);
    if !input.search.text.is_empty() {
        let clear = IconButtonProps::new(
            "browser-search-clear",
            &kit_glyphs::CLOSE,
            W::ClearSearch.text(locale),
        )
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, BrowserIntent::ClearSearch));
        line = line.child(touch(t, clear, size));
    }
    line
}

// Why: inside a folder the head offers the way up and the path as crumbs, so
// the way back never needs the pointer; a path the host cannot trace yet
// still names the folder the page is in.
pub(super) fn place<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> Option<El> {
    let BrowserScope::Folder { id, name } = &page.scope else {
        return None;
    };
    let send = host.send;
    let up = IconButtonProps::new("browser-up", &glyphs::ARROW_LEFT, W::Up.text(page.locale))
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, BrowserIntent::Up));
    let path: Vec<Crumb> = if page.path.is_empty() {
        vec![Crumb {
            id: id.clone(),
            name: name.clone(),
        }]
    } else {
        page.path.clone()
    };
    let trail = crumbs(
        t,
        &path,
        (size, page.locale),
        move |s: &mut S, to: RowRef| {
            let intent = if to.as_str() == ROOT_ID {
                BrowserIntent::ShowMine
            } else {
                BrowserIntent::Open(to)
            };
            send(s, intent);
        },
    );
    Some(
        row()
            .key("browser-place")
            .w_full()
            .gap(t.layout.space.xs)
            .center_y()
            .child(touch(t, up, size))
            .child(trail.grow(1.0)),
    )
}
