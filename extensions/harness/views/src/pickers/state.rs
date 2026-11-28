//! The pickers' state that needs no window.
//!
//! The options a model or agent picker offers for a query, and the open, query
//! and highlight state the shared popover keeps; the views read and drive it.

use systemprompt_engine::run::ModelSpec;

use crate::pickers::search;
use crate::strings::pickers as text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub value: Option<String>,
    pub title: String,
    pub detail: Option<String>,
    pub badges: Vec<String>,
    pub current: bool,
}

pub fn model_choices(models: &[ModelSpec], current: Option<&str>, query: &str) -> Vec<Choice> {
    let Some(first) = models.first() else {
        return Vec::new();
    };
    let mut choices = Vec::with_capacity(models.len() + 1);
    let default_detail = text::default_model_detail(&first.name);
    if search::matches(query, &[text::DEFAULT_MODEL, default_detail.as_str()]) {
        choices.push(Choice {
            value: None,
            title: text::DEFAULT_MODEL.to_owned(),
            detail: Some(default_detail),
            badges: Vec::new(),
            current: current.is_none(),
        });
    }
    for model in models {
        let protocol = text::protocol(model.protocol);
        if !search::matches(query, &[model.name.as_str(), model.id.as_str(), protocol]) {
            continue;
        }
        let mut badges = vec![protocol.to_owned()];
        if let Some(size) = search::context_size(
            model.context_window,
            text::THOUSAND_TOKENS,
            text::MILLION_TOKENS,
        ) {
            badges.push(text::context_badge(&size));
        }
        choices.push(Choice {
            value: Some(model.id.clone()),
            title: model.name.clone(),
            detail: (model.id != model.name).then(|| model.id.clone()),
            badges,
            current: current == Some(model.id.as_str()),
        });
    }
    choices
}

pub fn agent_choices<'a>(
    agents: &[(&'a str, Option<&'a str>)],
    current: Option<&str>,
    query: &str,
) -> Vec<Choice> {
    if agents.is_empty() {
        return Vec::new();
    }
    let mut choices = Vec::with_capacity(agents.len() + 1);
    if search::matches(query, &[text::DEFAULT_AGENT, text::DEFAULT_AGENT_DETAIL]) {
        choices.push(Choice {
            value: None,
            title: text::DEFAULT_AGENT.to_owned(),
            detail: Some(text::DEFAULT_AGENT_DETAIL.to_owned()),
            badges: Vec::new(),
            current: current.is_none(),
        });
    }
    for (name, description) in agents {
        if !search::matches(query, &[name, description.unwrap_or_default()]) {
            continue;
        }
        choices.push(Choice {
            value: Some((*name).to_owned()),
            title: (*name).to_owned(),
            detail: description.map(str::to_owned),
            badges: Vec::new(),
            current: current == Some(*name),
        });
    }
    choices
}

pub fn agent_label(current: Option<&str>) -> String {
    current.unwrap_or(text::DEFAULT_AGENT).to_owned()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Highlight {
    open: bool,
    query: String,
    active: Option<usize>,
}

impl Highlight {
    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub const fn active(&self) -> Option<usize> {
        self.active
    }

    pub fn open(&mut self, choices: &[Choice]) -> bool {
        if self.open {
            return false;
        }
        self.open = true;
        self.query.clear();
        let current = choices.iter().position(|choice| choice.current);
        self.active = search::initial(current, choices.len());
        true
    }

    pub const fn close(&mut self) -> bool {
        let was_open = self.open;
        self.open = false;
        was_open
    }

    pub fn search(&mut self, query: String, count: usize) {
        self.query = query;
        self.active = search::initial(None, count);
    }

    pub fn step(&mut self, count: usize, delta: isize) {
        self.active = search::step(self.active, count, delta);
    }

    pub fn chosen(&self, choices: Vec<Choice>) -> Option<Choice> {
        self.active.and_then(|index| choices.into_iter().nth(index))
    }
}
