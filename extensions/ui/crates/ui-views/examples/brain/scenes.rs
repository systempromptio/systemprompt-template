//! The example's state and one named scene per picture of the Brain page.

use systemprompt_screens::brain::{Availability, BrainFailure, Load};
use systemprompt_ui_views::brain::{
    BrainLayout, BrainPage, BrainTab, FactActs, FactForm, FactOpen, FieldInput, FieldsForm, Place,
    ProposalQueue, Replay, ReplaySummary, Resolving, SubjectGraph, SubjectOpen,
};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::graph::FocusDepth;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::ColumnDrag;
use systemprompt_ui_views::transcript::RowRef;

use crate::frame_state::FrameDemo;
use systemprompt_ui_views::brain::fixtures::{data, data_more};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Centre,
    Fact,
    Pane,
}

pub(crate) struct BrainDemo {
    pub(crate) brain: BrainPage,
    pub(crate) search: TextEdit,
    pub(crate) shown: Mode,
    pub(crate) drawer: DrawerState,
    pub(crate) columns: ColumnDrag,
    pub(crate) frame: FrameDemo,
}

fn page() -> BrainPage {
    BrainPage {
        availability: Availability::Ready,
        facts: data::ready(data::facts()),
        filters: data::filters(None),
        kind_list: data::kinds(),
        topics: data::topics(),
        overview: data::ready(data::overview()),
        recalls: data::ready(data_more::recalls()),
        disputes: data::ready(data_more::disputes()),
        queue: ProposalQueue {
            cards: data::ready(data_more::proposals()),
            ..ProposalQueue::default()
        },
        place: Place::Centre,
        admin: true,
        ..BrainPage::default()
    }
}

impl Default for BrainDemo {
    fn default() -> Self {
        Self {
            brain: page(),
            search: TextEdit::default(),
            shown: Mode::Centre,
            drawer: DrawerState::default(),
            columns: ColumnDrag::default(),
            frame: FrameDemo::default(),
        }
    }
}

fn on(s: &mut BrainDemo, tab: BrainTab) {
    s.brain = page();
    s.brain.tab = tab;
    s.shown = Mode::Centre;
}

fn fact(s: &mut BrainDemo, acts: impl FnOnce(&mut FactActs)) {
    on(s, BrainTab::Facts);
    s.shown = Mode::Fact;
    s.brain.selected = Some(RowRef("f1".to_owned()));
    let mut held = FactActs {
        row: data::facts().into_iter().find(|f| f.id.as_str() == "f1"),
        can_erase: true,
        can_edit: true,
        ..FactActs::default()
    };
    acts(&mut held);
    s.brain.open = Some(FactOpen {
        id: RowRef("f1".to_owned()),
        title: "Decision · acme".to_owned(),
        body: data::ready(data::body()),
        locale: Locale::En,
        why: Load::Idle,
        acts: held,
    });
}

fn graph(s: &mut BrainDemo, truncated: bool) {
    on(s, BrainTab::Graph);
    s.brain.subjects.graph = data::ready(data_more::graph(truncated));
}

fn pane(s: &mut BrainDemo, tab: BrainTab) {
    on(s, tab);
    s.brain.place = Place::Pane;
    s.shown = Mode::Pane;
}

type Scene = (&'static str, fn(&mut BrainDemo));

pub(crate) const SCENES: &[Scene] = &[
    ("overview", |s| on(s, BrainTab::Overview)),
    ("facts-list", |s| on(s, BrainTab::Facts)),
    ("facts-cards", |s| {
        on(s, BrainTab::Facts);
        s.brain.layout = BrainLayout::Cards;
    }),
    ("fact-view", |s| fact(s, |_| {})),
    ("fact-readonly", |s| {
        fact(s, |a| {
            a.can_edit = false;
            a.can_erase = false;
            if let Some(row) = a.row.as_mut() {
                row.can_govern = false;
                row.can_confirm = false;
                row.can_remove = false;
            }
        });
        s.brain.admin = false;
    }),
    ("fact-edit", |s| {
        fact(s, |a| a.editing = Some(data::editing()));
    }),
    ("fact-erase", |s| fact(s, |a| a.erasing = true)),
    ("graph", |s| graph(s, false)),
    ("graph-focus", |s| {
        graph(s, false);
        s.brain.graph.selected = Some("client:acme".to_owned());
        s.brain.graph.focus_on("client:acme", FocusDepth::One);
        s.brain.subjects.open = Some(SubjectOpen {
            id: RowRef("client:acme".to_owned()),
            label: "Acme".to_owned(),
            facts: data::ready(
                data::facts()
                    .into_iter()
                    .filter(|f| f.subject == "client:acme")
                    .collect(),
            ),
        });
    }),
    ("graph-truncated", |s| graph(s, true)),
    ("activity", |s| on(s, BrainTab::Activity)),
    ("activity-open", |s| {
        on(s, BrainTab::Activity);
        s.brain.open_recall = Some((
            RowRef("r1".to_owned()),
            data::ready(data_more::recall_open()),
        ));
    }),
    ("review-resolve", |s| {
        on(s, BrainTab::Review);
        s.brain.resolving = Some(Resolving {
            id: RowRef("d1".to_owned()),
            note: TextEdit::new("Confirmed with finance"),
            ..Resolving::default()
        });
    }),
    ("review-replay", |s| {
        on(s, BrainTab::Review);
        s.brain.replay = Some(Replay {
            id: RowRef("p1".to_owned()),
            report: data::ready(ReplaySummary {
                events: 1_240,
                create: 4,
                revise: 12,
                dispute: 1,
                unchanged: 220,
                failed: 0,
            }),
        });
    }),
    ("add-fact", |s| {
        on(s, BrainTab::Facts);
        let kinds = data::kinds();
        let fields = kinds[1]
            .fields
            .iter()
            .filter(|f| f.name != kinds[1].subject)
            .map(|f| FieldInput {
                fixed: false,
                ..FieldInput::of(f, "")
            })
            .collect();
        s.brain.form = Some(FactForm {
            kinds,
            kind: Some("preference".to_owned()),
            subject: TextEdit::new("dana"),
            fields: FieldsForm {
                fields,
                ..FieldsForm::default()
            },
        });
    }),
    ("empty", |s| {
        on(s, BrainTab::Graph);
        s.brain.subjects.graph = data::ready(SubjectGraph::default());
    }),
    ("refused", |s| {
        on(s, BrainTab::Overview);
        s.brain.overview = Load::Failed(BrainFailure::Forbidden);
    }),
    ("review-empty", |s| {
        on(s, BrainTab::Review);
        s.brain.facts = data::ready(Vec::new());
        s.brain.disputes = data::ready(Vec::new());
        s.brain.queue.cards = data::ready(Vec::new());
    }),
    ("facts-loading", |s| {
        on(s, BrainTab::Facts);
        s.brain.facts = Load::Loading;
    }),
    ("loading", |s| {
        on(s, BrainTab::Overview);
        s.brain.overview = Load::Loading;
    }),
    ("pane-facts", |s| pane(s, BrainTab::Facts)),
    ("pane-graph", |s| {
        pane(s, BrainTab::Graph);
        s.brain.subjects.graph = data::ready(data_more::graph(false));
    }),
    ("facts-es", |s| {
        on(s, BrainTab::Facts);
        s.brain.locale = Locale::Es;
    }),
];
