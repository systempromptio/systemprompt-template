//! The frame drawn from the host's state on the frame's layout: the title
//! bar, the sidebar with its destinations, the session header over the
//! reading column or the home page, a stand-in composer and the inspector.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_ui_views::components::empty_state::EmptyState;
use systemprompt_ui_views::components::surface::{Elevation, Surface};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col, text};
use systemprompt_ui_views::components::theme::rune_kit::{TextInput, glyphs};
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameParts, SidebarParts, SizeClass, TitleBarStatus, frame, home,
    session_header, sidebar, titlebar,
};

use super::{FrameApp, apply};

const INSPECTOR: &str = "Session details";
const INSPECTOR_BODY: &str = "Files, tools and costs for the open session appear here.";
const SEARCH: &str = "Search sessions";
const SEARCH_HINT: &str = "Search";
const COMPOSER_HINT: &str = "Ask, or type / for commands";

fn destinations(app: &FrameApp) -> Vec<Destination> {
    let d = |id: &str, label: &str, icon, count| Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        count,
        selected: app.destination.as_deref() == Some(id),
    };
    vec![
        d("approvals", "Approvals", &glyphs::CHECK, app.approvals),
        d("inbox", "Inbox", &glyphs::FILE, app.inbox),
        d("drive", "Drive", &glyphs::FOLDER, None),
        d("settings", "Settings", &glyphs::FIT, None),
    ]
}

// Why: the composer is wave 8's view; this stands in for its dock so the
// states show where it sits and the room it takes.
fn composer(t: &Tokens) -> El {
    Surface::new("composer-placeholder")
        .elevation(Elevation::Floating)
        .child(
            text(COMPOSER_HINT)
                .font(t.kit.ty.ui)
                .color(t.kit.c.text_muted),
        )
        .build(t)
        .w_full()
        .min_h(t.layout.row_tall * 2.0)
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
    let status = TitleBarStatus {
        instance: app.instance.as_ref(),
        sync: app.sync,
        window_controls: cx.titlebar_inset(),
        inspector: app.current().map(|_| app.inspector),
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
    };
    let mut model = app.frame.clone();
    model.sidebar_open = open;
    let main = match &app.frame.main {
        MainArea::Session(_) => col().key("transcript"),
        _ => home(t),
    };
    let mut parts = FrameParts::new(
        titlebar(t, &bar, &status, size, apply),
        sidebar(t, &app.sidebar, side, size, apply),
        main,
    );
    if let Some(id) = app.current() {
        parts.header = Some(session_header(t, &app.header, id, size, apply));
    }
    parts.composer = Some(composer(t));
    parts.drawer = app.drawer;
    parts.inspector_drawer = app.inspector_drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = cx.safe_area();
    parts.width = width;
    if app.inspector {
        parts.inspector = Some(
            EmptyState::new("inspector-empty", INSPECTOR)
                .description(INSPECTOR_BODY)
                .build(t),
        );
    }
    let events = FrameEvents {
        send: apply,
        drawer: |s: &mut FrameApp| &mut s.drawer,
        inspector: |s: &mut FrameApp| &mut s.inspector_drawer,
    };
    frame(t, &model, size, parts, events)
}
