//! The workspace's side drawer: the kit's tabbed drawer with Info (the
//! document's details), Comments and Versions (its history), beside the
//! document at Regular and Wide and a page over it at Compact, or where the
//! host asks for a page (the working pane, whatever the window).

use systemprompt_ui_components::drawer_tabs::{DrawerTab, DrawerTabs, DrawerTabsHost};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col};

use super::comments::comments;
use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{WorkspaceHost, WorkspaceParts};
use crate::drive::preview::{muted, section};
use crate::drive::strings::revision;
use crate::drive::{ago_words, dated, pair};

const DRAWER_KEY: &str = "workspace-drawer";

const TABS: [DrawerTab; 3] = [DrawerTab::Info, DrawerTab::Comments, DrawerTab::Versions];

pub(super) fn drawer<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    (layer, main, page): (&mut Vec<El>, El, bool),
) -> El {
    let cx = (parts.size, doc.locale);
    let inner = match parts.drawer.tab() {
        DrawerTab::Comments => comments(t, doc, parts, host),
        DrawerTab::Versions => history(t, doc, cx),
        _ => details(t, doc, cx),
    };
    let body = col()
        .key("workspace-drawer-scroll")
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
        .px(t.layout.space.md)
        .child(inner);
    DrawerTabs::new(DRAWER_KEY, parts.width)
        .tabs(TABS.to_vec())
        .panes(main, body)
        .locale(doc.locale)
        .size_class(if page { SizeClass::Compact } else { parts.size })
        .opener("workspace-drawer-toggle")
        .build::<S>(t, parts.drawer, layer)
}

pub(super) fn side<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
) -> El {
    let cx = (parts.size, doc.locale);
    col()
        .key("workspace-side")
        .role("region")
        .label(doc.name.clone())
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
        .px(t.layout.space.md)
        .gap(t.layout.space.md)
        .child(details(t, doc, cx))
        .child(comments(t, doc, parts, host))
        .child(history(t, doc, cx))
}

fn details(t: &Tokens, doc: &WorkspaceDocument, (size, locale): (SizeClass, Locale)) -> El {
    section(t, "workspace-details", W::Details.text(locale), size).children(
        doc.facts
            .iter()
            .enumerate()
            .map(|(i, (name, value))| pair(t, format!("detail-{i}"), (name, value), size)),
    )
}

fn history(t: &Tokens, doc: &WorkspaceDocument, (size, locale): (SizeClass, Locale)) -> El {
    let group = section(t, "workspace-history", W::History.text(locale), size);
    if doc.revisions.is_empty() {
        return group.child(muted(t, "no-history", W::NoHistory.text(locale), size));
    }
    group.child(
        col()
            .role("list")
            .label(W::History.text(locale))
            .w_full()
            .children(doc.revisions.iter().map(|r| {
                dated(
                    t,
                    format!("revision-{}", r.id.as_str()),
                    revision(locale, &r.label, &r.by, &r.when.absolute),
                    (&r.label, &r.by, ago_words(locale, r.when.ago_ms)),
                    size,
                )
            })),
    )
}
