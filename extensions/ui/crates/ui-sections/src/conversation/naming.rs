//! The names a conversation and its agent go by where the instance gave
//! none: an agent's identifier as a name a person reads, and a title made
//! from the first thing the person asked.

// Why: a derived title is one line of a list row at Compact; longer prompts
// end at a word with an ellipsis.
const TITLE_CHARS: usize = 48;
const ELLIPSIS: char = '\u{2026}';

fn capitalised(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

// Why: an agent is known by its identifier (`developer_agent`) until the
// instance supplies a display name; every view names it through this.
#[must_use]
pub fn agent_display(id: &str) -> String {
    id.split(['_', '-', ' '])
        .filter(|word| !word.is_empty())
        .map(capitalised)
        .collect::<Vec<_>>()
        .join(" ")
}

// Why: a session the instance has not titled carries no title or carries
// its agent's identifier as one.
#[must_use]
pub fn unnamed(title: &str, agent: &str) -> bool {
    let title = title.trim();
    title.is_empty() || title == agent
}

// Why: the first line a person wrote, its spaces folded, cut at a word
// where it runs past one row. `None` for a prompt with no words.
#[must_use]
pub fn title_from_prompt(prompt: &str) -> Option<String> {
    let line = prompt.lines().find(|line| !line.trim().is_empty())?;
    let words: Vec<&str> = line.split_whitespace().collect();
    let folded = words.join(" ");
    if folded.chars().count() <= TITLE_CHARS {
        return Some(folded);
    }
    let mut kept = String::new();
    for word in words {
        let next = kept.chars().count() + word.chars().count() + usize::from(!kept.is_empty());
        if next >= TITLE_CHARS {
            break;
        }
        if !kept.is_empty() {
            kept.push(' ');
        }
        kept.push_str(word);
    }
    // Why: one word longer than a row is cut inside it.
    if kept.is_empty() {
        kept = folded.chars().take(TITLE_CHARS - 1).collect();
    }
    kept.push(ELLIPSIS);
    Some(kept)
}

/// What a session's row and its page are headed with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub title: String,
    // Why: absent where the title already is the agent's name.
    pub agent: Option<String>,
}

#[must_use]
pub fn heading(title: &str, agent: &str) -> Heading {
    let name = agent_display(agent);
    if unnamed(title, agent) {
        return Heading {
            title: name,
            agent: None,
        };
    }
    Heading {
        title: title.trim().to_owned(),
        agent: Some(name).filter(|name| !name.is_empty()),
    }
}
