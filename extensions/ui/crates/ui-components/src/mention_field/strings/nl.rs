//! The mention field's words in Dutch.

use super::MentionWords;

#[must_use]
pub(super) const fn text(key: MentionWords) -> &'static str {
    match key {
        MentionWords::Agent => "Agent",
        MentionWords::AgentHint => "Je agent, in de chat die dit document gebruikt",
        MentionWords::List => "Iemand vermelden",
        MentionWords::ReadOnly => {
            "Je kunt dit document en zijn opmerkingen lezen, maar niet schrijven."
        },
    }
}
