//! Who speaks next in a conversation with agents: mentions, reply targets,
//! chains, turn budgets and the transcript an agent is prompted with.

use systemprompt_messaging_wire::{AuthorKind, ConversationClass};

pub const MAX_TRANSCRIPT_CHARS: usize = 4000;
pub const TRANSCRIPT_MESSAGES: i64 = 30;
pub const CONTEXT_PLATFORM: &str = "systemprompt-messaging";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub author_id: String,
    pub author_kind: AuthorKind,
    pub name: String,
    pub body: String,
}

#[must_use]
pub fn mentions(body: &str) -> Vec<String> {
    let mut names: Vec<String> = body
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '!' | '?' | '(' | ')'))
        .filter_map(|token| token.strip_prefix('@'))
        .map(|name| name.trim_end_matches('.').to_lowercase())
        .filter(|name| !name.is_empty())
        .collect();
    names.sort();
    names.dedup();
    names
}

#[must_use]
pub fn rotation(agents: &[String]) -> Vec<String> {
    let mut order = agents.to_vec();
    order.sort();
    order.dedup();
    order
}

#[must_use]
pub fn mentioned_agents(body: &str, agents: &[String]) -> Vec<String> {
    let named = mentions(body);
    rotation(agents)
        .into_iter()
        .filter(|agent| named.contains(&agent.to_lowercase()))
        .collect()
}

#[must_use]
pub fn next_speaker(author: &str, body: &str, agents: &[String]) -> Option<String> {
    let order = rotation(agents);
    if let Some(named) = mentioned_agents(body, &order)
        .into_iter()
        .find(|agent| agent != author)
    {
        return Some(named);
    }
    order.iter().position(|agent| agent == author).map_or_else(
        || order.first().cloned(),
        |index| {
            let next = &order[(index + 1) % order.len()];
            (next != author).then(|| next.clone())
        },
    )
}

#[must_use]
pub fn reply_targets(
    class: ConversationClass,
    author_kind: AuthorKind,
    author: &str,
    body: &str,
    agents: &[String],
) -> Vec<String> {
    match (class, author_kind) {
        (ConversationClass::Agent, AuthorKind::User) => rotation(agents),
        (ConversationClass::Group, AuthorKind::User) => mentioned_agents(body, agents),
        (ConversationClass::AgentOnly, AuthorKind::User | AuthorKind::Agent) => {
            next_speaker(author, body, agents).into_iter().collect()
        },
        _ => Vec::new(),
    }
}

#[must_use]
pub fn continues_chain(class: ConversationClass) -> bool {
    class == ConversationClass::AgentOnly
}

#[must_use]
pub fn spends_turns(class: ConversationClass) -> bool {
    class == ConversationClass::AgentOnly
}

#[must_use]
pub const fn budget_after_turn(budget: i32) -> Option<i32> {
    if budget > 0 { Some(budget - 1) } else { None }
}

#[must_use]
pub fn chain_trigger(lines: &[Line]) -> Option<&Line> {
    lines
        .iter()
        .rev()
        .find(|line| line.author_kind != AuthorKind::System)
}

#[must_use]
pub fn unseen<'a>(earlier: &'a [Line], agent: &str) -> &'a [Line] {
    let start = earlier
        .iter()
        .rposition(|line| line.author_kind == AuthorKind::Agent && line.author_id == agent)
        .map_or(0, |index| index + 1);
    &earlier[start..]
}

#[must_use]
pub fn agent_prompt(earlier: &[Line], trigger: &Line, max_chars: usize) -> String {
    let mut kept: Vec<String> = Vec::new();
    let mut used = 0;
    for line in earlier
        .iter()
        .rev()
        .filter(|line| line.author_kind != AuthorKind::System)
    {
        let entry = format!("{}: {}", line.name, line.body);
        let size = entry.chars().count() + 1;
        if used + size > max_chars {
            break;
        }
        used += size;
        kept.push(entry);
    }
    if kept.is_empty() {
        return trigger.body.clone();
    }
    kept.reverse();
    format!(
        "Earlier in this conversation:\n{}\n\n{}: {}",
        kept.join("\n"),
        trigger.name,
        trigger.body
    )
}

#[must_use]
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((cut, _)) => text[..cut].to_owned(),
        None => text.to_owned(),
    }
}

#[must_use]
pub fn turn_budget_spent_already(lines: &[Line], code: &str) -> bool {
    lines
        .last()
        .is_some_and(|line| line.author_kind == AuthorKind::System && line.body == code)
}
