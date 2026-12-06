//! The Drive's views as the working pane and the centre draw them: the
//! browser, and an open document under its tabs and Share, as its
//! workspace or, for an HTML page, its live page.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_sections::drive::{DriveSheet, dispatch};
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
use systemprompt_ui_views::drive::live_page::live_page;
use systemprompt_ui_views::drive::section::drive_dialogs;
use systemprompt_ui_views::drive::share::{ShareFields, ShareHost, share_popover_anchored};
use systemprompt_ui_views::drive::workspace::{
    DocEditing, WorkspaceHost, WorkspaceParts, drive_workspace_centre, drive_workspace_editing,
    drive_workspace_pane, drive_workspace_sharing, margin_marks,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::tabs::{TabHost, doc_tabs};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::super::destinations::drive;
use super::super::edit;
use super::pane::Seat;
use super::workspace::{self, DocFace, document, face};
use super::{browser, browser_intents, keys, share, tabs, workspace_intents};

const fn search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.section.search
}

const fn filters(app: &mut LiveApp) -> &mut BrowserFilters {
    &mut app.drive.ui.browser.filters
}

const fn rename(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.section.naming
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

const fn drag(app: &mut LiveApp) -> &mut DragState {
    &mut app.drive.ui.tabs.drag
}

const BROWSER_HOST: BrowserHost<LiveApp> = BrowserHost {
    send: browser_intents::browser,
    filters,
    rename,
    search,
};
pub(super) const WORKSPACE_HOST: WorkspaceHost<LiveApp> = WorkspaceHost {
    popup: Access {
        state: popup,
        edit: note,
    },
    reply,
    send: workspace_intents::workspace,
    report: workspace_intents::report,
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

// Why: the browser lays itself out for the column it is drawn in: the
// working pane when the Drive shows there, the centre otherwise.
fn list_width(app: &LiveApp) -> f32 {
    if drive::is_open(app) {
        super::pane::pane_width(app)
    } else {
        super::super::super::work::view::fitted(app, app.window.frame.width).chat
    }
}

// Why: the browser is the Drive's one list: search, folders and their path,
// the sync and every verb on a row are drawn and handled there.
#[must_use]
pub fn drive_list(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let page = browser::page(app, list_width(app));
    let thumb = |row: &RowRef| super::desks::thumb(app, row);
    let s = &app.drive.section;
    let input = BrowserInput {
        rename: &s.naming,
        search: &s.search,
        thumb: &thumb,
    };
    // Why: the move picker is the section's own sheet, drawn as a dialog on
    // the window's layer with its folders, the way up and the confirmation.
    if matches!(s.sheet, DriveSheet::Move(_)) {
        drive_dialogs::<LiveApp>(t, s, (size, dispatch::<LiveApp>), layer);
    }
    super::super::port::drop_zone(drive_browser(t, (&page, &input), BROWSER_HOST, size, layer))
}

// Why: the Share popover on an anchor with no size; the workspace bar's
// Share and the pane's overflow menu open it, so it draws no button.
pub(super) fn share_trigger(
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
    share_popover_anchored(t, &panel, fields, (size, SHARE_HOST), layer)
}

// Why: the same share panel as the drawer's Sharing tab, in its card.
pub(super) fn share_card(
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
    drive_workspace_sharing(t, &panel, fields, (size, SHARE_HOST), layer)
}

pub(super) fn head(
    app: &LiveApp,
    t: &'static Tokens,
    (id, name): (&DocumentId, &str),
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let mut tabs = app.drive.ui.tabs.clone();
    tabs.locale = app.locale;
    let strip = doc_tabs(t, &tabs, (width(app), size), TAB_HOST, layer);
    let share = share_trigger(app, t, (id, name), size, layer);
    row()
        .key("drive-document-head")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            el().grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .child(strip),
        )
        .child(share)
}

fn live(app: &LiveApp, t: &'static Tokens, (id, name): (&DocumentId, &str), size: SizeClass) -> El {
    let open = app.drive.actions.open.as_ref();
    let publisher = open
        .map(|d| d.document.owner_user_id.to_string())
        .unwrap_or_default();
    let page = super::live_frame::page(app, (id, name), publisher);
    live_page(t, &page, (size, keys::live, keys::live_report))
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

// Why: a workbook, a deck or a live page is the host's own body, framed by
// the same workspace as a text document: the bar with Back, the name, the
// format and Share over the desk's own toolbar, and the drawer beside it.
fn desk(
    app: &LiveApp,
    t: &'static Tokens,
    (id, name): (&DocumentId, &str),
    size: SizeClass,
    layer: &mut Vec<El>,
) -> Option<El> {
    let body = if face(app, id) == DocFace::Live {
        Some(live(app, t, (id, name), size))
    } else {
        super::desks::draw(app, t, (id, size), layer)
    }?;
    Some(
        el().key("workspace-desk")
            .w_full()
            .grow(1.0)
            .min_h(t.layout.space.none)
            .child(body),
    )
}

fn framed(
    app: &LiveApp,
    t: &Tokens,
    at: (&DocumentId, SizeClass),
    body: El,
) -> DocEditing<LiveApp> {
    DocEditing {
        can_edit: false,
        editing: true,
        send: edit::mode_intent,
        editor: Some(edit::framed_desk(app, t, at, body)),
        status: None,
    }
}

// Why: the document's own page; in the centre its drawer is the pane's,
// and the bar's toggle says whether the pane shows it. A deck presenting
// takes the whole room, with no workspace around it.
pub(super) fn sheet(
    app: &LiveApp,
    t: &'static Tokens,
    (id, name): (&DocumentId, &str),
    (size, seat): (SizeClass, Seat),
    layer: &mut Vec<El>,
) -> El {
    let mut doc = document(app, id, name);
    seat.settle(app, &mut doc);
    let (parts, host) = (seat.parts(app, size), WORKSPACE_HOST);
    let desk = desk(app, t, (id, name), size, layer);
    if super::desks::presenting(app) {
        return desk.unwrap_or_else(col);
    }
    let editing = desk.map_or_else(
        || {
            let marks = margin_marks(t, &doc, (size, WORKSPACE_HOST.send));
            edit::editing_in(app, t, (id, size, parts.width), (marks, layer))
        },
        |body| Some(framed(app, t, (id, size), body)),
    );
    match (editing, seat) {
        (Some(e), Seat::Centre) => {
            drive_workspace_editing(t, &doc, (parts, false), host, (e, layer))
        },
        (None, Seat::Centre) => drive_workspace_centre(t, &doc, parts, host, layer),
        (e, Seat::Pane(_)) => {
            let more = app.drive.ui.workspace.more;
            drive_workspace_pane(t, &doc, (parts, more), host, (e, layer))
        },
    }
}
