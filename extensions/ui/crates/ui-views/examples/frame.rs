//! The frame views in each of their states, for headless pictures:
//!   cargo run -p systemprompt-ui-views --example frame -- [--brand graphite]
//!       --scene <state> --theme light|dark --snap <png> [--size WxH]
//! Every other flag goes to Rune's tooling parser, as the desktop host does.

use std::path::PathBuf;

use systemprompt_device::view::SyncErrorKind;
use systemprompt_engine::store::{DiffSummary, IdClock, SessionId};
use systemprompt_harness::client::screen::frame::{
    FrameModel, MainArea, ProjectEntry, TitleBarModel,
};
use systemprompt_harness::client::screen::governance::{Ago, InstanceName, SyncLine};
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase, SessionHeader};
use systemprompt_harness::client::screen::sidebar::{
    DayBucket, EmptyList, SessionEntry, SidebarModel, SidebarRow,
};
use systemprompt_ui_views::components::empty_state::EmptyState;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Cx, El};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current, install};
use systemprompt_ui_views::frame::{
    FrameIntent, FrameParts, SizeClass, TitleBarStatus, frame, session_header, sidebar, titlebar,
};

const TITLE: &str = "Frame views";
const SIZE: (f32, f32) = (1280.0, 800.0);
const HOME: &str = "Home";
const LONG: &str =
    "A session title long enough that neither the sidebar nor the header can show all of it";

struct State {
    ids: Vec<SessionId>,
    titles: Vec<Option<String>>,
    selected: Option<usize>,
    empty: Option<EmptyList>,
    open: bool,
    header: Option<HeaderState>,
    project: Option<ProjectEntry>,
    sync: SyncLine,
    compact: bool,
}

impl Default for State {
    fn default() -> Self {
        let clock = IdClock::new();
        Self {
            ids: (0..5).map(|_| SessionId::mint(&clock)).collect(),
            titles: [
                "Fix the login flow",
                "Write the release notes",
                "Review the sync errors",
                "Plan the phone build",
            ]
            .into_iter()
            .map(|t| Some(t.to_owned()))
            .chain([None])
            .collect(),
            selected: None,
            empty: None,
            open: true,
            header: None,
            project: Some(ProjectEntry {
                name: "enterprise-demo".to_owned(),
                directory: PathBuf::from(
                    "/home/someone/work/clients/enterprise/projects/enterprise-demo",
                ),
            }),
            sync: SyncLine::Synced {
                ago: Ago::Minutes(5),
            },
            compact: false,
        }
    }
}

impl State {
    fn select(&mut self, i: usize) {
        self.selected = Some(i);
        self.header = Some(HeaderState::Ready(SessionHeader {
            title: self.titles[i].clone(),
            run: if i == 1 {
                RunPhase::Busy
            } else {
                RunPhase::Idle
            },
            changes: DiffSummary {
                additions: 42,
                deletions: 7,
                files: 3,
            },
            reverted: false,
            child: false,
            failed: false,
        }));
    }

    fn sidebar(&self) -> SidebarModel {
        if let Some(why) = self.empty {
            return SidebarModel::Empty(why);
        }
        let mut rows = vec![SidebarRow::Header(DayBucket::Today)];
        for (i, id) in self.ids.iter().enumerate() {
            if i == 3 {
                rows.push(SidebarRow::Header(DayBucket::PreviousWeek));
            }
            rows.push(SidebarRow::Session(SessionEntry {
                id: id.clone(),
                title: self.titles[i].clone(),
                depth: u8::from(i == 2),
                has_children: i == 1,
                expanded: i == 1,
                selected: self.selected == Some(i),
                busy: i == 1,
            }));
        }
        SidebarModel::Rows(rows)
    }
}

fn apply(state: &mut State, intent: FrameIntent) {
    match intent {
        FrameIntent::ToggleSidebar => state.open = !state.open,
        FrameIntent::SelectSession(id) => {
            if let Some(i) = state.ids.iter().position(|known| *known == id) {
                state.select(i);
            }
        },
        _ => {},
    }
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    let t = current().tokens(cx.system_dark());
    let size = if state.compact {
        SizeClass::Compact
    } else {
        SizeClass::Regular
    };
    let instance = InstanceName::Label("Production".to_owned());
    let status = TitleBarStatus {
        instance: Some(&instance),
        sync: state.sync,
        window_controls: cx.titlebar_inset(),
    };
    let bar = TitleBarModel {
        sidebar_open: state.open,
        project: state.project.clone(),
        projects: 2,
        signed_in: true,
    };
    let main = match state.selected {
        Some(i) => session_header(
            t,
            state.header.as_ref().unwrap_or(&HeaderState::Loading),
            &state.ids[i],
            size,
            apply,
        ),
        None => EmptyState::new("home", HOME).build(t),
    };
    let model = FrameModel::<()> {
        gated: false,
        sidebar_open: state.open,
        main: state
            .selected
            .map_or(MainArea::Home, |i| MainArea::Session(state.ids[i].clone())),
    };
    let parts = FrameParts {
        titlebar: titlebar(t, &bar, &status, size, apply),
        sidebar: sidebar(t, &state.sidebar(), state.open, size, apply),
        main,
        gate: None,
    };
    frame(t, &model, size, parts)
}

type Scene = (&'static str, fn(&mut State));

const SCENES: &[Scene] = &[
    ("default", |_| {}),
    ("selected", |s| s.select(1)),
    ("header-loading", |s| {
        s.select(0);
        s.header = Some(HeaderState::Loading);
    }),
    ("header-missing", |s| {
        s.select(0);
        s.header = Some(HeaderState::Missing);
    }),
    ("loading", |s| s.empty = Some(EmptyList::Loading)),
    ("no-sessions", |s| s.empty = Some(EmptyList::NoSessions)),
    ("no-matches", |s| s.empty = Some(EmptyList::NoMatches)),
    ("collapsed", |s| {
        s.open = false;
        s.select(0);
    }),
    ("sync-failed", |s| {
        s.sync = SyncLine::Failed {
            kind: SyncErrorKind::Unreachable,
            ago: Ago::Minutes(2),
        }
    }),
    ("empty-project", |s| {
        s.project = None;
        s.empty = Some(EmptyList::NoSessions);
    }),
    ("long-names", |s| {
        s.titles[0] = Some(LONG.to_owned());
        if let Some(project) = s.project.as_mut() {
            project.name = "a-project-with-a-very-long-name-indeed".to_owned();
            project.directory = PathBuf::from(format!(
                "/home/someone/{}/enterprise-demo",
                "nested/".repeat(12)
            ));
        }
        s.select(0);
    }),
    ("compact", |s| {
        s.compact = true;
        s.sync = SyncLine::Failed {
            kind: SyncErrorKind::Refused,
            ago: Ago::JustNow,
        };
    }),
];

fn main() {
    let mut brand = Embedded::Systemprompt;
    let mut rest = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--brand" {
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
    App::new(AppSpec::<State> {
        scenes: SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, State::default, view)
    })
    .args(rest)
    .run();
}
