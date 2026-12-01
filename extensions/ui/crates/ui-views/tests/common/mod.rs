// Shared by the frame tests: a small host that holds the core models, applies
// the intents a press sends, and draws one part of the frame or all of it.

use std::path::PathBuf;

use systemprompt_screens::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_screens::frame::{FrameModel, MainArea, ProjectEntry, TitleBarModel};
use systemprompt_screens::governance::{Ago, InstanceName, SyncFailure, SyncLine};
use systemprompt_screens::session_header::{ChangeSummary, HeaderState, RunPhase, SessionHeader};
use systemprompt_screens::sidebar::{DayBucket, EmptyList, SessionEntry, SidebarModel, SidebarRow};
use systemprompt_screens::store::{IdClock, SessionId};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{
    Cx, El, ElementInfo, Env, Runtime, col, row, text,
};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::frame::work::{
    ColumnDrag, PANE_DEFAULT, Side, SideWant, WorkIntent, fit, sidebar_default,
};
use systemprompt_ui_views::frame::{
    Destination, FrameEvents, FrameIntent, FrameOffers, FrameParts, HeaderParts, SidebarParts,
    SizeClass, TitleBarStatus, admission_reason, frame, session_header, sidebar, titlebar,
};

pub use systemprompt_ui_views::components::theme::rune::motion_gate::Run;

pub const BRAND: Embedded = Embedded::Systemprompt;
pub const DESKTOP: (f32, f32) = (1280.0, 800.0);
pub const PHONE: (f32, f32) = (390.0, 800.0);
const HOME: &str = "Home";
const SIGN_IN: &str = "Sign in";
const PANE: &str = "Working pane";
const COMPOSER: &str = "Composer";
pub const WIDE: (f32, f32) = (1440.0, 900.0);
// The touch target a compact width takes whatever the theme declares.
pub const TOUCH: f32 = 44.0;
pub const LONG: &str =
    "A session title long enough that no sidebar or header could ever show all of it on one line";

pub struct Host {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub ids: Vec<SessionId>,
    pub child: SessionId,
    pub titles: Vec<Option<String>>,
    pub busy: Vec<bool>,
    pub selected: Option<usize>,
    pub empty: Option<EmptyList>,
    pub open: bool,
    pub gated: bool,
    pub header: Option<HeaderState>,
    pub project: Option<ProjectEntry>,
    pub signed_in: bool,
    pub sync: SyncLine,
    pub instance: InstanceName,
    pub intents: Vec<FrameIntent>,
    pub pane: bool,
    pub pane_none: bool,
    pub drawer: Option<DrawerState>,
    pub columns: ColumnDrag,
    pub full_page: bool,
    pub edge_drag: bool,
    pub destinations: Vec<Destination>,
    pub safe_area: [f32; 4],
    pub caption_trailing: f32,
    pub children_of_first: bool,
    pub expanded: bool,
    pub menu: bool,
    pub session_menu: Option<String>,
    pub offers: FrameOffers,
    pub failed: Option<String>,
    pub arrives_on_open: Option<Destination>,
}

impl Host {
    pub fn new(brand: Embedded, dark: bool) -> Self {
        let clock = IdClock::new();
        let ids: Vec<SessionId> = (0..3).map(|_| SessionId::mint(&clock)).collect();
        Self {
            brand,
            dark,
            size: SizeClass::Regular,
            child: SessionId::mint(&clock),
            ids,
            titles: vec![
                Some("Fix the login flow".to_owned()),
                Some("Write the release notes".to_owned()),
                None,
            ],
            busy: vec![false, true, false],
            selected: None,
            empty: None,
            open: true,
            gated: false,
            header: None,
            project: Some(ProjectEntry {
                name: "enterprise-demo".to_owned(),
                directory: PathBuf::from(
                    "/home/someone/work/clients/enterprise/projects/enterprise-demo",
                ),
            }),
            signed_in: true,
            sync: SyncLine::Synced {
                ago: Ago::Minutes(5),
            },
            instance: InstanceName::Label("Production".to_owned()),
            intents: Vec::new(),
            pane: false,
            pane_none: false,
            drawer: None,
            columns: ColumnDrag::default(),
            full_page: false,
            edge_drag: true,
            offers: FrameOffers::ALL,
            failed: None,
            arrives_on_open: None,
            destinations: vec![
                Destination {
                    id: "approvals".to_owned(),
                    label: "Approvals".to_owned(),
                    icon: &kit_glyphs::SHIELD_CHECK,
                    count: Some(3),
                    selected: false,
                    unavailable: None,
                },
                Destination {
                    id: "drive".to_owned(),
                    label: "Drive".to_owned(),
                    icon: &kit_glyphs::INBOX,
                    count: Some(4),
                    selected: false,
                    unavailable: admission_reason(DestinationAdmission::NotAdmitted(
                        NotAdmittedReason::ExtensionNotAdmitted,
                    )),
                },
                Destination {
                    id: "settings".to_owned(),
                    label: "Settings".to_owned(),
                    icon: &kit_glyphs::GEAR,
                    count: None,
                    selected: false,
                    unavailable: None,
                },
            ],
            safe_area: [0.0; 4],
            caption_trailing: 0.0,
            children_of_first: true,
            expanded: false,
            menu: false,
            session_menu: None,
        }
    }

    // A project with `n` sessions, every one titled, split across two days.
    pub fn with_sessions(brand: Embedded, dark: bool, n: usize) -> Self {
        let mut host = Self::new(brand, dark);
        let clock = IdClock::new();
        host.ids = (0..n).map(|_| SessionId::mint(&clock)).collect();
        host.titles = (0..n)
            .map(|i| Some(format!("Session number {i}")))
            .collect();
        host.busy = (0..n).map(|i| i == 1).collect();
        host
    }

    pub fn tokens(&self) -> &'static Tokens {
        UiTheme::embedded(self.brand).tokens(self.dark)
    }

    pub fn ready(&self, i: usize) -> HeaderState {
        HeaderState::Ready(SessionHeader {
            title: self.titles[i].clone(),
            run: if self.busy[i] {
                RunPhase::Busy
            } else {
                RunPhase::Idle
            },
            changes: ChangeSummary {
                additions: 12,
                deletions: 3,
                files: 2,
            },
            reverted: false,
            child: false,
            failed: false,
        })
    }

    pub fn sidebar_model(&self) -> SidebarModel {
        if let Some(why) = self.empty {
            return SidebarModel::Empty(why);
        }
        let mut rows = vec![SidebarRow::Header(DayBucket::Today)];
        for (i, id) in self.ids.iter().enumerate() {
            if i == 2 {
                rows.push(SidebarRow::Header(DayBucket::Yesterday));
            }
            rows.push(SidebarRow::Session(SessionEntry {
                id: id.clone(),
                title: self.titles[i].clone(),
                depth: 0,
                has_children: i == 0 && self.children_of_first,
                expanded: i == 0 && self.expanded,
                selected: self.selected == Some(i),
                busy: self.busy[i],
                last_activity: None,
                notice: None,
                mode: None,
            }));
            if i == 0 && self.children_of_first && self.expanded {
                rows.push(SidebarRow::Session(SessionEntry {
                    id: self.child.clone(),
                    title: Some("A subtask of the first session".to_owned()),
                    depth: 1,
                    has_children: false,
                    expanded: false,
                    selected: false,
                    busy: false,
                    last_activity: None,
                    notice: None,
                    mode: None,
                }));
            }
        }
        SidebarModel::Rows(rows)
    }

    pub fn titlebar_model(&self) -> TitleBarModel {
        TitleBarModel {
            sidebar_open: self.open,
            project: self.project.clone(),
            projects: 2,
            signed_in: self.signed_in,
        }
    }

    pub fn frame_model(&self) -> FrameModel<()> {
        FrameModel {
            gated: self.gated,
            sidebar_open: self.drawer.map_or(self.open, |d| d.is_open()),
            main: self
                .selected
                .map_or(MainArea::Home, |i| MainArea::Session(self.ids[i].clone())),
        }
    }
}

fn state(open: bool) -> DrawerState {
    let mut s = DrawerState::default();
    if open {
        s.open();
    }
    s
}

// The drawers start from the host's flags and, once touched, are their own
// state: Escape and the scrim close them without an intent.
pub fn drawer(host: &mut Host) -> &mut DrawerState {
    let open = host.open;
    host.drawer.get_or_insert_with(|| state(open))
}

pub fn columns(host: &mut Host) -> &mut ColumnDrag {
    &mut host.columns
}

// The host's side of an intent: what the real host does through the harness.
pub fn apply(host: &mut Host, intent: FrameIntent) {
    match &intent {
        FrameIntent::Work(WorkIntent::ToggleSidebar) => {
            drawer(host).toggle();
            host.open = !host.open;
        },
        FrameIntent::Work(WorkIntent::TogglePane) => host.pane = !host.pane,
        FrameIntent::ToggleExpanded(_) => host.expanded = !host.expanded,
        FrameIntent::SelectSession(id) => {
            host.selected = host.ids.iter().position(|known| known == id);
            host.header = host.selected.map(|i| host.ready(i));
        },
        FrameIntent::OpenDestination(_) => {
            if let Some(d) = host.arrives_on_open.take() {
                host.destinations.push(d);
            }
        },
        _ => {},
    }
    host.intents.push(intent);
}

// The frame's side and pane intents land in the same record, as the frame
// intent that carries them.
pub fn work(host: &mut Host, intent: WorkIntent) {
    apply(host, FrameIntent::Work(intent));
}

// The window's width at the host's size class, as the runs draw it.
pub const fn window(size: SizeClass) -> f32 {
    match size {
        SizeClass::Compact => PHONE.0,
        SizeClass::Regular => DESKTOP.0,
        SizeClass::Wide => WIDE.0,
    }
}

pub fn status(host: &Host) -> TitleBarStatus<'_> {
    let o = host.offers;
    TitleBarStatus {
        instance: o.instance.then_some(&host.instance),
        sync: o.status.then_some(host.sync),
        status_open: false,
        switcher: o.project_switcher.then_some(false),
        palette: o.palette.then_some(false),
        window_controls: host.tokens().layout.row_tall,
        pane: (!host.pane_none && o.pane).then_some(host.pane),
        key_review: o.key_review,
    }
}

fn open_header(host: &Host) -> Option<El> {
    let (i, state) = (host.selected?, host.header.as_ref()?);
    let head = HeaderParts {
        state,
        session: &host.ids[i],
    };
    Some(session_header(host.tokens(), &head, host.size, apply))
}

pub fn titlebar_view(host: &Host, _: &mut Cx<Host>) -> El {
    titlebar(
        host.tokens(),
        &host.titlebar_model(),
        &status(host),
        open_header(host),
        host.size,
        apply,
    )
}

fn sidebar_part(host: &Host) -> El {
    let parts = SidebarParts {
        destinations: &host.destinations,
        search: None,
        filter: None,
        status: status(host),
        signed_in: host.signed_in,
        open: host.open,
        failed: host.failed.as_deref(),
    };
    sidebar(
        host.tokens(),
        &host.sidebar_model(),
        parts,
        host.size,
        apply,
    )
}

pub fn sidebar_view(host: &Host, _: &mut Cx<Host>) -> El {
    let drawn = sidebar_part(host);
    // The sidebar fills the width it is given: the drawer at Compact, its
    // column at the default width on a desktop window.
    if host.size.is_compact() {
        return drawn;
    }
    // Why: a view's root fills the window, so the column sits in a row.
    row().w_full().h_full().child(
        col()
            .key("sidebar-column")
            .w(sidebar_default(host.tokens()))
            .h_full()
            .child(drawn),
    )
}

pub fn header_view(host: &Host, _: &mut Cx<Host>) -> El {
    let state = host.header.clone().unwrap_or(HeaderState::Loading);
    let parts = HeaderParts {
        state: &state,
        session: &host.ids[host.selected.unwrap_or(0)],
    };
    session_header(host.tokens(), &parts, host.size, apply)
}

pub fn frame_view(host: &Host, cx: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let main = col().key("home").child(text(HOME));
    let mut parts = FrameParts::new(titlebar_view(host, cx), sidebar_part(host), main);
    parts.gate = host
        .gated
        .then(|| col().key("sign-in").child(text(SIGN_IN)));
    parts.safe_area = host.safe_area;
    parts.caption_trailing = host.caption_trailing;
    parts.width = window(host.size);
    let shown = host.pane && !host.pane_none;
    parts.fit = fit(
        parts.width,
        SideWant {
            open: host.open,
            width: sidebar_default(t),
        },
        SideWant {
            open: shown,
            width: PANE_DEFAULT,
        },
        Side::Pane,
    );
    parts.columns = host.columns;
    parts.full_page = host.full_page;
    parts.drawer = host.drawer.unwrap_or_else(|| state(host.open));
    parts.drawer_edge_drag = host.edge_drag;
    parts.offers = host.offers;
    parts.composer = Some(
        col()
            .key("composer")
            .min_h(t.layout.row_tall)
            .child(text(COMPOSER)),
    );
    parts.pane = shown.then(|| col().key("pane-body").child(text(PANE)));
    let events = FrameEvents {
        send: apply,
        drawer,
        work,
        columns,
    };
    frame(t, &host.frame_model(), host.size, parts, events)
}

pub type View = fn(&Host, &mut Cx<Host>) -> El;

pub fn run(host: Host, view: View, size: (f32, f32)) -> Runtime<Host> {
    let dark = host.dark;
    let mut rt = Runtime::new(host, view, size, Env::new(dark, 2.0));
    rt.frame(0.0);
    rt
}

// Every brand in light and dark.
pub fn matrix() -> impl Iterator<Item = (Embedded, bool)> {
    Embedded::ALL
        .into_iter()
        .flat_map(|brand| [(brand, false), (brand, true)])
}

pub fn find(rt: &Runtime<Host>, key: &str) -> ElementInfo {
    let all = rt.elements();
    all.iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .cloned()
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

// The element whose tree path ends with `suffix`, for keys that repeat.
pub fn at(rt: &Runtime<Host>, suffix: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.path.ends_with(suffix) && !e.exiting)
        .unwrap_or_else(|| panic!("no element at {suffix}"))
}

pub fn has(rt: &Runtime<Host>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

pub fn height(e: &ElementInfo) -> f32 {
    e.rect[3]
}

pub fn width(e: &ElementInfo) -> f32 {
    e.rect[2]
}

// Every focusable element in tree order must also be in reading order: top
// to bottom, then leading to trailing within a line.
pub fn assert_focus_in_visual_order(rt: &Runtime<Host>) {
    let stops: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
        .collect();
    for pair in stops.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let same_line = (a.rect[1] - b.rect[1]).abs() < height(a).min(height(b)) / 2.0;
        let in_order = if same_line {
            a.rect[0] <= b.rect[0]
        } else {
            a.rect[1] < b.rect[1]
        };
        assert!(
            in_order,
            "focus goes from {:?} to {:?} against the reading order",
            a.key, b.key
        );
    }
}

// Every interactive element has a role and a label.
pub fn assert_labelled(rt: &Runtime<Host>) {
    for e in rt.elements().into_iter().filter(|e| e.focusable) {
        assert!(!e.role.is_empty(), "{:?} has no role", e.key);
        assert!(
            e.label.as_deref().is_some_and(|l| !l.is_empty()),
            "{:?} has no label",
            e.key
        );
    }
}

// Nothing animates on the first frame.
pub fn assert_still(rt: &Runtime<Host>) {
    // Loops (the running pulse) are meant to move from the start.
    let moving: Vec<_> = rt
        .elements()
        .into_iter()
        // The ambient wash drifts by design (05-native-feel section 4).
        .filter(|e| e.moving && e.loop_phase.is_none() && !e.path.contains("ambient-wash"))
        .map(|e| e.path)
        .collect();
    assert!(moving.is_empty(), "moving on the first frame: {moving:?}");
}

pub const FAILED: SyncLine = SyncLine::Failed {
    kind: SyncFailure::Unreachable,
    ago: Ago::JustNow,
};

// Whether the node keyed `key` in the accessibility tree is checked:
// `None` when it carries neither state.
pub fn checked(rt: &Runtime<Host>, key: &str) -> Option<bool> {
    fn node<'a>(v: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
        if v.get("key").and_then(serde_json::Value::as_str) == Some(key) {
            return Some(v);
        }
        v.get("children")?
            .as_array()?
            .iter()
            .find_map(|c| node(c, key))
    }
    let tree = rt.accessibility_json();
    let states = node(&tree, key)
        .unwrap_or_else(|| panic!("no node keyed {key}"))
        .get("states")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let has = |s: &str| states.iter().any(|v| v.as_str() == Some(s));
    if has("checked") {
        Some(true)
    } else if has("unchecked") {
        Some(false)
    } else {
        None
    }
}
