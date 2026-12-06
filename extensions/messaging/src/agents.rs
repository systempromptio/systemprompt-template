//! The agents a member can message: the installed agents this instance
//! declares, filtered by a directory query and the caller's permissions.

use systemprompt::manifest::services::InstallServicesView;
use systemprompt::models::auth::Permission;
use systemprompt_messaging_wire::AgentEntry;

use crate::rules::{agent_matches, may_use_agent};

#[derive(Debug, Clone)]
// Why: lint-ok: core-duplicate install-declared agents a member may message
pub(crate) struct AgentDirectory {
    services: InstallServicesView,
}

impl AgentDirectory {
    pub(crate) const fn new(services: InstallServicesView) -> Self {
        Self { services }
    }

    pub(crate) fn list(&self, query: &str, held: Option<&[Permission]>) -> Vec<AgentEntry> {
        let config = self.services.config();
        let mut agents: Vec<AgentEntry> = config
            .agents
            .values()
            .filter(|agent| agent.enabled)
            .filter(|agent| {
                held.is_none_or(|held| {
                    may_use_agent(held, agent.oauth.required, &agent.oauth.scopes)
                })
            })
            .filter(|agent| agent_matches(query, &agent.name, &agent.card.display_name))
            .map(|agent| AgentEntry {
                name: agent.name.clone(),
                display_name: agent.card.display_name.clone(),
                description: agent.card.description.clone(),
            })
            .collect();
        agents.sort_by(|a, b| a.name.cmp(&b.name));
        agents
    }

    pub(crate) fn find(&self, name: &str, held: Option<&[Permission]>) -> Option<AgentEntry> {
        let name = name.trim();
        self.list("", held)
            .into_iter()
            .find(|agent| agent.name == name)
    }
}
