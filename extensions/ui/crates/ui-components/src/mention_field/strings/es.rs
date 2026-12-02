//! The mention field's words in Spanish.

use super::MentionWords;

#[must_use]
pub(super) const fn text(key: MentionWords) -> &'static str {
    match key {
        MentionWords::Agent => "Agente",
        MentionWords::AgentHint => "Tu agente, en el chat que usa este documento",
        MentionWords::List => "Mencionar a alguien",
        MentionWords::ReadOnly => {
            "Puedes leer este documento y sus comentarios, pero no escribirlos."
        },
    }
}
