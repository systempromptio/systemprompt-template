//! The Drive and Brain pages in each of their states inside the real
//! frame, for headless pictures:
//!   cargo run -p systemprompt-ui-views --example library -- [--brand graphite]
//!       --scene <state> --theme light|dark --snap <png> [--size WxH]
//! The size class follows the width `--size` gives. Every other flag goes
//! to Rune's tooling parser, as the desktop host does.

#[path = "../../tests/library_support/fixture.rs"]
mod fixture;
mod scenes;

use scenes::{CLASS, LibraryDemo, LibraryPage, SCENES, WIDTH};
use systemprompt_harness::client::screen::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_harness::client::screen::governance::{Ago, InstanceName, SyncLine};
use systemprompt_harness::client::screen::sidebar::SidebarModel;
use systemprompt_ui_views::brain::{BrainHost, BrainIntent, brain_page, fact_detail};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::drive::{DriveHost, DriveIntent, drive_page, drive_preview};
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameIntent, FrameParts, SidebarParts, SizeClass, TitleBarStatus,
    frame, sidebar, titlebar,
};

const TITLE: &str = "Drive and Brain views";
const SIZE: (f32, f32) = (1280.0, 800.0);

fn frame_send(_: &mut LibraryDemo, _: FrameIntent) {}
fn drive_send(_: &mut LibraryDemo, _: DriveIntent) {}
fn brain_send(_: &mut LibraryDemo, _: BrainIntent) {}

const DRIVE: DriveHost<LibraryDemo> = DriveHost {
    read: |s| &s.drive,
    search: |s| &mut s.drive_search,
    send: drive_send,
};

const BRAIN: BrainHost<LibraryDemo> = BrainHost {
    search: |s| &mut s.brain_search,
    send: brain_send,
};

fn destinations(page: LibraryPage) -> Vec<Destination> {
    let d = |id: &str, label: &str, icon, count, selected| Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        count,
        selected,
    };
    vec![
        d(
            "approvals",
            "Approvals",
            &kit_glyphs::SHIELD_CHECK,
            Some(1),
            false,
        ),
        d(
            "drive",
            "Drive",
            &glyphs::FOLDER,
            None,
            page == LibraryPage::Drive,
        ),
        d(
            "brain",
            "Brain",
            &glyphs::SPARKLE,
            Some(2),
            page == LibraryPage::Brain,
        ),
        d("settings", "Settings", &kit_glyphs::GEAR, None, false),
    ]
}

fn view(state: &LibraryDemo, cx: &mut Cx<LibraryDemo>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = CLASS.get().copied().unwrap_or_default();
    let width = WIDTH.get().copied().unwrap_or(SIZE.0);
    let instance = InstanceName::Label("Production".to_owned());
    let status = TitleBarStatus {
        instance: Some(&instance),
        sync: SyncLine::Synced {
            ago: Ago::Minutes(2),
        },
        window_controls: if size.is_compact() {
            0.0
        } else {
            cx.titlebar_inset()
        },
        inspector: None,
    };
    let open = !size.is_compact();
    let bar = TitleBarModel {
        sidebar_open: open,
        project: None,
        projects: 1,
        signed_in: true,
    };
    let dest = destinations(state.page);
    let side = SidebarParts {
        destinations: &dest,
        search: None,
        filter: None,
        status,
        signed_in: true,
        open,
    };
    let (main, inspector) = match state.page {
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
                .map(|f| fact_detail(t, f, size, brain_send)),
        ),
    };
    let mut parts = FrameParts::new(
        titlebar(t, &bar, &status, size, frame_send),
        sidebar(t, &SidebarModel::Rows(Vec::new()), side, size, frame_send),
        main,
    );
    parts.inspector = inspector;
    parts.drawer = state.drawer;
    parts.inspector_drawer = state.inspector_drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = cx.safe_area();
    parts.width = width;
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
        inspector: |s: &mut LibraryDemo| &mut s.inspector_drawer,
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
