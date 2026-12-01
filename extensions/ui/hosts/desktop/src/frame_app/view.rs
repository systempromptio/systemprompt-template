//! The frame drawn from the host's state on the frame's layout: the title
//! bar, the sidebar with its destinations, the session header over the
//! transcript with the composer docked under it, or the empty session with
//! the composer centred, and the inspector.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_ui_views::components::empty_state::EmptyState;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::components::theme::rune_kit::{TextInput, glyphs};
use systemprompt_ui_views::composer::{Placement, composer, empty_session};
use systemprompt_ui_views::docks::slot_view;
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameParts, HeaderParts, SidebarParts, SizeClass, TitleBarStatus,
    frame, session_header, sidebar, titlebar,
};
use systemprompt_ui_views::transcript::transcript;

use super::session::{C_HOST, D_HOST, T_HOST, apply_c};
use super::{FrameApp, apply};

const INSPECTOR: &str = "Session details";
const SEARCH: &str = "Search sessions";
const SEARCH_HINT: &str = "Search";

fn destinations(app: &FrameApp) -> Vec<Destination> {
    let d = |id: &str, label: &str, icon, count| Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        count,
        selected: app.destination.as_deref() == Some(id),
        unavailable: None,
    };
    vec![
        d(
            "approvals",
            "Approvals",
            &kit_glyphs::SHIELD_CHECK,
            app.approvals,
        ),
        d("inbox", "Inbox", &kit_glyphs::INBOX, app.inbox),
        d("drive", "Drive", &glyphs::FOLDER, None),
        d("settings", "Settings", &kit_glyphs::GEAR, None),
    ]
}

// Why: an open session reads its transcript over the composer's place,
// the composer or the request held there, drawn by the same slot view as
// the live host; the home page is the empty session, the same composer
// centred under the greeting, so the first send is one flight to the dock.
fn reading(app: &FrameApp, t: &'static Tokens, size: SizeClass) -> (El, Option<El>) {
    let talk = &app.talk;
    if matches!(app.frame.main, MainArea::Session(_)) {
        let docked = composer(t, &talk.composer, C_HOST, size, Placement::Docked);
        let slot = slot_view(t, &talk.dock, size, D_HOST, docked);
        return (transcript(t, &talk.transcript, T_HOST, size), Some(slot));
    }
    let centred = composer(t, &talk.composer, C_HOST, size, Placement::Centred);
    (
        empty_session(t, &talk.suggestions, centred, size, apply_c),
        None,
    )
}

pub fn view(app: &FrameApp, cx: &mut Cx<FrameApp>) -> El {
    let t = app.tokens(cx.system_dark());
    // Why: a window reads its width from the frame's own layout; a tour cell
    // names it, so the first frame already lays out for its size class.
    let width = app
        .width
        .or_else(|| cx.layout_with("frame", |r| r[2]))
        .unwrap_or_default();
    let size = app.size.unwrap_or_else(|| SizeClass::from_width(width));
    let open = if size.is_compact() {
        app.drawer.is_open()
    } else {
        app.frame.sidebar_open
    };
    // Why: a compact window stands for a phone, which has no window buttons.
    let window_controls = if size.is_compact() {
        0.0
    } else {
        cx.titlebar_inset()
    };
    // Why: at Regular the inspector is the frame's floating drawer, which
    // Escape and its scrim close on their own; its state is the truth there.
    let inspecting = if size.is_compact() || size.is_wide() {
        app.inspector
    } else {
        app.inspector_drawer.is_open()
    };
    // Why: the tour shows every control the frame has, so each is wired;
    // the switcher, the palette and the full status are other groups' screens
    // and never open here.
    let status = TitleBarStatus {
        instance: app.instance.as_ref(),
        sync: Some(app.sync),
        status_open: false,
        switcher: Some(false),
        palette: Some(false),
        window_controls,
        inspector: app.current().map(|_| inspecting),
        key_review: true,
    };
    let mut bar = app.titlebar.clone();
    bar.sidebar_open = open;
    let destinations = destinations(app);
    let search = TextInput::new(&app.search)
        .label(SEARCH)
        .placeholder(SEARCH_HINT)
        .width(None)
        .on_edit(|s: &mut FrameApp| &mut s.search)
        .build(&t.kit)
        .key("search-field");
    let side = SidebarParts {
        destinations: &destinations,
        search: Some(search),
        filter: None,
        status,
        signed_in: app.titlebar.signed_in,
        open,
        failed: app.list_failed.as_deref(),
    };
    let mut model = app.frame.clone();
    model.sidebar_open = open;
    let (main, docked) = reading(app, t, size);
    let header = app.current().map(|id| {
        let head = HeaderParts {
            state: &app.header,
            session: id,
        };
        session_header(t, &head, size, apply)
    });
    let mut parts = FrameParts::new(
        titlebar(t, &bar, &status, header, size, apply),
        sidebar(t, &app.sidebar, side, size, apply),
        main,
    );
    parts.offers = status.offers();
    parts.composer = docked;
    parts.drawer = app.drawer;
    parts.inspector_drawer = app.inspector_drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = cx.safe_area();
    parts.width = width;
    if inspecting {
        parts.inspector = Some(
            EmptyState::new("inspector-empty", INSPECTOR).build(t),
        );
    }
    let events = FrameEvents {
        send: apply,
        drawer: |s: &mut FrameApp| &mut s.drawer,
        inspector: |s: &mut FrameApp| &mut s.inspector_drawer,
    };
    frame(t, &model, size, parts, events)
}
