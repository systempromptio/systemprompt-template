//! The Drive's new views as the working pane and the centre draw them: the
//! browser over the Drive's folder page, and an open document under its
//! tabs and Share, as its workspace or, for an HTML page, its live page.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::anchored_popover::{Access, AnchoredState};
use systemprompt_ui_views::components::date_time::DateTimeState;
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::mention_field::MentionState;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, col, el, row};
use systemprompt_ui_views::components::zone_picker::ZoneState;
use systemprompt_ui_views::drive::browser::{
    BrowserFilters, BrowserHost, BrowserInput, drive_browser,
};
use systemprompt_ui_views::drive::live_page::{LivePage, live_page};
use systemprompt_ui_views::drive::share::{ShareFields, ShareHost, share_popover};
use systemprompt_ui_views::drive::workspace::{
    WorkspaceHost, WorkspaceParts, drive_workspace, drive_workspace_centre, drive_workspace_editing,
};
use systemprompt_ui_views::drive::{
    DriveHost, DrivePage, ReplyBox, drive_page, drive_preview_replying, proposals,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::tabs::{TabHost, doc_tabs};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::super::destinations::drive;
use super::super::actions::DriveVerb;
use super::super::edit;
use super::workspace::{self, DocFace, document, face};
use super::{browser, browser_intents, keys, share, tabs, workspace_intents};

const fn drive_read(app: &LiveApp) -> &DrivePage {
    &app.drive.page
}

const fn drive_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.search
}

const fn filters(app: &mut LiveApp) -> &mut BrowserFilters {
    &mut app.drive.ui.browser.filters
}

const fn rename(app: &mut LiveApp, _: usize) -> &mut TextEdit {
    &mut app.drive.ui.browser.rename
}

const fn popup(app: &mut LiveApp) -> &mut AnchoredState {
    &mut app.drive.ui.workspace.popup
}

const fn note(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.ui.workspace.note
}

const fn reply(app: &mut LiveApp) -> &mut MentionState {
    &mut app.drive.ui.workspace.reply
}

const fn invite(app: &mut LiveApp) -> &mut MentionState {
    &mut app.drive.ui.share.invite
}

const fn expiry(app: &mut LiveApp) -> &mut DateTimeState {
    &mut app.drive.ui.share.expiry
}

const fn zone(app: &mut LiveApp) -> &mut ZoneState {
    &mut app.drive.ui.share.expiry.picker
}

fn choose_zone(app: &mut LiveApp, name: &str) {
    name.clone_into(&mut app.drive.ui.share.expiry.zone);
}

const fn reply_text(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.threads.reply
}

const fn drag(app: &mut LiveApp) -> &mut DragState {
    &mut app.drive.ui.tabs.drag
}

const DRIVE_HOST: DriveHost<LiveApp> = DriveHost {
    read: drive_read,
    search: drive_search,
    send: drive::intent,
};
const BROWSER_HOST: BrowserHost<LiveApp> = BrowserHost {
    send: browser_intents::browser,
    filters,
    rename,
};
pub(super) const WORKSPACE_HOST: WorkspaceHost<LiveApp> = WorkspaceHost {
    popup: Access {
        state: popup,
        edit: note,
    },
    reply,
    send: workspace_intents::workspace,
};
const SHARE_HOST: ShareHost<LiveApp> = ShareHost {
    invite,
    expiry,
    zone,
    choose_zone,
    send: share::share,
};
const TAB_HOST: TabHost<LiveApp> = TabHost {
    drag,
    moved: tabs::moved,
    send: tabs::tab,
};

pub(super) fn width(app: &LiveApp) -> f32 {
    app.work.side.width.max(app.window.frame.width / 2.0)
}

// Why: the browser leads; the folder page under it keeps search, the
// tree and the sync, which the browser does not draw yet.
#[must_use]
pub fn drive_list(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let page = browser::page(app, width(app));
    let thumb = |row: &RowRef| super::desks::thumb(app, row);
    let input = BrowserInput {
        rename: &app.drive.ui.browser.rename,
        thumb: &thumb,
    };
    let browser = drive_browser(t, (&page, &input), BROWSER_HOST, size, layer);
    col()
        .key("drive-views")
        .w_full()
        .gap(t.layout.space.sm)
        .child(browser)
        .child(drive_page(
            t,
            &app.drive.page,
            &app.drive.search,
            DRIVE_HOST,
            size,
        ))
}

pub(super) fn head(
    app: &LiveApp,
    t: &'static Tokens,
    (id, name): (&DocumentId, &str),
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let panel = share::panel(app, id, name);
    let found = workspace::found(app);
    let zones = [app.drive.ui.share.expiry.zone.as_str()];
    let fields = ShareFields {
        invite: &app.drive.ui.share.invite,
        found: &found,
        expiry: &app.drive.ui.share.expiry,
        zones: &zones,
    };
    let mut tabs = app.drive.ui.tabs.clone();
    tabs.locale = app.locale;
    row()
        .key("drive-document-head")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            el().grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .child(doc_tabs(t, &tabs, (width(app), size), TAB_HOST, layer)),
        )
        .child(share_popover(t, &panel, fields, (size, SHARE_HOST), layer))
}

fn live(app: &LiveApp, t: &'static Tokens, (id, name): (&DocumentId, &str), size: SizeClass) -> El {
    let page = LivePage {
        locale: app.locale,
        document: id.clone(),
        name: name.to_owned(),
        publisher: app
            .drive
            .actions
            .open
            .as_ref()
            .map(|d| d.document.owner_user_id.to_string())
            .unwrap_or_default(),
        servers: Vec::new(),
        prompt: None,
        frame: super::live_frame(app.drive.ui.live_slot.view()),
    };
    live_page(t, &page, (size, keys::live))
}

// Why: an instance that withholds the document's detail read still answers
// its preview, drawn as before with its replies.
fn withheld(app: &LiveApp, id: &DocumentId) -> bool {
    let actions = &app.drive.actions;
    actions.open.as_ref().is_none_or(|d| &d.document.id != id)
        && actions.faults.iter().any(|f| f.verb == DriveVerb::Open)
}

fn fallback(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    let reply = ReplyBox {
        text: &app.drive.threads.reply,
        edit: reply_text,
    };
    app.drive.page.preview.as_ref().map_or_else(col, |p| {
        drive_preview_replying(t, p, reply, size, drive::intent)
    })
}

pub(super) fn parts(app: &LiveApp, size: SizeClass) -> WorkspaceParts<'_> {
    let ws = &app.drive.ui.workspace;
    WorkspaceParts {
        drawer: &ws.drawer,
        popup: &ws.popup,
        note: &ws.note,
        reply: &ws.reply,
        size,
        width: width(app),
    }
}

// Why: the document's own page; in the centre its drawer is the pane's,
// and the bar's toggle says whether the pane shows it.
pub(super) fn sheet(
    app: &LiveApp,
    t: &'static Tokens,
    (id, name): (&DocumentId, &str),
    (size, centre): (SizeClass, bool),
    layer: &mut Vec<El>,
) -> El {
    if withheld(app, id) {
        return fallback(app, t, size);
    }
    if face(app, id) == DocFace::Live {
        return live(app, t, (id, name), size);
    }
    if let Some(page) = super::desks::draw(app, t, (id, size), layer) {
        return page;
    }
    let mut doc = document(app, id, name);
    if centre {
        doc.panes.drawer = super::super::super::work::centre::side_shown(app);
    }
    let (parts, host) = (parts(app, size), WORKSPACE_HOST);
    match edit::editing(app, t, (id, size), layer) {
        Some(e) => drive_workspace_editing(t, &doc, (parts, !centre), host, (e, layer)),
        None if centre => drive_workspace_centre(t, &doc, parts, host, layer),
        None => drive_workspace(t, &doc, parts, host, layer),
    }
}

// Why: the open document under its tabs and Share, with the changes waiting
// on it over it.
#[must_use]
pub fn document_body(
    app: &LiveApp,
    t: &'static Tokens,
    (id, size): (&str, SizeClass),
    layer: &mut Vec<El>,
) -> El {
    let Ok(doc_id) = DocumentId::try_new(id.to_owned()) else {
        return col();
    };
    let name = app
        .drive
        .open
        .as_ref()
        .map(|o| o.name.clone())
        .unwrap_or_default();
    let head = head(app, t, (&doc_id, &name), size, layer);
    let page = sheet(app, t, (&doc_id, &name), (size, false), layer);
    let cards = app
        .work
        .proposals
        .get(id)
        .map_or(&[][..], |held| held.cards.as_slice());
    let mut body = col()
        .key("work-document")
        .w_full()
        .h_full()
        .gap(t.layout.space.sm)
        .child(head);
    if !cards.is_empty() {
        body = body.child(proposals(t, id, cards, (size, app.locale), drive::intent));
    }
    body.child(page)
}
