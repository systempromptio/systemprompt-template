//! What a system notification carries so its click lands somewhere.
//!
//! The
//! kind of news, the run it is about, and the route a click takes (the
//! window restored, shown and focused, then the run opened in place). The
//! runs told while the app was closed come back as one notice with their
//! count, whose click only brings the window forward, as `DynWork`'s main
//! does. The pinned Rune shows no notification and reports no click, so
//! nothing here reaches the system yet (docs/ui/UPSTREAM-REQUESTS.md); the
//! reducer decides what to tell and where a click goes with these types.

/// What happened to a run that the person asked to be told about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Finished,
    Failed,
    Waiting,
}

/// Where a click goes after the window comes forward.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeTarget {
    Run { backend: String, run: String },
    Window,
}

/// One notification: its news and where its click goes. The words are the
/// views' strings, chosen by `kind` with `routine` and `run_title`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Run {
        kind: NoticeKind,
        routine: String,
        run_title: String,
        target: NoticeTarget,
    },
    // Why: the runs told while the app was closed, as one count.
    WhileClosed {
        count: usize,
    },
}

impl Notice {
    #[must_use]
    pub fn target(&self) -> NoticeTarget {
        match self {
            Self::Run { target, .. } => target.clone(),
            Self::WhileClosed { .. } => NoticeTarget::Window,
        }
    }

    #[must_use]
    pub fn while_closed(count: usize) -> Option<Self> {
        (count > 0).then_some(Self::WhileClosed { count })
    }
}

/// One step of a click's route, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClickStep {
    Restore,
    Show,
    Focus,
    OpenRun { backend: String, run: String },
}

#[must_use]
pub fn route(notice: &Notice) -> Vec<ClickStep> {
    let mut steps = vec![ClickStep::Restore, ClickStep::Show, ClickStep::Focus];
    if let NoticeTarget::Run { backend, run } = notice.target() {
        steps.push(ClickStep::OpenRun { backend, run });
    }
    steps
}

#[cfg(test)]
#[path = "notify_click_tests.rs"]
mod tests;
