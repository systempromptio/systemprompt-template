// Shared by the transcript and composer tests, which run as one binary: a
// host holding the session state both views read, drawn inside the real
// frame (title bar, sidebar, header and reading column) so every check sees
// the views where they live; a fixture conversation built from core's
// models; and the checks every state runs.

pub mod fixture;

use systemprompt_screens::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_screens::governance::{Ago, SyncLine};
use systemprompt_screens::session_header::{ChangeSummary, HeaderState, RunPhase, SessionHeader};
use systemprompt_screens::sidebar::{DayBucket, SessionEntry, SidebarModel, SidebarRow};
use systemprompt_screens::store::{IdClock, SessionId};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::size_class::SizeClass;
use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Env, Runtime};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerOffers, ComposerState, EmptyParts, Placement, composer,
    empty_session_with,
};
use systemprompt_ui_views::frame::work::{
    ColumnDrag, PANE_DEFAULT, Side, SideWant, WorkIntent, fit, sidebar_default,
};
use systemprompt_ui_views::frame::{
    FrameEvents, FrameIntent, FrameParts, HeaderParts, SidebarParts, TitleBarStatus, frame,
    session_header, sidebar, titlebar,
};
use systemprompt_ui_views::transcript::{
    TranscriptHost, TranscriptIntent, TranscriptState, transcript,
};

use fixture::{Convo, Reply, text};

pub use systemprompt_ui_views::components::theme::rune::motion_gate::Run;

pub const BRAND: Embedded = Embedded::Systemprompt;
pub const PHONE: (f32, f32) = (390.0, 844.0);
pub const DESKTOP: (f32, f32) = (1024.0, 768.0);
pub const WIDE: (f32, f32) = (1600.0, 960.0);
pub const TITLE: &str = "Fix the login flow";
pub const MODEL: &str = "claude-sonnet";
// The least side of anything pressable on a phone, whatever the brand's
// density.
pub const TOUCH: f32 = 44.0;

pub struct SessionHost {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub width: f32,
    pub session: SessionId,
    pub transcript: TranscriptState,
    pub composer: ComposerState,
    pub empty: bool,
    pub empty_running: bool,
    pub safe_area: [f32; 4],
    pub drawer: DrawerState,
    pub pane: bool,
    pub columns: ColumnDrag,
    pub suggestions: Vec<String>,
    pub sync: SyncLine,
    pub title: String,
    pub t_intents: Vec<TranscriptIntent>,
    pub c_intents: Vec<ComposerIntent>,
    pub f_intents: Vec<FrameIntent>,
    pub offers: ComposerOffers,
}

impl SessionHost {
    pub fn new(brand: Embedded, dark: bool) -> Self {
        Self {
            brand,
            dark,
            size: SizeClass::Regular,
            width: DESKTOP.0,
            session: SessionId::mint(&IdClock::new()),
            transcript: fixture::ready(),
            composer: ComposerState {
                model: Some(MODEL.to_owned()),
                tokens: Some(24_630),
                ..ComposerState::default()
            },
            empty: false,
            empty_running: false,
            safe_area: [0.0; 4],
            drawer: DrawerState::default(),
            pane: false,
            columns: ColumnDrag::default(),
            suggestions: vec![
                "Review the open pull request".to_owned(),
                "Explain this project".to_owned(),
                "Fix the failing test".to_owned(),
            ],
            sync: SyncLine::Synced {
                ago: Ago::Minutes(5),
            },
            title: TITLE.to_owned(),
            t_intents: Vec::new(),
            c_intents: Vec::new(),
            f_intents: Vec::new(),
            offers: ComposerOffers::ALL,
        }
    }

    pub fn sized(brand: Embedded, dark: bool, size: (f32, f32)) -> Self {
        let mut host = Self::new(brand, dark);
        host.size = SizeClass::from_width(size.0);
        host.width = size.0;
        host
    }

    pub fn tokens(&self) -> &'static Tokens {
        UiTheme::embedded(self.brand).tokens(self.dark)
    }
}

pub fn apply_t(host: &mut SessionHost, intent: TranscriptIntent) {
    host.transcript.apply(&intent);
    host.t_intents.push(intent);
}

// The host's side of a send: the session takes it and the composer moves to
// the dock.
pub fn apply_c(host: &mut SessionHost, intent: ComposerIntent) {
    if intent == ComposerIntent::Send && host.composer.can_send() {
        host.empty = false;
        host.composer.accepted();
    }
    host.c_intents.push(intent);
}

// The host's side of a frame intent: a pick in the compact drawer closes
// it, a new session is the empty home, and the pane's toggle flips the
// working pane.
pub fn apply_f(host: &mut SessionHost, intent: FrameIntent) {
    match intent {
        FrameIntent::SelectSession(_) => host.drawer.close(),
        FrameIntent::NewSession => host.empty = true,
        FrameIntent::Work(WorkIntent::TogglePane) => host.pane = !host.pane,
        _ => {},
    }
    host.f_intents.push(intent);
}

pub fn read(host: &SessionHost) -> &TranscriptState {
    &host.transcript
}

pub fn write(host: &mut SessionHost) -> &mut TranscriptState {
    &mut host.transcript
}

pub fn draft(host: &mut SessionHost) -> &mut ComposerState {
    &mut host.composer
}

pub const T_HOST: TranscriptHost<SessionHost> = TranscriptHost {
    read,
    write,
    send: apply_t,
};

pub const C_HOST: ComposerHost<SessionHost> = ComposerHost {
    state: draft,
    send: apply_c,
    offers: ComposerOffers::ALL,
};

fn header(title: &str) -> HeaderState {
    HeaderState::Ready(SessionHeader {
        title: Some(title.to_owned()),
        run: RunPhase::Idle,
        changes: ChangeSummary {
            additions: 42,
            deletions: 7,
            files: 3,
        },
        reverted: false,
        child: false,
        failed: false,
    })
}

// Why: an empty session is new, so the list holds it only once it is sent.
fn side(host: &SessionHost) -> SidebarModel {
    if host.empty {
        return SidebarModel::Rows(vec![SidebarRow::Header(DayBucket::Today)]);
    }
    SidebarModel::Rows(vec![
        SidebarRow::Header(DayBucket::Today),
        SidebarRow::Session(SessionEntry {
            id: host.session.clone(),
            title: Some(host.title.clone()),
            depth: 0,
            has_children: false,
            expanded: false,
            selected: true,
            busy: false,
            last_activity: None,
            notice: None,
            mode: None,
        }),
    ])
}

// Why: the composer's optional controls are the host's to leave out, as
// a live host does for what it does not wire.
const fn c_host(host: &SessionHost) -> ComposerHost<SessionHost> {
    ComposerHost {
        offers: host.offers,
        ..C_HOST
    }
}

pub fn session_view(host: &SessionHost, _: &mut Cx<SessionHost>) -> El {
    let t = host.tokens();
    let open = !host.size.is_compact();
    let sync = host.sync;
    let status = TitleBarStatus {
        instance: None,
        sync: Some(sync),
        status_open: false,
        switcher: Some(false),
        palette: Some(false),
        window_controls: 0.0,
        pane: (!host.empty).then_some(host.pane),
        key_review: true,
    };
    let bar = TitleBarModel {
        sidebar_open: open,
        project: None,
        projects: 1,
        signed_in: true,
    };
    let parts = SidebarParts {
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
        main: if host.empty {
            MainArea::Home
        } else {
            MainArea::Session(host.session.clone())
        },
    };
    let main = if host.empty {
        let centred = composer(
            t,
            &host.composer,
            c_host(host),
            host.size,
            Placement::Centred,
        );
        let around = EmptyParts {
            project: Some("workspace".to_owned()),
            hint: Some("Connected to the local instance".to_owned()),
            running: host.empty_running,
            ..EmptyParts::default()
        };
        empty_session_with(t, &host.suggestions, centred, host.size, apply_c, &around)
    } else {
        transcript(t, &host.transcript, T_HOST, host.size)
    };
    let state = header(&host.title);
    let head = (!host.empty).then(|| {
        let head = HeaderParts {
            state: &state,
            session: &host.session,
        };
        session_header(t, &head, host.size, apply_f)
    });
    let mut frame_parts = FrameParts::new(
        titlebar(t, &bar, &status, head, host.size, apply_f),
        sidebar(t, &side(host), parts, host.size, apply_f),
        main,
    );
    if !host.empty {
        frame_parts.composer = Some(composer(
            t,
            &host.composer,
            c_host(host),
            host.size,
            Placement::Docked,
        ));
    }
    frame_parts.safe_area = host.safe_area;
    frame_parts.width = host.width;
    frame_parts.drawer = host.drawer;
    let shown = !host.empty && host.pane;
    frame_parts.fit = fit(
        host.width,
        SideWant {
            open,
            width: sidebar_default(t),
        },
        SideWant {
            open: shown,
            width: PANE_DEFAULT,
        },
        Side::Pane,
    );
    frame_parts.columns = host.columns;
    frame_parts.pane =
        shown.then(|| systemprompt_ui_views::components::theme::rune::col().key("pane-body"));
    let events = FrameEvents {
        send: apply_f,
        drawer: |h: &mut SessionHost| &mut h.drawer,
        work: |h: &mut SessionHost, intent: WorkIntent| apply_f(h, FrameIntent::Work(intent)),
        columns: |h: &mut SessionHost| &mut h.columns,
    };
    frame(t, &model, host.size, frame_parts, events)
}

pub type View = fn(&SessionHost, &mut Cx<SessionHost>) -> El;

pub fn run_at(host: SessionHost, size: (f32, f32)) -> Runtime<SessionHost> {
    let dark = host.dark;
    let mut rt = Runtime::new(host, session_view as View, size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt
}

// Every brand in light and dark, at each size class.
pub fn matrix() -> impl Iterator<Item = (Embedded, bool, (f32, f32))> {
    Embedded::ALL.into_iter().flat_map(|brand| {
        [false, true]
            .into_iter()
            .flat_map(move |dark| [PHONE, DESKTOP, WIDE].map(|size| (brand, dark, size)))
    })
}

// A long session: rows prompts and replies, alternating.
pub fn long(rows: usize) -> Convo {
    let mut c = Convo::new(fixture::NOW - 86_400_000);
    for i in 0..rows / 2 {
        c.user(&format!("Question {i}: what does module {i} do?"), &[]);
        c.reply(Reply::done(
            vec![text(&format!(
                "Module {i} parses the config section {i} and checks its keys."
            ))],
            0,
        ));
    }
    c
}

pub fn find(rt: &Runtime<SessionHost>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

pub fn has(rt: &Runtime<SessionHost>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

pub fn assert_labelled(rt: &Runtime<SessionHost>) {
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
    {
        assert!(!e.role.is_empty(), "{:?} has no role", e.key);
        assert!(
            e.label.as_deref().is_some_and(|l| !l.is_empty()),
            "{:?} at {} has no label",
            e.key,
            e.path
        );
    }
}

// On a phone every pressable meets the touch target on both sides, in
// every brand: a brand's density may shrink the drawing, never the target.
pub fn assert_targets(rt: &Runtime<SessionHost>, t: &Tokens) {
    let min = t.layout.min_hit_target.max(TOUCH) - 0.5;
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting && e.role != "textbox")
    {
        if e.rect[2] < 0.5 {
            continue;
        }
        assert!(
            e.rect[3] >= min && e.rect[2] >= min,
            "{:?} at {} is {}x{}, under the hit target",
            e.key,
            e.path,
            e.rect[2],
            e.rect[3]
        );
    }
}

pub fn assert_still(rt: &Runtime<SessionHost>) {
    let moving: Vec<_> = rt
        .elements()
        .into_iter()
        // Why: a skeleton's sheen is its loop, meant to move from the start.
        .filter(|e| e.moving && e.loop_phase.is_none() && !e.path.contains("/sheen")
            // The ambient wash of the splash and the empty session drifts
            // by design (05-native-feel section 4).
            && !e.path.contains("ambient-wash"))
        .map(|e| e.path)
        .collect();
    assert!(moving.is_empty(), "moving on the first frame: {moving:?}");
}
