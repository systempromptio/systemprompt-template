//! The frame with the conversation inside it, in each of their states, for
//! headless pictures:
//!   cargo run -p systemprompt-ui-views --example frame -- [--brand graphite]
//!       --scene <state> --theme light|dark --snap <png> [--size `WxH`]
//! The size class follows the width `--size` gives (Compact under 600,
//! Wide from 1280). Every other flag goes to Rune's tooling parser, as the
//! desktop host does.

#[path = "../../tests/conv/fixture.rs"]
#[expect(clippy::expect_used, reason = "the tests' fixture fails by panicking")]
mod fixture;
mod scenes;
mod state;

use scenes::{FrameExample, SCENES, c_apply, frame_apply, t_apply};
use state::{CLASS, WIDTH};
use systemprompt_screens::governance::InstanceName;
use systemprompt_ui_screens::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_ui_screens::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_ui_screens::session_header::HeaderState;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El};
use systemprompt_ui_views::components::theme::rune_kit::{TextInput, glyphs};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::composer::{
    ComposerHost, EmptyParts, Placement, composer, empty_session_with,
};
use systemprompt_ui_views::frame::work::{
    PANE_DEFAULT, Side, SideWant, WorkIntent, fit, sidebar_default,
};
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameIntent, FrameParts, HeaderParts, SidebarParts, SizeClass,
    TitleBarStatus, admission_reason, frame, session_header, sidebar, titlebar,
};
use systemprompt_ui_views::transcript::{TranscriptHost, transcript};

const TITLE: &str = "Frame views";
const SIZE: (f32, f32) = (1280.0, 800.0);
const SEARCH: &str = "Search sessions";
const SEARCH_HINT: &str = "Search";

const T_HOST: TranscriptHost<FrameExample> = TranscriptHost {
    read: |s| &s.transcript,
    write: |s| &mut s.transcript,
    send: t_apply,
};

const C_HOST: ComposerHost<FrameExample> = ComposerHost {
    state: |s| &mut s.composer,
    send: c_apply,
    offers: systemprompt_ui_views::composer::ComposerOffers::ALL,
};

const IDEAS: [&str; 3] = [
    "Review the open pull request",
    "Explain this project",
    "Fix the failing test",
];

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn view(demo: &FrameExample, cx: &mut Cx<FrameExample>) -> El {
    let t = current().tokens(cx.system_dark());
    let state = &demo.frame;
    let size = if state.compact {
        SizeClass::Compact
    } else {
        CLASS.get().copied().unwrap_or_default()
    };
    // Why: on a phone the drawer's own state says whether it is open: Escape
    // and the scrim close it without an intent.
    let open = if size.is_compact() {
        state.drawer.is_open()
    } else {
        state.open
    };
    let instance = InstanceName::Label("Production".to_owned());
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: Some(&instance),
        sync: Some(state.sync),
        status_open: false,
        switcher: Some(false),
        palette: Some(false),
        // Why: a compact picture stands for a phone, which has no window
        // buttons; a headless run reports the macOS ones at every width.
        window_controls: if size.is_compact() {
            0.0
        } else {
            cx.titlebar_inset()
        },
        pane: None,
        key_review: true,
    };
    let bar = TitleBarModel {
        sidebar_open: open,
        project: state.project.clone(),
        projects: 2,
        signed_in: true,
    };
    let destinations = destinations();
    let extent = SidebarParts {
        destinations: &destinations,
        search: Some(
            TextInput::new(&state.search)
                .label(SEARCH)
                .placeholder(SEARCH_HINT)
                .width(None)
                .on_edit(|s: &mut FrameExample| &mut s.frame.search)
                .build(&t.kit)
                .key("search-field"),
        ),
        filter: None,
        status,
        signed_in: true,
        open,
        failed: None,
    };
    let model = FrameModel::<()> {
        gated: false,
        sidebar_open: open,
        main: state
            .selected
            .map_or(MainArea::Home, |i| MainArea::Session(state.ids[i].clone())),
    };
    let main = if state.selected.is_some() {
        transcript(t, &demo.transcript, T_HOST, size)
    } else {
        let centred = composer(t, &demo.composer, C_HOST, size, Placement::Centred);
        let ideas = IDEAS.map(str::to_owned);
        let around = EmptyParts {
            project: Some("workspace".to_owned()),
            branch: Some("next".to_owned()),
            agent: Some("developer_agent".to_owned()),
            ..EmptyParts::default()
        };
        empty_session_with(t, &ideas, centred, (size, c_apply), &around)
    };
    let head = state.selected.map(|i| {
        let head = HeaderParts {
            locale: systemprompt_ui_views::components::locale::Locale::En,
            state: state.header.as_ref().unwrap_or(&HeaderState::Loading),
            session: &state.ids[i],
        };
        session_header(t, &head, size, frame_apply)
    });
    let mut parts = FrameParts::new(
        titlebar(t, (&bar, &status), head, size, frame_apply),
        sidebar(t, &state.sidebar(), extent, size, frame_apply),
        main,
    );
    if state.selected.is_some() {
        parts.composer = Some(composer(t, &demo.composer, C_HOST, size, Placement::Docked));
    }
    parts.drawer = state.drawer;
    parts.reduced_motion = cx.is_reduced_motion() || demo.reduced;
    parts.safe_area = cx.safe_area();
    parts.width = WIDTH.get().copied().unwrap_or(SIZE.0);
    let sidebar_want = SideWant {
        open,
        width: sidebar_default(t),
    };
    let pane_want = SideWant {
        open: false,
        width: PANE_DEFAULT,
    };
    parts.fit = fit(parts.width, sidebar_want, pane_want, Side::Pane);
    parts.columns = state.columns;
    let events = FrameEvents {
        send: frame_apply,
        drawer: |s: &mut FrameExample| &mut s.frame.drawer,
        work: |s: &mut FrameExample, intent: WorkIntent| frame_apply(s, FrameIntent::Work(intent)),
        columns: |s: &mut FrameExample| &mut s.frame.columns,
    };
    frame(t, &model, size, parts, events)
}

fn destinations() -> Vec<Destination> {
    let d = |id: &str, label: &str, icon, count| Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        count,
        selected: false,
        unavailable: None,
    };
    // Why: the demo instance has no Drive extension, so Drive is shown
    // muted with its reason rather than hidden (native bar N11).
    let drive = Destination {
        unavailable: admission_reason(DestinationAdmission::NotAdmitted(
            NotAdmittedReason::ExtensionNotAdmitted,
        )),
        ..d("drive", "Drive", &glyphs::FOLDER, None)
    };
    vec![
        d("approvals", "Approvals", &kit_glyphs::SHIELD_CHECK, Some(2)),
        d("inbox", "Inbox", &kit_glyphs::INBOX, Some(5)),
        drive,
        d("settings", "Settings", &kit_glyphs::GEAR, None),
    ]
}

fn main() {
    let mut brand = Embedded::Systemprompt;
    let mut rest = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--size" {
            let size = args.next().unwrap_or_default();
            let width = size.split('x').next().and_then(|w| w.parse::<f32>().ok());
            if let Some(width) = width {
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
    App::new(AppSpec::<FrameExample> {
        scenes: SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, FrameExample::default, view)
    })
    .args(rest)
    .run();
}
