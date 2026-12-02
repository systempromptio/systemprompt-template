//! The mention picker's model over Rune's text: who is listed for the word
//! typed after `@`, the keys that move, pick and put the picker away, and
//! Backspace taking a mention whole.

use systemprompt_ui_theme::rune::{Key, KeyEvent, TextEdit};

use super::{erase, typing};

/// Someone a mention can name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub id: String,
    pub name: String,
}

/// A row of the picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentionChoice {
    pub id: String,
    pub label: String,
    pub agent: bool,
}

/// What the caller keeps for a mention field: its text and the picker's
/// active row, and the `@` the picker was put away at.
#[derive(Debug, Clone, Default)]
pub struct MentionState {
    pub edit: TextEdit,
    pub active: usize,
    pub dismissed: Option<usize>,
}

// Why: the agent is no person and has no id of its own; its mention
// carries this one.
pub const AGENT_ID: &str = "agent";

#[must_use]
pub fn choices(query: &str, agent: Option<&str>, people: &[Person]) -> Vec<MentionChoice> {
    let q = query.to_lowercase();
    let holds = |name: &str| name.to_lowercase().contains(&q);
    let agent = agent.filter(|a| holds(a)).map(|a| MentionChoice {
        id: AGENT_ID.to_owned(),
        label: a.to_owned(),
        agent: true,
    });
    agent
        .into_iter()
        .chain(
            people
                .iter()
                .filter(|p| holds(&p.name))
                .map(|p| MentionChoice {
                    id: p.id.clone(),
                    label: p.name.clone(),
                    agent: false,
                }),
        )
        .collect()
}

#[must_use]
pub fn open_choices(
    state: &MentionState,
    agent: Option<&str>,
    people: &[Person],
) -> Vec<MentionChoice> {
    let (a, b) = state.edit.range();
    if a != b {
        return Vec::new();
    }
    match typing(&state.edit.text, b) {
        Some(t) if state.dismissed != Some(t.start) => choices(&t.query, agent, people),
        _ => Vec::new(),
    }
}

pub fn pick(state: &mut MentionState, choice: &MentionChoice) {
    let caret = state.edit.range().1;
    let Some(t) = typing(&state.edit.text, caret) else {
        return;
    };
    state.edit.replace_with_pill(
        t.start..caret,
        choice.id.clone(),
        &format!("@{}", choice.label),
    );
    state.edit.insert(" ");
    state.active = 0;
    state.dismissed = None;
}

pub(super) fn keys(
    state: &mut MentionState,
    ev: &KeyEvent,
    agent: Option<&str>,
    people: &[Person],
    names: &[String],
) -> bool {
    let listed = open_choices(state, agent, people);
    let n = listed.len();
    match ev.key {
        Key::Down if n > 0 => state.active = (state.active + 1) % n,
        Key::Up if n > 0 => state.active = (state.active + n - 1) % n,
        Key::Enter if n > 0 => pick(state, &listed[state.active.min(n - 1)]),
        Key::Escape if n > 0 => {
            let caret = state.edit.range().1;
            state.dismissed = typing(&state.edit.text, caret).map(|t| t.start);
        },
        Key::Backspace => return erase_typed(state, names),
        _ => return false,
    }
    true
}

// Why: a pill is Rune's to take whole; a mention that came in as plain text
// (a draft restored from its words) is the model's to take whole.
fn erase_typed(state: &mut MentionState, names: &[String]) -> bool {
    let (a, caret) = state.edit.range();
    if a != caret || state.edit.pills().any(|(r, _)| r.end == caret) {
        return false;
    }
    let words: Vec<&str> = names.iter().map(String::as_str).collect();
    let Some(next) = erase(&state.edit.text, caret, &words) else {
        return false;
    };
    state.edit.replace_text(next.text);
    state.edit.set_caret(next.caret);
    true
}
