//! The agents a member can message: the installed agents this instance
//! declares, filtered by a directory query.

use systemprompt::manifest::services::InstallServicesView;
use systemprompt_messaging_wire::AgentEntry;

use crate::rules::agent_matches;

#[derive(Debug, Clone)]
pub(crate) struct AgentDirectory {
    services: InstallServicesView,
}

impl AgentDirectory {
    pub(crate) const fn new(services: InstallServicesView) -> Self {
        Self { services }
    }

    pub(crate) fn list(&self, query: &str) -> Vec<AgentEntry> {
        let config = self.services.config();
        let mut agents: Vec<AgentEntry> = config
            .agents
            .values()
            .filter(|agent| agent.enabled)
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

    pub(crate) fn find(&self, name: &str) -> Option<AgentEntry> {
        let name = name.trim();
        self.list("").into_iter().find(|agent| agent.name == name)
    }
}
