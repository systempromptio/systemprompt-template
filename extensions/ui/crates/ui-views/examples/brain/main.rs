//! The Brain page in each of its tabs and states inside the real frame, for
//! headless pictures:
//!   cargo run -p systemprompt-ui-views --example brain -- --scene <state>
//!       --theme light|dark --snap <png> [--size `WxH`]

#[expect(
    dead_code,
    reason = "the views' shared fixture; this example reads only the sidebar's destinations"
)]
#[path = "../../tests/views_support/fixture.rs"]
mod fixture;
#[expect(
    dead_code,
    reason = "the frame example's state is shared whole; this example reads only its sessions"
)]
#[path = "../frame/state.rs"]
mod frame_state;
mod scenes;

use frame_state::{CLASS, WIDTH};
use scenes::{BrainDemo, Mode, SCENES};
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_screens::frame::{FrameModel, MainArea, ProjectEntry, TitleBarModel};
use systemprompt_ui_views::brain::{BrainHost, BrainIntent, brain_page, fact_detail};
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El, col};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::frame::work::{
    DestinationView, PANE_DEFAULT, Side, SideWant, WorkIntent, WorkPane, WorkSubject, fit,
    sidebar_default, work_pane,
};
use systemprompt_ui_views::frame::{
    FrameEvents, FrameIntent, FrameParts, SidebarParts, SizeClass, TitleBarStatus, frame, sidebar,
    titlebar,
};

const TITLE: &str = "Brain";
const SIZE: (f32, f32) = (1440.0, 900.0);

fn frame_send(_: &mut BrainDemo, _: FrameIntent) {}
fn work_send(_: &mut BrainDemo, _: WorkIntent) {}
fn brain_send(_: &mut BrainDemo, _: BrainIntent) {}

const BRAIN: BrainHost<BrainDemo> = BrainHost {
    search: |s| &mut s.search,
    graph: |s| &mut s.brain.graph,
    send: brain_send,
    subject: |s| &mut s.search,
    field: |s, _| &mut s.search,
    edit_field: |s, _| &mut s.search,
    note: |s| &mut s.search,
    find: |s| &mut s.search,
};

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn view(state: &BrainDemo, cx: &mut Cx<BrainDemo>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = CLASS.get().copied().unwrap_or_default();
    let width = WIDTH.get().copied().unwrap_or(SIZE.0);
    let instance = InstanceName::Label("Production".to_owned());
    let pane_open = state.shown != Mode::Centre;
    let status = TitleBarStatus {
        locale: state.brain.locale,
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
        pane: Some(pane_open),
        key_review: true,
    };
    let open = !size.is_compact();
    let bar = TitleBarModel {
        sidebar_open: open,
        project: Some(ProjectEntry {
            name: "enterprise-demo".to_owned(),
            directory: "work/enterprise-demo".into(),
        }),
        projects: 1,
        signed_in: true,
    };
    let dest = fixture::destinations("brain");
    let extent = SidebarParts {
        destinations: &dest,
        search: None,
        filter: None,
        status,
        signed_in: true,
        open,
        failed: None,
    };
    let sidebar_want = SideWant {
        open,
        width: sidebar_default(t),
    };
    let pane_want = SideWant {
        open: pane_open,
        width: PANE_DEFAULT,
    };
    let fitted = fit(width, sidebar_want, pane_want, Side::Pane);
    let page = state.brain.clone();
    let (main, body) = match state.shown {
        Mode::Centre => (brain_page(t, &page, &state.search, BRAIN, size), None),
        Mode::Fact => (
            brain_page(t, &page, &state.search, BRAIN, size),
            page.open.as_ref().map(|f| fact_detail(t, f, size, BRAIN)),
        ),
        Mode::Pane => (
            col().key("chat-placeholder").w_full().h_full(),
            Some(brain_page(t, &page, &state.search, BRAIN, size)),
        ),
    };
    let mut parts = FrameParts::new(
        titlebar(t, (&bar, &status), None, size, frame_send),
        sidebar(t, &state.frame.sidebar(), extent, size, frame_send),
        main,
    );
    let mut held = WorkPane::new();
    held.open(WorkSubject::Destination(DestinationView::Brain));
    parts.pane = body.map(|body| work_pane(t, &held, body, size, work_send));
    parts.offers = status.offers();
    parts.drawer = state.drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = cx.safe_area();
    parts.width = width;
    parts.fit = fitted;
    parts.columns = state.columns;
    let model = FrameModel::<&'static str> {
        gated: false,
        sidebar_open: open,
        main: MainArea::Screen("brain"),
    };
    let events = FrameEvents {
        send: frame_send,
        drawer: |s: &mut BrainDemo| &mut s.drawer,
        work: work_send,
        columns: |s: &mut BrainDemo| &mut s.columns,
    };
    frame(t, &model, size, parts, events)
}

fn main() {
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
        } else {
            rest.push(arg);
        }
    }
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    install(theme);
    App::new(AppSpec::<BrainDemo> {
        scenes: SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, BrainDemo::default, view)
    })
    .args(rest)
    .run();
}
