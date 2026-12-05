//! The requests that hold the composer's place: a pending approval, the
//! assistant's questions with the options picked, the review of a reverted
//! session, or a notice; where an answer stands, and the haptic each step
//! raises.

use std::collections::BTreeSet;

use systemprompt_models::session::run::{Question, QuestionAsk};
use systemprompt_ui_components::theme::rune::{Haptic, HapticOutcome, ImpactStrength, TextEdit};

use super::artifact_action::PendingArtifactAction;
use super::order::Rank;
use super::request_notice::DockNotice;
use super::request_review::PendingReview;
use crate::transcript::{PendingApproval, RowRef};

/// Where an answer to a question stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AnswerPhase {
    #[default]
    Asking,
    Sending,
    Skipping,
    Refused {
        cause: String,
    },
}

impl AnswerPhase {
    #[must_use]
    pub const fn in_flight(&self) -> bool {
        matches!(self, Self::Sending | Self::Skipping)
    }
}

/// The assistant's questions for one tool call, the one shown, the options
/// picked for each and the person's own words. `free_text` says whether
/// an answer of the person's own is taken.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingQuestion {
    pub call: String,
    pub questions: Vec<Question>,
    pub at: usize,
    pub chosen: Vec<BTreeSet<usize>>,
    pub text: TextEdit,
    pub free_text: bool,
    pub phase: AnswerPhase,
}

impl PendingQuestion {
    #[must_use]
    pub fn new(call: impl Into<String>, questions: Vec<Question>, free_text: bool) -> Self {
        let chosen = vec![BTreeSet::new(); questions.len()];
        Self {
            call: call.into(),
            questions,
            at: 0,
            chosen,
            text: TextEdit::default(),
            free_text,
            phase: AnswerPhase::Asking,
        }
    }

    #[must_use]
    pub fn from_ask(ask: &QuestionAsk, free_text: bool) -> Self {
        Self::new(ask.call_id.as_str(), ask.questions.clone(), free_text)
    }

    #[must_use]
    pub fn current(&self) -> Option<&Question> {
        self.questions.get(self.at)
    }

    #[must_use]
    pub const fn is_last(&self) -> bool {
        self.at + 1 >= self.questions.len()
    }

    // Why: a question with no options is answered in the person's own words
    // alone, whatever the request-wide flag says.
    #[must_use]
    pub fn takes_own_words(&self) -> bool {
        self.free_text || self.current().is_some_and(|q| q.options.is_empty())
    }

    #[must_use]
    pub fn picked(&self, option: usize) -> bool {
        self.chosen
            .get(self.at)
            .is_some_and(|set| set.contains(&option))
    }

    #[must_use]
    pub fn can_answer(&self) -> bool {
        let picked = self.chosen.get(self.at).is_some_and(|set| !set.is_empty());
        !self.phase.in_flight() && (picked || !self.text.text.trim().is_empty())
    }

    // Why: the labels of the options picked for each question, the person's
    // own words standing in for the last, as core's question tool reads them.
    #[must_use]
    pub fn answers(&self) -> Vec<Vec<String>> {
        let mut all: Vec<Vec<String>> = self
            .questions
            .iter()
            .zip(&self.chosen)
            .map(|(q, set)| {
                set.iter()
                    .filter_map(|&i| q.options.get(i))
                    .map(|o| o.label.clone())
                    .collect()
            })
            .collect();
        let own = self.text.text.trim();
        if let (Some(last), false) = (all.get_mut(self.at), own.is_empty()) {
            last.push(own.to_owned());
        }
        all
    }
}

/// A request holding the composer's place.
#[derive(Debug, Clone, PartialEq)]
pub enum DockRequest {
    Approval(Box<PendingApproval>),
    Question(Box<PendingQuestion>),
    Review(PendingReview),
    Notice(DockNotice),
    ArtifactAction(Box<PendingArtifactAction>),
}

impl DockRequest {
    // Why: the stable id a request is found, keyed and pressed by: an
    // approval's or question's tool call, a review's session, a notice's
    // kind.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Approval(a) => &a.call,
            Self::Question(q) => &q.call,
            Self::Review(r) => r.id.as_str(),
            Self::Notice(n) => n.kind().id(),
            Self::ArtifactAction(a) => &a.call,
        }
    }

    #[must_use]
    pub fn row(&self) -> RowRef {
        RowRef(self.id().to_owned())
    }

    #[must_use]
    pub const fn rank(&self) -> Rank {
        Rank::of(self)
    }

    #[must_use]
    pub fn in_flight(&self) -> bool {
        match self {
            Self::Approval(a) => a.phase.in_flight(),
            Self::Question(q) => q.phase.in_flight(),
            Self::Review(r) => r.in_flight(),
            Self::Notice(n) => n.attempt() == super::request_notice::Attempt::Retrying,
            Self::ArtifactAction(a) => a.sending,
        }
    }
}

/// A haptic the host plays through `Tx::haptic`: an answer given, the
/// server confirming it, the server refusing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockFeel {
    Decide,
    Success,
    Refusal,
}

impl DockFeel {
    #[must_use]
    pub const fn haptic(self) -> Haptic {
        match self {
            Self::Decide => Haptic::Impact(ImpactStrength::Light),
            Self::Success => Haptic::Notify(HapticOutcome::Success),
            Self::Refusal => Haptic::Notify(HapticOutcome::Error),
        }
    }
}

// Why: an option's row is named by its call and its place, so one RowRef
// type serves the keymap's focused-row rule for options too.
#[must_use]
pub fn option_ref(call: &str, option: usize) -> RowRef {
    RowRef(format!("option-{call}-{option}"))
}

pub(super) fn parse_option(row: &RowRef) -> Option<(&str, usize)> {
    let rest = row.as_str().strip_prefix("option-")?;
    let (call, at) = rest.rsplit_once('-')?;
    Some((call, at.parse().ok()?))
}
