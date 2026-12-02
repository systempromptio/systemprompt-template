//! The mention field's words in French.

use super::MentionWords;

#[must_use]
pub(super) const fn text(key: MentionWords) -> &'static str {
    match key {
        MentionWords::Agent => "Agent",
        MentionWords::AgentHint => "Votre agent, dans le chat qui utilise ce document",
        MentionWords::List => "Mentionner quelqu'un",
        MentionWords::ReadOnly => {
            "Vous pouvez lire ce document et ses commentaires, pas les écrire."
        },
    }
}
