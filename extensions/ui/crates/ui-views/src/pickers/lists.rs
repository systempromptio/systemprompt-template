//! The lists the pickers offer, drawn from core's models, their groups and
//! facts in the page's language. The mode picker has no core model at this
//! rev, so the host builds its items directly.

use std::path::PathBuf;

use systemprompt_models::session::run::{CommandInfo, ModelProtocolId, ModelProvider, ModelSpec};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_screens::frame::ProjectEntry;
use systemprompt_ui_screens::sidebar::{DayBucket, SidebarModel, SidebarRow};

use super::PickerItem;
use super::strings::{self, PickWords};

fn tokens(l: Locale, n: u32) -> Option<String> {
    match n {
        0 => None,
        n if n >= 1_000_000 && n % 1_000_000 == 0 => Some(strings::million(l, n / 1_000_000)),
        n if n >= 1_000 => Some(strings::thousand(l, n / 1_000)),
        n => Some(n.to_string()),
    }
}

fn provider(l: Locale, p: Option<&ModelProvider>) -> String {
    p.map_or_else(
        || PickWords::Other.text(l).to_owned(),
        |p| strings::provider(l, p.id.as_str(), p.name.as_deref()),
    )
}

// Why: the instance names a model's wire protocol by its slug; the two the
// engine speaks have words, and any other is shown as the instance names it.
fn protocol(l: Locale, p: &ModelProtocolId) -> String {
    match p.as_str() {
        "messages" => PickWords::Messages.text(l).to_owned(),
        "chat_completions" => PickWords::ChatCompletions.text(l).to_owned(),
        other => other.to_owned(),
    }
}

#[must_use]
pub fn model_items(
    models: &[ModelSpec],
    current: Option<&str>,
    recent: &[String],
) -> Vec<PickerItem> {
    model_items_in(Locale::En, models, current, recent)
}

#[must_use]
pub fn model_items_in(
    l: Locale,
    models: &[ModelSpec],
    current: Option<&str>,
    recent: &[String],
) -> Vec<PickerItem> {
    models
        .iter()
        .map(|m| {
            let mut item = PickerItem::new(
                m.id.clone(),
                m.name.clone(),
                provider(l, m.provider.as_ref()),
            )
            .current(current == Some(m.id.as_str()))
            .recent_in(recent);
            if m.id != m.name {
                item = item.hint(m.id.clone());
            }
            // Why: tags only from real fields; a published price of nothing
            // for both input and output marks the model free.
            if m.supports.reasoning {
                item.tags.push(PickWords::Reasoning.text(l).to_owned());
            }
            // Why: a model whose card lists effort levels takes an effort, so
            // the composer offers its effort chip once it is chosen.
            if !m.effort.is_empty() {
                item.tags.push(PickWords::Effort.text(l).to_owned());
            }
            if m.supports.images {
                item.tags.push(PickWords::Vision.text(l).to_owned());
            }
            if m.cost.is_some_and(|c| c.input == 0 && c.output == 0) {
                item.tags.push(PickWords::Free.text(l).to_owned());
            }
            if let Some(size) = tokens(l, m.context_window) {
                item = item.fact(PickWords::Context.text(l), size);
            }
            if let Some(size) = tokens(l, m.max_output) {
                item = item.fact(PickWords::Output.text(l), size);
            }
            item = item.fact(PickWords::Protocol.text(l), protocol(l, &m.protocol));
            item.fact(
                PickWords::Reads.text(l),
                strings::reads(l, m.supports.images, m.supports.reasoning),
            )
        })
        .collect()
}

// Why: an agent is listed by its display name; its id stays the choice, so
// a raw id such as a config key is never shown as a name.
#[must_use]
pub fn agent_items(
    agents: &[(&str, &str, Option<&str>)],
    current: Option<&str>,
    recent: &[String],
) -> Vec<PickerItem> {
    agent_items_in(Locale::En, agents, current, recent)
}

#[must_use]
pub fn agent_items_in(
    l: Locale,
    agents: &[(&str, &str, Option<&str>)],
    current: Option<&str>,
    recent: &[String],
) -> Vec<PickerItem> {
    agents
        .iter()
        .map(|(id, name, about)| {
            let item = PickerItem::new(*id, *name, PickWords::Agents.text(l))
                .current(current == Some(*id))
                .recent_in(recent);
            match about {
                Some(about) => item.hint(*about),
                None => item,
            }
        })
        .collect()
}

#[must_use]
pub fn project_items(
    projects: &[ProjectEntry],
    current: Option<&str>,
    recent: &[String],
) -> Vec<PickerItem> {
    project_items_in(Locale::En, projects, current, recent)
}

#[must_use]
pub fn project_items_in(
    l: Locale,
    projects: &[ProjectEntry],
    current: Option<&str>,
    recent: &[String],
) -> Vec<PickerItem> {
    projects
        .iter()
        .map(|p| {
            let dir = p.directory.display().to_string();
            PickerItem::new(dir.clone(), p.name.clone(), PickWords::Projects.text(l))
                .hint(dir)
                .current(current == Some(p.name.as_str()))
                .recent_in(recent)
        })
        .collect()
}

#[must_use]
pub fn session_items(model: &SidebarModel) -> Vec<PickerItem> {
    session_items_in(Locale::En, model)
}

#[must_use]
pub fn session_items_in(l: Locale, model: &SidebarModel) -> Vec<PickerItem> {
    let SidebarModel::Rows(rows) = model else {
        return Vec::new();
    };
    let mut day = DayBucket::Today;
    let mut items = Vec::new();
    for row in rows {
        match row {
            SidebarRow::Header(bucket) => day = *bucket,
            SidebarRow::Session(entry) => {
                let title = entry
                    .title
                    .clone()
                    .unwrap_or_else(|| PickWords::Untitled.text(l).to_owned());
                let mut item = PickerItem::new(entry.id.as_str(), title, strings::day(l, day))
                    .current(entry.selected);
                if entry.busy {
                    item = item.hint(PickWords::Running.text(l));
                }
                items.push(item);
            },
        }
    }
    items
}

#[must_use]
pub fn file_items(paths: &[PathBuf], recent: &[String]) -> Vec<PickerItem> {
    file_items_in(Locale::En, paths, recent)
}

#[must_use]
pub fn file_items_in(l: Locale, paths: &[PathBuf], recent: &[String]) -> Vec<PickerItem> {
    paths
        .iter()
        .map(|path| {
            // Why: the path leads the row, so two files of one name read
            // apart at a glance; the row cuts a long one in the middle.
            let id = path.display().to_string();
            PickerItem::new(id.clone(), id, PickWords::Files.text(l)).recent_in(recent)
        })
        .collect()
}

#[must_use]
pub fn command_items(commands: &[CommandInfo], recent: &[String]) -> Vec<PickerItem> {
    command_items_in(Locale::En, commands, recent)
}

#[must_use]
pub fn command_items_in(l: Locale, commands: &[CommandInfo], recent: &[String]) -> Vec<PickerItem> {
    commands
        .iter()
        .map(|c| {
            let group = if c.builtin {
                PickWords::BuiltIn.text(l)
            } else {
                PickWords::Custom.text(l)
            };
            let item =
                PickerItem::new(c.name.clone(), format!("/{}", c.name), group).recent_in(recent);
            match &c.description {
                Some(about) => item.hint(about.clone()),
                None => item,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use systemprompt_models::session::run::{EffortLevel, ModelProtocolId, ModelSpec, Supports};
    use systemprompt_ui_components::locale::Locale;

    fn model(id: &str, effort: &[&str]) -> ModelSpec {
        ModelSpec {
            id: id.to_owned(),
            name: id.to_owned(),
            protocol: ModelProtocolId::new("messages"),
            context_window: 0,
            max_output: 0,
            supports: Supports::default(),
            cost: None,
            provider: None,
            effort: effort.iter().copied().map(EffortLevel::new).collect(),
        }
    }

    #[test]
    fn a_model_that_takes_an_effort_says_so_in_each_language() {
        let models = [model("opus", &["low", "high"]), model("plain", &[])];
        for (l, word) in [
            (Locale::En, "Effort"),
            (Locale::Es, "Esfuerzo"),
            (Locale::Fr, "Effort"),
            (Locale::Nl, "Inspanning"),
        ] {
            let items = super::model_items_in(l, &models, None, &[]);
            assert!(
                items[0].tags.iter().any(|t| t == word),
                "{l:?}: {:?}",
                items[0].tags
            );
            assert!(
                !items[1].tags.iter().any(|t| t == word),
                "{l:?}: {:?}",
                items[1].tags
            );
        }
    }
}
