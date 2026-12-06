//! The kinds and topics the graph bar offers to filter by, named for display.

use super::model::BrainPage;

#[derive(Debug)]
pub(super) struct Choice {
    pub id: String,
    pub name: String,
    pub about: String,
    pub count: Option<u64>,
}

pub(super) fn kind_choices(page: &BrainPage) -> Vec<Choice> {
    let live = |id: &str| {
        page.overview
            .ready()
            .and_then(|view| view.kinds.iter().find(|k| k.kind == id))
            .map(|k| k.facts)
    };
    page.kind_list
        .iter()
        .map(|k| Choice {
            id: k.id.clone(),
            name: k.name.clone(),
            about: k.description.clone(),
            count: live(&k.id),
        })
        .collect()
}

pub(super) fn topic_choices(page: &BrainPage) -> Vec<Choice> {
    let loaded = page.facts.ready();
    page.topics
        .iter()
        .map(|topic| Choice {
            id: topic.id.clone(),
            name: topic.name.clone(),
            about: topic.description.clone(),
            count: loaded.map(|facts| {
                let n = facts
                    .iter()
                    .filter(|f| f.topics.contains(&topic.id))
                    .count();
                u64::try_from(n).unwrap_or(u64::MAX)
            }),
        })
        .collect()
}

pub(super) fn named<'a>(choices: &'a [Choice], id: Option<&'a str>) -> Option<&'a str> {
    let id = id?;
    choices
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.name.as_str())
        .or(Some(id))
}
