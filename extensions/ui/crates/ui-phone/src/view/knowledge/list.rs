//! The knowledge base's list: the spaces, then one level of a space at a
//! time, with the way up, the page itself to read and a new page where this
//! account may add one.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::Withheld;
use systemprompt_ui_components::glyphs::CHEVRON_LEFT;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit;
use systemprompt_ui_sections::knowledge::{KnowledgeIntent, KnowledgeLoad, PageNode, Place};

use super::super::nav::glyph_box;
use super::super::states::{scroll_page, skeleton_row};
use super::super::{Ctx, control, touch};
use super::words::PhoneKnowledgeWords as W;
use super::{button, notice, over, say, search, send, status, word};
use crate::state::PhoneState;

fn node_row(c: &Ctx<'_>, s: &PhoneState, node: &PageNode) -> El {
    let pages = s.knowledge.has_pages(&node.id);
    let kind = word(s, if pages { W::HasPages } else { W::DocumentKind });
    let glyph = if pages { &kit::FOLDER } else { &kit::FILE_TEXT };
    let intent = if pages {
        KnowledgeIntent::Drill(node.id.clone())
    } else {
        KnowledgeIntent::Open(node.id.clone())
    };
    GroupedRow::new(format!("kb-doc-{}", node.id), node.title.clone())
        .subtitle(kind)
        .leading(glyph_box(c, glyph))
        .label(format!("{}, {kind}", node.title))
        .chevron()
        .on_press(send(intent))
        .build(c.t)
}

fn spaces(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let kb = &s.knowledge;
    if kb.spaces.is_empty() {
        return vec![status(c, "kb-empty", word(s, W::NoSpaces).to_owned())];
    }
    let kind = word(s, W::SpaceKind);
    let rows = kb.spaces.iter().map(|space| {
        GroupedRow::new(format!("kb-space-{}", space.id), space.name.clone())
            .subtitle(kind)
            .leading(glyph_box(c, &kit::FOLDER))
            .label(format!("{}, {kind}", space.name))
            .chevron()
            .on_press(send(KnowledgeIntent::Drill(space.id.clone())))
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
    let above = s
        .knowledge
        .above()
        .map_or_else(|| word(s, W::Spaces).to_owned(), |p| p.name().to_owned());
    touch(
        ButtonProps::new("kb-up", say(s, W::Up, &[("place", &above)]))
            .size(control(c.size))
            .kind(ButtonKind::Ghost)
            .glyph(&CHEVRON_LEFT)
            .view(c.t, send(KnowledgeIntent::Up)),
        c,
    )
}

fn level(c: &Ctx<'_>, s: &PhoneState, place: &Place<'_>) -> Vec<El> {
    let name = place.name();
    let mut out = vec![
        up(c, s),
        grouped::section_label(c.t, "kb-place", name.to_owned()),
    ];
    if let Some(page) = place.page {
        let words = say(s, W::ReadThis, &[("title", name)]);
        let open = KnowledgeIntent::Open(page.id.clone());
        let look = ("kb-read-this", words.as_str(), ButtonKind::Secondary);
        out.push(button(c, look, false, open));
    }
    if place.nodes.is_empty() {
        out.push(status(c, "kb-empty", word(s, W::Empty).to_owned()));
    } else {
        out.push(
            GroupedCard::new(
                "kb-rows",
                grouped::inset(c.t, Some(Avatar::default_side(c.t))),
            )
            .rows(place.nodes.iter().map(|n| node_row(c, s, n)))
            .build(c.t),
        );
    }
    if place.space.may_write {
        let look = ("kb-new", word(s, W::NewPage), ButtonKind::Primary);
        out.push(button(c, look, false, KnowledgeIntent::NewPage));
    }
    out
}

fn listing(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let leading = Some(Avatar::default_side(c.t));
    match s.knowledge.load {
        KnowledgeLoad::Idle | KnowledgeLoad::Loading => vec![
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
        // Why: a reason that stands is stated; anything else may be tried
        // again.
        KnowledgeLoad::Failed(problem) if problem.is_standing() || problem.is_absent() => {
            let why = problem.text(s.locale);
            let said = Withheld::new("kb-withheld", &kit::FILE_TEXT, word(s, W::NotHere), why);
            let said = if problem.is_absent() {
                said.retry(
                    "kb-retry",
                    word(s, W::Retry),
                    send(KnowledgeIntent::Refresh),
                )
            } else {
                said
            };
            vec![said.build(c.t)]
        },
        KnowledgeLoad::Failed(problem) => {
            let why = problem.text(s.locale);
            vec![
                Callout::new("kb-failed", CalloutTone::Danger, word(s, W::Failed), why)
                    .size_class(c.size)
                    .action(word(s, W::Retry), send(KnowledgeIntent::Refresh))
                    .build(c.t),
            ]
        },
        KnowledgeLoad::Ready => s
            .knowledge
            .place()
            .map_or_else(|| spaces(c, s), |place| level(c, s, &place)),
    }
}

pub(crate) fn knowledge(c: &Ctx<'_>, s: &PhoneState) -> El {
    over::over(c, s, false);
    let mut children: Vec<El> = notice(c, s).into_iter().collect();
    // Why: a search needs the tree's call to have answered; until then the
    // field would be a dead control.
    if s.knowledge.load == KnowledgeLoad::Ready {
        children.extend(search::search(c, s));
    }
    children.extend(listing(c, s));
    scroll_page(c, s, "knowledge", word(s, W::Title), children)
}
