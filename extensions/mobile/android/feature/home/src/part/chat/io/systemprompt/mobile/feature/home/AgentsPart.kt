package io.systemprompt.mobile.feature.home

import io.systemprompt.mobile.feature.api.Routes

/** Home's agents part: each agent, opening a conversation with it. */
internal val agentsPart: HomePart? = HomePart { snapshot ->
    snapshot.agents?.let { agents ->
        HomeSection(
            HomeSectionKind.Agents,
            agents.map { agent ->
                HomeRow(
                    key = agent.name,
                    title = RowText.Raw(agent.name),
                    supporting = agent.description.takeIf { it.isNotBlank() }?.let { RowText.Raw(it) },
                    route = Routes.agent(agent.name)
                )
            }
        )
    }
}
