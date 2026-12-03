//! The route stack and the destinations the drawer's foot offers.
//!
//! The root of the stack is a destination (home, a queue, a list); a detail
//! (a conversation, an approval, a run, a document) or a form (a run to start, a schedule to
//! create) is pushed on it. Back pops a pushed page;
//! at the root it does nothing, and the shell opens the drawer instead, so one
//! gesture always means "toward where I came from".
//!
//! The stack keeps the page a pushed page covers drawn under it, so a push
//! slides over it and a pop reveals it, and it holds the back drag: how far
//! the finger has pulled the top page off, with the clocked samples a
//! release reads the finger's velocity from.

use systemprompt_identifiers::{CallId, ContextId, ScheduledJobId};
use systemprompt_ui_components::motion::Flick;
use systemprompt_ui_views::settings::SettingsSection;

/// One screen of the phone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Screen {
    SignIn,
    Home,
    Approvals,
    Approval(CallId),
    Runs,
    Run(ContextId),
    StartRun,
    Schedules,
    NewSchedule,
    // Why: one schedule, pushed over the list.
    Schedule(ScheduledJobId),
    // Why: the credentials a schedule may use, pushed over its form.
    ScheduleCredentials,
    Chat,
    Inbox,
    // Why: one notice, by its id, pushed over the inbox.
    Notice(String),
    Documents,
    Document(String),
    Library,
    LibraryDocument(systemprompt_identifiers::DocumentId),
    Knowledge,
    // Why: one knowledge document, by its id, pushed over the knowledge base.
    KnowledgeDocument(String),
    Preferences,
    // Why: one page of Settings, pushed over the list as any page is.
    Setting(SettingsSection),
    // Why: remote control of a paired desktop; its pages keep their own stack.
    Remote,
}

impl Screen {
    // Why: A pushed page: it has a back control and no drawer toggle.
    #[must_use]
    pub const fn is_pushed(&self) -> bool {
        matches!(
            self,
            Self::Approval(_)
                | Self::Notice(_)
                | Self::Run(_)
                | Self::StartRun
                | Self::NewSchedule
                | Self::Schedule(_)
                | Self::ScheduleCredentials
                | Self::Chat
                | Self::Document(_)
                | Self::Library
                | Self::LibraryDocument(_)
                | Self::Knowledge
                | Self::KnowledgeDocument(_)
                | Self::Setting(_)
        )
    }

    // Why: A pushed page that sits beside its list at Regular. A conversation
    // takes the page whole: home under it is another composer, not a list.
    #[must_use]
    pub const fn beside_its_list(&self) -> bool {
        self.is_pushed() && !matches!(self, Self::Chat)
    }

    // Why: The key the screen's page carries in the tree.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::SignIn => "screen-signin",
            Self::Home => "screen-home",
            Self::Approvals => "screen-approvals",
            Self::Approval(_) => "screen-approval",
            Self::Runs => "screen-runs",
            Self::Run(_) => "screen-run",
            Self::StartRun => "screen-start-run",
            Self::Schedules => "screen-schedules",
            Self::NewSchedule => "screen-new-schedule",
            Self::Schedule(_) => "screen-schedule",
            Self::ScheduleCredentials => "screen-schedule-credentials",
            Self::Chat => "screen-chat",
            Self::Inbox => "screen-inbox",
            Self::Notice(_) => "screen-notice",
            Self::Documents => "screen-documents",
            Self::Document(_) => "screen-document",
            Self::Library => "screen-library",
            Self::LibraryDocument(_) => "screen-library-document",
            Self::Knowledge => "screen-knowledge",
            Self::KnowledgeDocument(_) => "screen-knowledge-document",
            Self::Preferences => "screen-preferences",
            Self::Setting(_) => "screen-setting",
            Self::Remote => "screen-remote",
        }
    }
}

/// A destination at the drawer's foot, in its fixed order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Destination {
    Approvals,
    Inbox,
    Runs,
    Schedules,
    Documents,
    Preferences,
}

impl Destination {
    pub const ALL: [Self; 6] = [
        Self::Approvals,
        Self::Inbox,
        Self::Runs,
        Self::Schedules,
        Self::Documents,
        Self::Preferences,
    ];

    #[must_use]
    pub const fn screen(self) -> Screen {
        match self {
            Self::Approvals => Screen::Approvals,
            Self::Inbox => Screen::Inbox,
            Self::Runs => Screen::Runs,
            Self::Schedules => Screen::Schedules,
            Self::Documents => Screen::Documents,
            Self::Preferences => Screen::Preferences,
        }
    }

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Approvals => "nav-approvals",
            Self::Inbox => "nav-inbox",
            Self::Runs => "nav-runs",
            Self::Schedules => "nav-schedules",
            Self::Documents => "nav-documents",
            Self::Preferences => "nav-preferences",
        }
    }
}

/// The screens open now, the root first, and the back drag in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteStack {
    stack: Vec<Screen>,
    back_drag: Option<Flick>,
}

impl RouteStack {
    #[must_use]
    pub fn new(root: Screen) -> Self {
        Self {
            stack: vec![root],
            back_drag: None,
        }
    }

    // Why: The page the top one covers, while the top one is pushed.
    #[must_use]
    pub fn below(&self) -> Option<&Screen> {
        if self.top().is_pushed() {
            self.stack.iter().rev().nth(1)
        } else {
            None
        }
    }

    // Why: How far the top page is in: 1 in place, less while a back drag pulls
    // it toward the trailing edge.
    #[must_use]
    pub fn shown(&self) -> f32 {
        1.0 - self.back_drag.and_then(|f| f.at()).unwrap_or(0.0)
    }

    #[must_use]
    pub const fn is_dragging_back(&self) -> bool {
        self.back_drag.is_some()
    }

    // Why: The back drag holds the top page `pulled` of the way off (a fraction
    // of the page's width, clamped) at the window clock `clock`.
    pub fn drag_back(&mut self, pulled: f32, clock: f64) {
        if self.top().is_pushed() {
            self.back_drag
                .get_or_insert_with(Flick::default)
                .sample(clock, pulled.clamp(0.0, 1.0));
        }
    }

    // Why: Lets the back drag go at `pulled` and `clock`: true when it completes
    // (where it would be `lookahead` seconds on at its velocity is past
    // halfway), and the caller then pops; false puts the page back.
    pub fn release_back(&mut self, pulled: f32, clock: f64, lookahead: f32) -> bool {
        self.drag_back(pulled, clock);
        self.back_drag
            .take()
            .is_some_and(|flick| flick.completes(lookahead))
    }

    // Why: Ends a back drag without going back (the gesture was taken away).
    pub const fn cancel_back(&mut self) {
        self.back_drag = None;
    }

    #[must_use]
    pub fn top(&self) -> &Screen {
        self.stack.last().unwrap_or(&Screen::SignIn)
    }

    #[must_use]
    pub fn root(&self) -> &Screen {
        self.stack.first().unwrap_or(&Screen::SignIn)
    }

    #[must_use]
    pub const fn depth(&self) -> usize {
        self.stack.len()
    }

    // Why: Pushes a detail; opening the page already on top does nothing.
    pub fn push(&mut self, screen: Screen) {
        if self.top() != &screen {
            self.back_drag = None;
            self.stack.push(screen);
        }
    }

    // Why: Pops a pushed page; false at the root.
    pub fn back(&mut self) -> bool {
        if self.stack.len() > 1 {
            self.back_drag = None;
            self.stack.pop();
            true
        } else {
            false
        }
    }

    // Why: Starts again from `root`, as choosing a destination does.
    pub fn reset(&mut self, root: Screen) {
        self.stack = vec![root];
        self.back_drag = None;
    }
}

// Why: the screens a route text names (a notification's or a link's): the
// destination, and the page over it. The forms are the Android app's
// (`approvals/request/<id>`, `runs/run/<id>`, `documents/document/<id>`,
// `inbox/notification/<id>`), and `<destination>/<id>` as well. An empty
// part or an unknown destination names nothing.
#[must_use]
pub fn parse_route(text: &str) -> Option<(Screen, Option<Screen>)> {
    let text = text.trim();
    let (destination, page) = match text.split_once('/') {
        Some((destination, page)) => (destination, Some(page)),
        None => (text, None),
    };
    // Why: home is the new chat, so `chat` names the agent picker over it.
    if destination == "chat" {
        return page.is_none().then_some((Screen::Home, Some(Screen::Chat)));
    }
    let root = match destination {
        "home" => Screen::Home,
        "approvals" => Screen::Approvals,
        "inbox" => Screen::Inbox,
        "runs" => Screen::Runs,
        "schedules" => Screen::Schedules,
        "documents" => Screen::Documents,
        "preferences" | "settings" => Screen::Preferences,
        "remote" => Screen::Remote,
        _ => return None,
    };
    let Some(page) = page else {
        return Some((root, None));
    };
    let id = page.rsplit_once('/').map_or(page, |(_, id)| id);
    if id.is_empty() {
        return None;
    }
    let top = match root {
        Screen::Approvals => Some(Screen::Approval(CallId::new(id))),
        Screen::Runs => Some(Screen::Run(ContextId::try_new(id).ok()?)),
        Screen::Schedules => Some(Screen::Schedule(ScheduledJobId::new(id))),
        Screen::Documents => Some(Screen::Document(id.to_owned())),
        Screen::Inbox => Some(Screen::Notice(id.to_owned())),
        _ => return None,
    };
    Some((root, top))
}
