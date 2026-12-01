//! The details panel for the open session: its facts read from what the
//! window holds (the project, the model and mode, the tokens and cost the
//! store recorded, the todo list the session last wrote, the governance
//! line, and the files it changed, each opening its diff), drawn by the frame as a pane at Wide, the trailing drawer at
//! Regular and a pushed page at Compact. Whether it is open is saved with
//! the window.

use systemprompt_engine::store::PartBody;
use systemprompt_harness::client::screen::transcript::{TodoLine, ToolKind, todos};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::{DetailFacts, SizeClass, details_panel_with};

use super::{Effect, LiveApp, Page, intents, projects};

impl LiveApp {
    // Why: the panel has something to show only on an open session's page.
    #[must_use]
    pub fn inspector_offered(&self) -> bool {
        self.page == Page::Session && self.open.is_some()
    }

    // Why: at Regular the drawer may have been closed by Escape or its
    // scrim, which the toggle reads as closed, so one press opens it again.
    pub(super) fn toggle_inspector(&mut self) {
        if !self.inspector_offered() {
            return;
        }
        let open = !(self.inspector && self.inspector_drawer.is_open());
        self.inspector = open;
        if open {
            self.inspector_drawer.open();
        } else {
            self.inspector_drawer.close();
        }
        self.push(Effect::SavePrefs(self.prefs()));
    }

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
        let (mut tokens, mut cost, mut priced) = (0_u64, 0_i64, false);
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

// Why: the panel's content while it is open on a session; `None` draws no
// panel, as the frame asks.
#[must_use]
pub fn content(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    if !app.inspector || !app.inspector_offered() {
        return None;
    }
    let changes = app.changed_files();
    app.detail_facts()
        .map(|facts| details_panel_with(t, &facts, changes.as_deref(), size, intents::frame))
}
