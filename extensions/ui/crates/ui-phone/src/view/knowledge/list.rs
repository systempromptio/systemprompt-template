//! The knowledge base's page: the search with its answer card, then the
//! spaces and their documents as a drill-down list.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs::CHEVRON_LEFT;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit;

use super::super::nav::glyph_box;
use super::super::states::{grouped_page, skeleton_row};
use super::super::{Ctx, control, touch};
use super::words::PhoneKnowledgeWords as W;
use super::{say, search, status, word};
use crate::state::PhoneState;
use crate::state::knowledge::{PhoneKnowledgeLoad, PhoneKnowledgeNode, PhoneKnowledgeState};

// Why: the rows the trail's end shows: the spaces, a space's top documents,
// or a document's pages.
fn shown(kb: &PhoneKnowledgeState) -> Option<(&str, Vec<&PhoneKnowledgeNode>)> {
    let space = kb.spaces.iter().find(|s| Some(&s.id) == kb.trail.first())?;
    let parent = kb.trail.get(1..).and_then(<[String]>::last);
    let nodes = space
        .nodes
        .iter()
        .filter(|n| n.parent.as_ref() == parent)
        .collect();
    let name = parent
        .and_then(|id| space.nodes.iter().find(|n| &n.id == id))
        .map_or(space.name.as_str(), |n| n.title.as_str());
    Some((name, nodes))
}

fn has_pages(kb: &PhoneKnowledgeState, id: &str) -> bool {
    kb.spaces
        .iter()
        .flat_map(|s| &s.nodes)
        .any(|n| n.parent.as_deref() == Some(id))
}

fn node_row(c: &Ctx<'_>, s: &PhoneState, node: &PhoneKnowledgeNode) -> El {
    let pages = has_pages(&s.knowledge, &node.id);
    let kind = word(s, if pages { W::HasPages } else { W::DocumentKind });
    let id = node.id.clone();
    let row = GroupedRow::new(format!("kb-doc-{}", node.id), node.title.clone())
        .subtitle(kind)
        .leading(glyph_box(
            c,
            if pages { &kit::FOLDER } else { &kit::FILE_TEXT },
        ))
        .label(format!("{}, {kind}", node.title))
        .chevron();
    if pages {
        row.on_press(move |s: &mut PhoneState| s.knowledge_drill(id.clone()))
    } else {
        row.on_press(move |s: &mut PhoneState| s.knowledge_open(id.clone()))
    }
    .build(c.t)
}

fn spaces(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let kb = &s.knowledge;
    if kb.spaces.is_empty() {
        return vec![status(c, "kb-empty", word(s, W::NoSpaces).to_owned())];
    }
    let kind = word(s, W::SpaceKind);
    let rows = kb.spaces.iter().map(|space| {
        let id = space.id.clone();
        GroupedRow::new(format!("kb-space-{}", space.id), space.name.clone())
            .subtitle(kind)
            .leading(glyph_box(c, &kit::FOLDER))
            .label(format!("{}, {kind}", space.name))
            .chevron()
            .on_press(move |s: &mut PhoneState| s.knowledge_drill(id.clone()))
            .build(c.t)
    });
    vec![
        grouped::section_label(c.t, "kb-spaces-heading", word(s, W::Spaces)),
        GroupedCard::new(
            "kb-spaces",
            grouped::inset(c.t, Some(Avatar::default_side(c.t))),
        )
        .rows(rows)
        .build(c.t),
    ]
}

fn up(c: &Ctx<'_>, s: &PhoneState) -> El {
    let kb = &s.knowledge;
    let above = if kb.trail.len() > 1 {
        let mut parent = kb.clone();
        parent.trail.pop();
        shown(&parent).map_or_else(
            || word(s, W::Spaces).to_owned(),
            |(name, _)| name.to_owned(),
        )
    } else {
        word(s, W::Spaces).to_owned()
    };
    touch(
        ButtonProps::new("kb-up", say(s, W::Up, &[("place", &above)]))
            .size(control(c.size))
            .kind(ButtonKind::Ghost)
            .glyph(&CHEVRON_LEFT)
            .view(c.t, PhoneState::knowledge_up),
        c,
    )
}

fn level(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let kb = &s.knowledge;
    let Some((name, nodes)) = shown(kb) else {
        return spaces(c, s);
    };
    let mut out = vec![
        up(c, s),
        grouped::section_label(c.t, "kb-place", name.to_owned()),
    ];
    if kb.trail.len() > 1 {
        let id = kb.trail.last().cloned().unwrap_or_default();
        out.push(touch(
            ButtonProps::new("kb-read-this", say(s, W::ReadThis, &[("title", name)]))
                .size(control(c.size))
                .kind(ButtonKind::Secondary)
                .view(c.t, move |s: &mut PhoneState| s.knowledge_open(id.clone())),
            c,
        ));
    }
    if nodes.is_empty() {
        out.push(status(c, "kb-empty", word(s, W::Empty).to_owned()));
    } else {
        out.push(
            GroupedCard::new(
                "kb-rows",
                grouped::inset(c.t, Some(Avatar::default_side(c.t))),
            )
            .rows(nodes.into_iter().map(|n| node_row(c, s, n)))
            .build(c.t),
        );
    }
    out
}

fn listing(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let leading = Some(Avatar::default_side(c.t));
    match &s.knowledge.load {
        PhoneKnowledgeLoad::Idle | PhoneKnowledgeLoad::Loading => vec![
            col()
                .key("kb-loading")
                .label(word(s, W::Loading))
                .busy(true)
                .w_full()
                .child(
                    GroupedCard::new("kb-skeleton", grouped::inset(c.t, leading))
                        .rows((0..4).map(|i| skeleton_row(c, format!("kb-row-{i}"), leading)))
                        .build(c.t),
                ),
        ],
        PhoneKnowledgeLoad::Failed(why) => vec![
            InlineNotice::new("kb-failed", format!("{} {why}", word(s, W::Failed)))
                .size_class(c.size)
                .action(word(s, W::Retry), PhoneState::knowledge_reload)
                .build(c.t),
        ],
        PhoneKnowledgeLoad::NotOffered => {
            vec![status(
                c,
                "kb-not-offered",
                word(s, W::NotOffered).to_owned(),
            )]
        },
        PhoneKnowledgeLoad::Ready => level(c, s),
    }
}

pub(crate) fn knowledge(c: &Ctx<'_>, s: &PhoneState) -> El {
    let mut children = Vec::new();
    // Why: a search needs the tree's call to have answered; until then the
    // field would be a dead control.
    if s.knowledge.load == PhoneKnowledgeLoad::Ready {
        children.extend(search::search(c, s));
    }
    children.extend(listing(c, s));
    grouped_page(c, s, "knowledge", word(s, W::Title), children)
}
