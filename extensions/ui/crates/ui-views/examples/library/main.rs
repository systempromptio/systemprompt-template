//! The Drive and Brain pages in each of their states inside the real
//! frame, for headless pictures:
//!   cargo run -p systemprompt-ui-views --example library -- [--brand graphite]
//!       --scene <state> --theme light|dark --snap <png> [--size `WxH`]
//! The size class follows the width `--size` gives. Every other flag goes
//! to Rune's tooling parser, as the desktop host does.

#[path = "../../tests/views_support/fixture.rs"]
mod fixture;
// Why: the frame example's state is the one sidebar fixture every group's
// example draws; this one reads only its sessions and size statics.
#[expect(
    dead_code,
    reason = "the frame example's state is shared whole; this example reads only its sessions"
)]
#[path = "../frame/state.rs"]
mod frame_state;
mod scenes;

use frame_state::{CLASS, WIDTH};
use scenes::{LibraryDemo, LibraryPage, SCENES};
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_screens::frame::{FrameModel, MainArea, ProjectEntry, TitleBarModel};
use systemprompt_ui_views::brain::{BrainHost, BrainIntent, brain_page, fact_detail};
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::drive::{DriveHost, DriveIntent, drive_page, drive_preview};
use systemprompt_ui_views::frame::work::{
    DestinationView, PANE_DEFAULT, Side, SideWant, WorkIntent, WorkPane, WorkSubject, fit,
    sidebar_default, work_pane,
};
use systemprompt_ui_views::frame::{
    FrameEvents, FrameIntent, FrameParts, SidebarParts, SizeClass, TitleBarStatus, frame, sidebar,
    titlebar,
};

const TITLE: &str = "Drive and Brain views";
const SIZE: (f32, f32) = (1280.0, 800.0);

fn frame_send(_: &mut LibraryDemo, _: FrameIntent) {}
fn work_send(_: &mut LibraryDemo, _: WorkIntent) {}
fn drive_send(_: &mut LibraryDemo, _: DriveIntent) {}
fn brain_send(_: &mut LibraryDemo, _: BrainIntent) {}

const DRIVE: DriveHost<LibraryDemo> = DriveHost {
    read: |s| &s.drive,
    search: |s| &mut s.drive_search,
    send: drive_send,
};

const BRAIN: BrainHost<LibraryDemo> = BrainHost {
    search: |s| &mut s.brain_search,
    graph: |s| &mut s.brain.graph,
    send: brain_send,
    subject: |s| &mut s.brain_search,
    field: |s, _| &mut s.brain_search,
    edit_field: |s, _| &mut s.brain_search,
    note: |s| &mut s.brain_search,
    find: |s| &mut s.brain_search,
};

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn view(state: &LibraryDemo, cx: &mut Cx<LibraryDemo>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = CLASS.get().copied().unwrap_or_default();
    let width = WIDTH.get().copied().unwrap_or(SIZE.0);
    let instance = InstanceName::Label("Production".to_owned());
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: Some(&instance),
        sync: Some(SyncLine::Synced {
            ago: Ago::Minutes(2),
        }),
        status_open: false,
        switcher: None,
        palette: None,
        window_controls: if size.is_compact() {
            0.0
        } else {
            cx.titlebar_inset()
        },
        pane: Some(state.pane),
        key_review: true,
    };
    let open = !size.is_compact();
    // Why: the project by name with a path relative to the workspace, so no
    // picture shows a home directory.
    let bar = TitleBarModel {
        sidebar_open: open,
        project: Some(ProjectEntry {
            name: "enterprise-demo".to_owned(),
            directory: "work/enterprise-demo".into(),
        }),
        projects: 1,
        signed_in: true,
    };
    let dest = fixture::destinations(match state.page {
        LibraryPage::Drive => "drive",
        LibraryPage::Brain => "brain",
    });
    let extent = SidebarParts {
        destinations: &dest,
        search: None,
        filter: None,
        status,
        signed_in: true,
        open,
        failed: None,
    };
    let (main, body) = match state.page {
        LibraryPage::Drive => (
            drive_page(t, &state.drive, &state.drive_search, DRIVE, size),
            state
                .drive
                .preview
                .as_ref()
                .map(|p| drive_preview(t, p, size, drive_send)),
        ),
        LibraryPage::Brain => (
            brain_page(t, &state.brain, &state.brain_search, BRAIN, size),
            state
                .brain
                .open
                .as_ref()
                .map(|f| fact_detail(t, f, size, BRAIN)),
        ),
    };
    let mut parts = FrameParts::new(
        titlebar(t, (&bar, &status), None, size, frame_send),
        sidebar(t, &state.frame.sidebar(), extent, size, frame_send),
        main,
    );
    let mut held = WorkPane::new();
    held.open(WorkSubject::Destination(match state.page {
        LibraryPage::Drive => DestinationView::Drive,
        LibraryPage::Brain => DestinationView::Brain,
    }));
    let shown = state.pane && body.is_some();
    parts.pane = body
        .filter(|_| shown)
        .map(|body| work_pane(t, &held, body, size, work_send));
    parts.offers = status.offers();
    parts.drawer = state.drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = cx.safe_area();
    parts.width = width;
    let sidebar_want = SideWant {
        open,
        width: sidebar_default(t),
    };
    let pane_want = SideWant {
        open: shown,
        width: PANE_DEFAULT,
    };
    parts.fit = fit(width, sidebar_want, pane_want, Side::Pane);
    parts.columns = state.columns;
    let model = FrameModel::<&'static str> {
        gated: false,
        sidebar_open: open,
        main: MainArea::Screen(match state.page {
            LibraryPage::Drive => "drive",
            LibraryPage::Brain => "brain",
        }),
    };
    let events = FrameEvents {
        send: frame_send,
        drawer: |s: &mut LibraryDemo| &mut s.drawer,
        work: work_send,
        columns: |s: &mut LibraryDemo| &mut s.columns,
    };
    frame(t, &model, size, parts, events)
}

fn main() {
    let mut brand = Embedded::Systemprompt;
    let mut rest = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--size" {
            let size = args.next().unwrap_or_default();
            if let Some(width) = size.split('x').next().and_then(|w| w.parse::<f32>().ok()) {
                CLASS.get_or_init(|| SizeClass::from_width(width));
                WIDTH.get_or_init(|| width);
            }
            rest.push(arg);
            rest.push(size);
        } else if arg == "--brand" {
            brand = args
                .next()
                .and_then(|id| Embedded::from_id(&id))
                .unwrap_or(brand);
        } else {
            rest.push(arg);
        }
    }
    let theme = UiTheme::embedded(brand);
    install(theme);
    App::new(AppSpec::<LibraryDemo> {
        scenes: SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, LibraryDemo::default, view)
    })
    .args(rest)
    .run();
}
