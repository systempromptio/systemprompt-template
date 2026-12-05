//! The docks and pickers in each of their states, inside the real frame
//! with the transcript and composer behind them, for headless pictures:
//!   cargo run -p systemprompt-ui-views --example docks -- [--brand graphite]
//!       --scene <state> --theme light|dark --snap <png> [--size `WxH`]
//! The size class follows the width `--size` gives. Every other flag goes to
//! Rune's tooling parser, as the desktop host does.

mod data;
#[path = "../../tests/conv/fixture.rs"]
#[expect(
    dead_code,
    clippy::expect_used,
    reason = "the tests' fixture, of which this one uses part, fails by panicking"
)]
mod fixture;
#[path = "../frame/state.rs"]
#[expect(
    dead_code,
    reason = "the frame example's state, of which this one uses part"
)]
mod frame_state;
mod scenes;

use frame_state::{CLASS, WIDTH};
use systemprompt_screens::governance::InstanceName;
use systemprompt_ui_screens::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_ui_screens::session_header::HeaderState;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El, col};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerState, Placement, composer,
};
use systemprompt_ui_views::docks::{DockHost, DockIntent, DockState, slot_view};
use systemprompt_ui_views::frame::work::{
    PANE_DEFAULT, Side, SideWant, WorkIntent, fit, sidebar_default,
};
use systemprompt_ui_views::frame::{
    FrameEvents, FrameIntent, FrameParts, HeaderParts, SidebarParts, SizeClass, TitleBarStatus,
    frame, session_header, sidebar, titlebar,
};
use systemprompt_ui_views::pickers::{
    PickerHost, PickerIntent, PickerList, PickerParts, PickerState, picker,
};
use systemprompt_ui_views::transcript::{
    TranscriptHost, TranscriptIntent, TranscriptState, transcript,
};

const TITLE: &str = "Docks and pickers";
const SIZE: (f32, f32) = (1280.0, 800.0);

struct DocksDemo {
    frame: frame_state::FrameDemo,
    transcript: TranscriptState,
    composer: ComposerState,
    dock: DockState,
    picker: PickerState,
    list: PickerList,
}

impl Default for DocksDemo {
    fn default() -> Self {
        Self {
            frame: frame_state::FrameDemo::default(),
            transcript: TranscriptState::default(),
            composer: ComposerState::default(),
            dock: DockState::default(),
            picker: PickerState::default(),
            list: PickerList::Loading,
        }
    }
}

fn frame_apply(s: &mut DocksDemo, intent: FrameIntent) {
    frame_state::apply(&mut s.frame, intent);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
fn t_apply(s: &mut DocksDemo, intent: TranscriptIntent) {
    s.transcript.apply(&intent);
}

fn c_apply(_: &mut DocksDemo, _: ComposerIntent) {}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
fn d_apply(s: &mut DocksDemo, intent: DockIntent) {
    s.dock.apply(&intent);
}

fn p_apply(s: &mut DocksDemo, intent: PickerIntent) {
    if let PickerIntent::Choose(id) = intent {
        s.composer.model = Some(id.0);
    }
}

const T_HOST: TranscriptHost<DocksDemo> = TranscriptHost {
    read: |s| &s.transcript,
    write: |s| &mut s.transcript,
    send: t_apply,
};

const C_HOST: ComposerHost<DocksDemo> = ComposerHost {
    state: |s| &mut s.composer,
    send: c_apply,
    offers: systemprompt_ui_views::composer::ComposerOffers::ALL,
};

const D_HOST: DockHost<DocksDemo> = DockHost {
    state: |s| &mut s.dock,
    send: d_apply,
};

const P_HOST: PickerHost<DocksDemo> = PickerHost {
    state: |s| &mut s.picker,
    send: p_apply,
};

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn view(state: &DocksDemo, cx: &mut Cx<DocksDemo>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = CLASS.get().copied().unwrap_or_default();
    let width = WIDTH.get().copied().unwrap_or(SIZE.0);
    let f = &state.frame;
    let open = if size.is_compact() {
        f.drawer.is_open()
    } else {
        f.open
    };
    let instance = InstanceName::Label("Production".to_owned());
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: Some(&instance),
        sync: Some(f.sync),
        status_open: false,
        switcher: Some(false),
        palette: Some(false),
        window_controls: cx.titlebar_inset(),
        pane: None,
        key_review: true,
    };
    let bar = TitleBarModel {
        sidebar_open: open,
        project: f.project.clone(),
        projects: 2,
        signed_in: true,
    };
    let extent = SidebarParts {
        destinations: &[],
        search: None,
        filter: None,
        status,
        signed_in: true,
        open,
        failed: None,
    };
    let model = FrameModel::<()> {
        gated: false,
        sidebar_open: open,
        main: MainArea::Session(f.ids[0].clone()),
    };
    let safe = cx.safe_area();
    let head = HeaderParts {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        state: f.header.as_ref().unwrap_or(&HeaderState::Loading),
        session: &f.ids[0],
    };
    let head = session_header(t, &head, size, frame_apply);
    let mut parts = FrameParts::new(
        titlebar(t, (&bar, &status), Some(head), size, frame_apply),
        sidebar(t, &f.sidebar(), extent, size, frame_apply),
        transcript(t, &state.transcript, T_HOST, size),
    );
    let docked = composer(t, &state.composer, C_HOST, size, Placement::Docked);
    parts.composer = Some(slot_view(t, &state.dock, size, D_HOST, docked));
    parts.drawer = f.drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    parts.safe_area = safe;
    parts.width = width;
    let sidebar_want = SideWant {
        open,
        width: sidebar_default(t),
    };
    let pane_want = SideWant {
        open: false,
        width: PANE_DEFAULT,
    };
    parts.fit = fit(width, sidebar_want, pane_want, Side::Pane);
    parts.columns = f.columns;
    let events = FrameEvents {
        send: frame_apply,
        drawer: |s: &mut DocksDemo| &mut s.frame.drawer,
        work: |s: &mut DocksDemo, intent: WorkIntent| frame_apply(s, FrameIntent::Work(intent)),
        columns: |s: &mut DocksDemo| &mut s.frame.columns,
    };
    let pick = PickerParts {
        list: &state.list,
        size,
        width,
        inset: safe[2].max(cx.keyboard_inset()),
    };
    col()
        .key("window")
        .w_full()
        .h_full()
        .child(frame(t, &model, size, parts, events))
        .children(picker(t, &state.picker, pick, P_HOST))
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
    App::new(AppSpec::<DocksDemo> {
        scenes: scenes::SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, DocksDemo::default, view)
    })
    .args(rest)
    .run();
}
