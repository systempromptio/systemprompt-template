//! What a picker lists, drawn from core's models: one item per choice with
//! its group, a line of detail, the facts the detail column shows, and how
//! recently it was used. The mode picker has no core model at this rev, so
//! the host builds its items directly.

use std::path::PathBuf;

use systemprompt_screens::frame::ProjectEntry;
use systemprompt_screens::run::{CommandInfo, ModelProvider, ModelSpec, Protocol};
use systemprompt_screens::sidebar::{DayBucket, SidebarModel, SidebarRow};

use super::strings;
use crate::transcript::RowRef;

/// One line of an item's detail: what it is and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub name: String,
    pub value: String,
}

impl Fact {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

/// One choice.
///
/// `recent` is its place among the recently used (0 the latest), `current`
/// marks what is chosen now, `hint` is the second line its row shows, `tag` a
/// short mark beside the name, and `tags` the model modal's quiet marks after
/// it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PickerItem {
    pub id: RowRef,
    pub label: String,
    pub group: String,
    pub hint: Option<String>,
    pub tag: Option<String>,
    pub tags: Vec<String>,
    pub facts: Vec<Fact>,
    pub recent: Option<usize>,
    pub current: bool,
}

impl PickerItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            id: RowRef(id.into()),
            label: label.into(),
            group: group.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    #[must_use]
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    #[must_use]
    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.facts.push(Fact::new(name, value));
        self
    }

    #[must_use]
    pub const fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    // Why: the item's place in `recent`, the ids most recently used first.
    #[must_use]
    pub fn recent_in(mut self, recent: &[String]) -> Self {
        self.recent = recent.iter().position(|id| *id == self.id.0);
        self
    }
}

/// Where a picker's list stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerList {
    Loading,
    Ready(Vec<PickerItem>),
    Failed { cause: String },
    Offline,
    Refused { cause: String },
}

fn tokens(n: u32) -> Option<String> {
    match n {
        0 => None,
        n if n >= 1_000_000 && n % 1_000_000 == 0 => Some(strings::million(n / 1_000_000)),
        n if n >= 1_000 => Some(strings::thousand(n / 1_000)),
        n => Some(n.to_string()),
    }
}

fn provider(p: Option<&ModelProvider>) -> String {
    p.map_or_else(
        || strings::OTHER.to_owned(),
        |p| strings::provider(p.id.as_str(), p.name.as_deref()),
    )
}

const fn protocol(p: Protocol) -> &'static str {
    match p {
        Protocol::Messages => strings::MESSAGES,
        Protocol::ChatCompletions => strings::CHAT_COMPLETIONS,
    }
}

#[must_use]
pub fn model_items(
    models: &[ModelSpec],
    current: Option<&str>,
    recent: &[String],
) -> Vec<PickerItem> {
    models
        .iter()
        .map(|m| {
            let mut item =
                PickerItem::new(m.id.clone(), m.name.clone(), provider(m.provider.as_ref()))
                    .current(current == Some(m.id.as_str()))
                    .recent_in(recent);
            if m.id != m.name {
                item = item.hint(m.id.clone());
            }
            // Why: tags only from real fields; a published price of nothing
            // for both input and output marks the model free.
            if m.supports.reasoning {
                item.tags.push(strings::REASONING.to_owned());
            }
            if m.supports.images {
                item.tags.push(strings::VISION.to_owned());
            }
            if m.cost.is_some_and(|c| c.input == 0 && c.output == 0) {
                item.tags.push(strings::FREE.to_owned());
            }
            if let Some(size) = tokens(m.context_window) {
                item = item.fact(strings::CONTEXT, size);
            }
            if let Some(size) = tokens(m.max_output) {
                item = item.fact(strings::OUTPUT, size);
            }
            item = item.fact(strings::PROTOCOL, protocol(m.protocol));
            item.fact(
                strings::READS,
                strings::reads(m.supports.images, m.supports.reasoning),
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
    agents
        .iter()
        .map(|(id, name, about)| {
            let item = PickerItem::new(*id, *name, strings::AGENTS)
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
    projects
        .iter()
        .map(|p| {
            let dir = p.directory.display().to_string();
            PickerItem::new(dir.clone(), p.name.clone(), strings::PROJECTS)
                .hint(dir)
                .current(current == Some(p.name.as_str()))
                .recent_in(recent)
        })
        .collect()
}

#[must_use]
pub fn session_items(model: &SidebarModel) -> Vec<PickerItem> {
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
                    .unwrap_or_else(|| strings::UNTITLED.to_owned());
                let mut item = PickerItem::new(entry.id.as_str(), title, strings::day(day))
                    .current(entry.selected);
                if entry.busy {
                    item = item.hint(strings::RUNNING);
                }
                items.push(item);
            },
        }
    }
    items
}

#[must_use]
pub fn file_items(paths: &[PathBuf], recent: &[String]) -> Vec<PickerItem> {
    paths
        .iter()
        .map(|path| {
            // Why: the path leads the row, so two files of one name read
            // apart at a glance; the row cuts a long one in the middle.
            let id = path.display().to_string();
            PickerItem::new(id.clone(), id, strings::FILES).recent_in(recent)
        })
        .collect()
}

#[must_use]
pub fn command_items(commands: &[CommandInfo], recent: &[String]) -> Vec<PickerItem> {
    commands
        .iter()
        .map(|c| {
            let group = if c.builtin {
                strings::BUILT_IN
            } else {
                strings::CUSTOM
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
