//! The workspace's side drawer: the kit's tabbed drawer with Comments,
//! Details and History (and Proposals where changes wait), beside the
//! document at Regular and Wide and a page over it at Compact, or where the
//! host asks for a page (the working pane, whatever the window). Each pane
//! is a column of section cards with hairlines between their rows.

use systemprompt_ui_components::drawer_tabs::{DrawerTab, DrawerTabs, DrawerTabsHost};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{fact_row, section_card};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col};

use super::comments::comments;
use super::history::history;
use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{WorkspaceHost, WorkspaceParts};
use crate::drive::preview::muted;

const DRAWER_KEY: &str = "workspace-drawer";
const SIDE_KEY: &str = "workspace-side";

const TABS: [DrawerTab; 3] = [DrawerTab::Comments, DrawerTab::Info, DrawerTab::Versions];

fn tabs(proposals: bool) -> Vec<DrawerTab> {
    let mut tabs = TABS.to_vec();
    if proposals {
        tabs.insert(2, DrawerTab::Proposals);
    }
    tabs
}

const fn word(tab: DrawerTab) -> W {
    match tab {
        DrawerTab::Comments => W::Comments,
        DrawerTab::Versions => W::History,
        DrawerTab::Proposals => W::Proposals,
        _ => W::Details,
    }
}

fn pane<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, host): (WorkspaceParts<'_>, WorkspaceHost<S>),
    proposals: Option<El>,
) -> El {
    let cx = (parts.size, doc.locale);
    let cards = match parts.drawer.tab() {
        DrawerTab::Comments => vec![section_card(
            t,
            "workspace-comments-card",
            (None, None),
            vec![comments(t, doc, parts, host)],
        )],
        DrawerTab::Versions => vec![history(t, doc, (parts.size, host.send))],
        DrawerTab::Proposals => vec![proposals.unwrap_or_else(|| {
            muted(
                t,
                "no-proposals",
                W::NoProposals.text(doc.locale),
                parts.size,
            )
        })],
        _ => vec![details(t, doc, cx)],
    };
    col()
        .key("workspace-drawer-scroll")
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
        .px(t.layout.space.md)
        .py(t.layout.space.sm)
        .gap(t.layout.space.md)
        .children(cards)
}

pub(super) fn drawer<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    (layer, main, page): (&mut Vec<El>, El, bool),
) -> El {
    let body = pane(t, doc, (parts, host), None);
    DrawerTabs::new(DRAWER_KEY, parts.width)
        .tabs(tabs(false))
        .panes(main, body)
        .locale(doc.locale)
        .size_class(if page { SizeClass::Compact } else { parts.size })
        .opener("workspace-drawer-toggle")
        .build::<S>(t, parts.drawer, layer)
}

// Why: the drawer as the column the host draws beside the document in the
// centre: the same tabs over the same panes, Proposals among them when the
// host hands its cards.
pub(super) fn side<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, host): (WorkspaceParts<'_>, WorkspaceHost<S>),
    proposals: Option<El>,
) -> El {
    let shown = tabs(proposals.is_some());
    let names = shown
        .iter()
        .map(|tab| word(*tab).text(doc.locale).to_owned())
        .collect();
    let at = shown
        .iter()
        .position(|tab| *tab == parts.drawer.tab())
        .unwrap_or(0);
    let picked = shown.get(at).copied().unwrap_or_default();
    let panel = format!("{SIDE_KEY}-body");
    let strip = TabsProps::new(
        format!("{SIDE_KEY}-tabs"),
        W::Panels.text(doc.locale),
        names,
    )
    .selected(at)
    .panel(panel.clone())
    .view(t, move |s: &mut S, index: usize| {
        if let Some(tab) = shown.get(index) {
            s.drawer_tabs().select(*tab);
        }
    });
    let mut parts = parts;
    let held;
    if parts.drawer.tab() != picked {
        let mut state = *parts.drawer;
        state.select(picked);
        held = state;
        parts.drawer = &held;
    }
    col()
        .key(SIDE_KEY)
        .role("region")
        .label(doc.name.clone())
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .gap(t.layout.space.sm)
        .child(strip)
        .child(
            col()
                .key(panel)
                .role("tab-panel")
                .label(word(picked).text(doc.locale))
                .w_full()
                .grow(1.0)
                .min_h(t.layout.space.none)
                .child(pane(t, doc, (parts, host), proposals)),
        )
}

fn details(t: &Tokens, doc: &WorkspaceDocument, (size, locale): (SizeClass, Locale)) -> El {
    let rows = doc
        .facts
        .iter()
        .enumerate()
        .map(|(i, (name, value))| fact_row(t, size, &format!("detail-{i}"), (name, value)))
        .collect();
    section_card(
        t,
        "workspace-details",
        (Some(W::Details.text(locale)), None),
        rows,
    )
}
