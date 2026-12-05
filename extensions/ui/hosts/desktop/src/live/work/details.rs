//! What the session's details show, the subject the pane opens on when its
//! toggle opens it empty and the session header's change summary opens:
//!
//! the open session's facts read from what the window holds (the project, the
//! model and mode, the tokens and cost the store recorded, the todo list the
//! session last wrote, the governance line), drawn over the files it changed by
//! `view`.

use systemprompt_harness::client::screen::transcript::{TodoLine, ToolKind, todos};
use systemprompt_models::session::PartBody;
use systemprompt_ui_views::frame::DetailFacts;

use super::super::{LiveApp, projects};

impl LiveApp {
    // Why: the todo list the open session last wrote, which the details
    // panel lists and the session header counts.
    #[must_use]
    pub fn todo_lines(&self) -> Vec<TodoLine> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        open.visible()
            .iter()
            .rev()
            .flat_map(|m| m.parts.iter().rev())
            .find_map(|part| match &part.body {
                PartBody::Tool { tool, state, .. } if ToolKind::of(tool) == ToolKind::Todo => {
                    Some(todos(state))
                },
                _ => None,
            })
            .unwrap_or_default()
    }

    // Why: the model a send goes to, by its display name for the chip and
    // the header; the session's own model until the person picks one.
    #[must_use]
    pub fn model_name(&self) -> Option<&str> {
        let id = self.model.as_deref().or_else(|| {
            self.open
                .as_ref()
                .and_then(|o| o.session.as_ref())
                .and_then(|s| s.model.as_deref())
        })?;
        Some(
            self.models
                .iter()
                .find(|m| m.id == id)
                .map_or(id, |m| m.name.as_str()),
        )
    }

    #[must_use]
    pub fn detail_facts(&self) -> Option<DetailFacts> {
        let open = self.open.as_ref()?;
        let messages = open.visible();
        let replies = messages.iter().filter_map(|m| m.message.as_assistant());
        let (mut tokens, mut cost, mut priced) = (0u64, 0i64, false);
        let mut mode = open.session.as_ref().and_then(|s| s.agent.clone());
        for reply in replies {
            tokens = tokens.saturating_add(reply.usage.total());
            if let Some(micro) = reply.usage.cost_microdollars {
                cost = cost.saturating_add(micro);
                priced = true;
            }
            if mode.is_none() && !reply.agent.is_empty() {
                mode = Some(reply.agent.clone());
            }
        }
        Some(DetailFacts {
            locale: self.locale,
            project: self.project.as_deref().map(projects::folder_name),
            model: self.model_name().map(str::to_owned),
            mode,
            tokens: (tokens > 0).then_some(tokens),
            cost_microdollars: priced.then_some(cost),
            todos: self.todo_lines(),
            governance: self.sync_line(),
            record: self.record_fact(),
        })
    }
}
