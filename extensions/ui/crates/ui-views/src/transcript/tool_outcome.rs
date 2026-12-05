//! What a finished or refused tool call says: the tone, the title and the
//! words of its cause and next step, for the tool row to draw.

use systemprompt_models::session::transcript::{Outcome, Phase};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::errors::ErrorWords as E;
use super::strings::{TranscriptWords as W, explain};

// Why: the words and tone of a finished or refused call; every refusal
// names its cause and what to do next.
pub(super) fn outcome(l: Locale, phase: &Phase) -> Option<(Tone, &'static str, String)> {
    let Phase::Failed(how) = phase else {
        return None;
    };
    Some(match how {
        Outcome::PolicyDenied(why) => (
            Tone::Warning,
            E::PolicyTitle.text(l),
            explain(
                super::error_strings::policy_reason(l, why),
                E::NextPolicy.text(l),
            ),
        ),
        Outcome::RuleDenied(why) => (
            Tone::Warning,
            W::RuleTitle.text(l),
            explain(why, W::NextRule.text(l)),
        ),
        Outcome::Rejected(feedback) => (
            Tone::Neutral,
            W::DeniedByYou.text(l),
            explain(
                feedback.as_deref().unwrap_or_default(),
                W::NextRejected.text(l),
            ),
        ),
        Outcome::Aborted => (Tone::Neutral, W::Stopped.text(l), String::new()),
        Outcome::Error(cause) => (
            Tone::Danger,
            W::FailedTool.text(l),
            explain(first_line(cause), W::NextTool.text(l)),
        ),
    })
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}
