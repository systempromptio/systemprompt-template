//! The route stack and the destinations the drawer's foot offers.
//!
//! The root of the stack is a destination (home, a queue, a list); a detail
//! (an approval, a run, a document) is pushed on it. Back pops a pushed page;
//! at the root it does nothing, and the shell opens the drawer instead, so one
//! gesture always means "toward where I came from".

/// One screen of the phone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Screen {
    SignIn,
    Home,
    Approvals,
    Approval(String),
    Runs,
    Run(String),
    Chat,
    Inbox,
    Documents,
    Document(String),
    Preferences,
}

impl Screen {
    /// A pushed page: it has a back control and no drawer toggle.
    #[must_use]
    pub const fn is_pushed(&self) -> bool {
        matches!(self, Self::Approval(_) | Self::Run(_) | Self::Document(_))
    }

    /// The key the screen's page carries in the tree.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::SignIn => "screen-signin",
            Self::Home => "screen-home",
            Self::Approvals => "screen-approvals",
            Self::Approval(_) => "screen-approval",
            Self::Runs => "screen-runs",
            Self::Run(_) => "screen-run",
            Self::Chat => "screen-chat",
            Self::Inbox => "screen-inbox",
            Self::Documents => "screen-documents",
            Self::Document(_) => "screen-document",
            Self::Preferences => "screen-preferences",
        }
    }
}

/// A destination at the drawer's foot, in its fixed order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Destination {
    Approvals,
    Inbox,
    Runs,
    Documents,
    Preferences,
}

impl Destination {
    pub const ALL: [Self; 5] = [
        Self::Approvals,
        Self::Inbox,
        Self::Runs,
        Self::Documents,
        Self::Preferences,
    ];

    #[must_use]
    pub const fn screen(self) -> Screen {
        match self {
            Self::Approvals => Screen::Approvals,
            Self::Inbox => Screen::Inbox,
            Self::Runs => Screen::Runs,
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
            Self::Documents => "nav-documents",
            Self::Preferences => "nav-preferences",
        }
    }
}

/// The screens open now, the root first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteStack {
    stack: Vec<Screen>,
}

impl RouteStack {
    #[must_use]
    pub fn new(root: Screen) -> Self {
        Self { stack: vec![root] }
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
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    /// Pushes a detail; opening the page already on top does nothing.
    pub fn push(&mut self, screen: Screen) {
        if self.top() != &screen {
            self.stack.push(screen);
        }
    }

    /// Pops a pushed page; false at the root.
    pub fn back(&mut self) -> bool {
        if self.stack.len() > 1 {
            self.stack.pop();
            true
        } else {
            false
        }
    }

    /// Starts again from `root`, as choosing a destination does.
    pub fn reset(&mut self, root: Screen) {
        self.stack = vec![root];
    }
}
