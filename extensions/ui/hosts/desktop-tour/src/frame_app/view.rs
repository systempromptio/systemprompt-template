//! The frame drawn from the host's state on the frame's layout: the one
//! header row (its side toggles, the app menu, the session header and the
//! working pane's layer in its zones over the columns), the sidebar with the
//! open sessions, Home and the destinations, the session header over the
//! transcript with the composer docked under it (the subject chip over it while
//! the conversation is bound), or the empty session with the composer centred,
//! and the working pane on the right, shared out by the fit rule.

use systemprompt_ui_screens::frame::MainArea;
use systemprompt_ui_views::components::environment::{self, Environment};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::text_field::TextFieldProps;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::composer::{Placement, composer, empty_session};
use systemprompt_ui_views::docks::slot_view;
use systemprompt_ui_views::frame::{
    AppMenu, BarExtras, Destination, FrameEvents, FrameParts, HeaderExtras, HeaderParts,
    ListExtras, SidebarParts, SizeClass, TitleBarStatus, frame, session_header_with,
    sidebar_layered, titlebar_updating,
};
use systemprompt_ui_views::transcript::transcript;

use super::seed_inline::apply_artifact;
use super::session::{C_HOST, D_HOST, T_HOST, apply_c};
use super::work::apply_w;
use super::{FrameApp, apply, work_view};

const SEARCH: &str = "Search sessions";
const SEARCH_HINT: &str = "Search";

const fn app_menu(app: &mut FrameApp) -> &mut bool {
    &mut app.app_menu
}

// Why: the one app menu: in the header row's lead zone, or in the drawer's
// head at Compact. The fixture has no menu bar of its own to cascade.
fn menu(app: &FrameApp) -> AppMenu<FrameApp> {
    AppMenu {
        open: app.app_menu,
        access: app_menu,
        reopen_closed: false,
        bar: None,
    }
}

fn destinations(app: &FrameApp) -> Vec<Destination> {
    let d = |id: &str, label: &str, icon, count| Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        count,
        selected: app.destination.as_deref() == Some(id),
        unavailable: None,
    };
    // Why: the live window's default pins lead (Drive, then the inbox),
    // the rest follow and Settings closes the list.
    vec![
        d("drive", "Drive", &glyphs::FOLDER, None),
        d("inbox", "Inbox", &kit_glyphs::INBOX, app.inbox),
        d(
            "approvals",
            "Approvals",
            &kit_glyphs::SHIELD_CHECK,
            app.approvals,
        ),
        d("settings", "Settings", &kit_glyphs::GEAR, None),
    ]
}

// Why: an open session reads its transcript over the composer's place,
// the composer or the request held there, drawn by the same slot view as
// the live host, with the subject chip over it while the conversation is
// bound; the home page is the empty session, the same composer centred
// under the greeting, so the first send is one flight to the dock.
fn reading(app: &FrameApp, t: &'static Tokens, size: SizeClass) -> (El, Option<El>) {
    let talk = &app.talk;
    if matches!(app.frame.main, MainArea::Session(_)) {
        let docked = composer(t, &talk.composer, C_HOST, size, Placement::Docked);
        let slot = slot_view(t, &talk.dock, size, D_HOST, docked);
        let rows = transcript(t, &talk.transcript, T_HOST, size);
        let Some(chip) = work_view::chip(app, t, size) else {
            return (rows, Some(slot));
        };
        let place = col()
            .key("composer-place")
            .w_full()
            .gap(t.layout.space.xxs)
            .child(chip)
            .child(slot);
        return (rows, Some(place));
    }
    let centred = composer(t, &talk.composer, C_HOST, size, Placement::Centred);
    (
        empty_session(t, &talk.suggestions, centred, size, apply_c),
        None,
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub fn view(app: &FrameApp, cx: &mut Cx<FrameApp>) -> El {
    environment::set(Environment {
        reduced_motion: cx.is_reduced_motion(),
        ..environment::get()
    });
    // Why: a window reads its width from the frame's own layout; a tour cell
    // names it, so the first frame already lays out for its size class.
    let width = app
        .width
        .or_else(|| cx.layout_with("frame", |r| r[2]))
        .unwrap_or_default();
    let size = app.size.unwrap_or_else(|| SizeClass::from_width(width));
    let t = size.tokens(app.tokens(cx.system_dark()));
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
    // Why: the tour shows every control the frame has, so each is wired;
    // the switcher, the palette and the full status are other groups' screens
    // and never open here.
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: app.instance.as_ref(),
        sync: Some(app.sync),
        status_open: false,
        switcher: Some(false),
        palette: Some(false),
        window_controls,
        pane: Some(app.work.side.open),
        key_review: true,
    };
    let mut bar = app.titlebar.clone();
    bar.sidebar_open = open;
    let destinations = destinations(app);
    let search = TextFieldProps::new("search-shell", SEARCH)
        .labelless()
        .placeholder(SEARCH_HINT)
        .input_key("search-field")
        .view(t, &app.search, |s: &mut FrameApp| &mut s.search);
    let extent = SidebarParts {
        destinations: &destinations,
        search: Some(search),
        filter: None,
        status,
        signed_in: app.titlebar.signed_in,
        open,
        failed: app.list_failed.as_deref(),
    };
    let extras = ListExtras {
        open: app.open_sessions(),
        home: matches!(app.frame.main, MainArea::Home),
        app_menu: size.is_compact().then(|| menu(app)),
        ..ListExtras::default()
    };
    let mut layer = Vec::new();
    let drawn = sidebar_layered(
        t,
        (&app.sidebar, extent),
        &extras,
        (size, apply),
        &mut layer,
    );
    let mut model = app.frame.clone();
    model.sidebar_open = open;
    let (main, docked) = reading(app, t, size);
    let header = app.current().map(|id| {
        let head = HeaderParts {
            locale: systemprompt_ui_views::components::locale::Locale::En,
            state: &app.header,
            session: id,
        };
        // Why: the count of the chat's artifacts rides in the header beside
        // the title, as the window's shell draws it.
        let extras = HeaderExtras {
            todos: &[],
            menu: None,
            artifacts: Some((&app.talk.transcript.artifacts, apply_artifact)),
        };
        session_header_with(t, &head, extras, (size, apply), &mut layer)
    });
    // Why: what the window's own buttons take at the bar's trailing edge;
    // a compact window stands for a phone, which has none.
    let caption_trailing = if size.is_compact() {
        0.0
    } else {
        cx.chrome_insets().trailing
    };
    let lead = (!size.is_compact()).then(|| menu(app));
    let fit = work_view::fitted(app, width, open);
    let bar_extras = BarExtras {
        menu: lead.as_ref(),
        update: None,
        centre: None,
        pane: work_view::layers(app, t, size),
        fit: (!size.is_compact()).then_some(fit),
        drag: app.work.columns,
        caption_trailing,
        layer: &mut layer,
    };
    let top = titlebar_updating(t, (&bar, &status), header, bar_extras, (size, apply));
    let mut parts = FrameParts::new(top, drawn, main);
    parts.offers = status.offers();
    parts.composer = docked;
    parts.pane = work_view::pane(app, t, size, &mut layer);
    parts.drawer = app.drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = cx.safe_area();
    parts.width = width;
    parts.fit = fit;
    parts.caption_trailing = caption_trailing;
    parts.columns = app.work.columns;
    parts.layer = layer;
    let events = FrameEvents {
        send: apply,
        drawer: |s: &mut FrameApp| &mut s.drawer,
        work: apply_w,
        columns: |s: &mut FrameApp| &mut s.work.columns,
    };
    frame(t, &model, size, parts, events)
}
