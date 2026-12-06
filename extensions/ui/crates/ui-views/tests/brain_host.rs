// The Brain test host: the page, the search text, the size it is drawn at
// and the intents a press sent. A decision is drawn in flight as the host's
// state would hold it; the test settles it.

use systemprompt_screens::brain::{Decision, DecisionOutcome, Load};
use systemprompt_ui_views::brain::{BrainHost, BrainIntent, BrainPage, brain_page, fact_detail};
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, Tx, row};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{fixture, tokens};

pub(crate) struct BrainApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub page: BrainPage,
    pub search: TextEdit,
    pub intents: Vec<BrainIntent>,
}

impl BrainApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            page: fixture::brain(Load::Ready(fixture::facts())),
            search: TextEdit::default(),
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        self.size.tokens(tokens(self.brand, self.dark))
    }
}

pub(crate) fn apply(app: &mut BrainApp, intent: BrainIntent) {
    app.intents.push(intent.clone());
    match intent {
        BrainIntent::Accept(id) => app.page.queue.pending = Some((id, Decision::Approve)),
        BrainIntent::Reject(id) => app.page.queue.pending = Some((id, Decision::Reject)),
        BrainIntent::OpenFact(id) => {
            app.page.selected = Some(id.clone());
            app.page.open = Some(fixture::fact_open(
                id.as_str(),
                Load::Ready(fixture::fact_body()),
            ));
        },
        BrainIntent::CloseFact => {
            app.page.selected = None;
            app.page.open = None;
        },
        _ => {},
    }
}

// Why: what the host does when the instance answers a decision: on success
// the card leaves the queue, on refusal it stays with the reason; either
// way the settled haptic plays.
pub(crate) fn settle_decision(
    app: &mut BrainApp,
    tx: &mut Tx,
    result: Result<(), systemprompt_screens::brain::BrainFailure>,
) {
    let Some((id, decision)) = app.page.queue.pending.take() else {
        return;
    };
    let outcome = match result {
        Ok(()) => {
            if let Load::Ready(cards) = &mut app.page.queue.cards {
                cards.retain(|c| c.id != id);
            }
            DecisionOutcome::Done(decision)
        },
        Err(failure) => DecisionOutcome::Failed(decision, failure),
    };
    tx.haptic(systemprompt_ui_views::brain::settled_haptic(outcome));
    app.page.queue.outcome = Some((id, outcome));
}

pub(crate) fn card(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) const HOST: BrainHost<BrainApp> = BrainHost {
    search: |a| &mut a.search,
    graph: |a| &mut a.page.graph,
    send: apply,
    subject: |a| &mut a.search,
    field: |a, _| &mut a.search,
    edit_field: |a, _| &mut a.search,
    note: |a| &mut a.search,
    find: |a| &mut a.search,
};

// Why: the detail's slot is always there, so the page keeps its width.
pub(crate) fn view(app: &BrainApp, _: &mut Cx<BrainApp>) -> El {
    let t = app.tokens();
    let width = if app.size.is_compact() { 0.0 } else { 360.0 };
    let slot = row().key("inspector-slot").w(width).h_full();
    let slot = match &app.page.open {
        Some(open) => slot.child(fact_detail(t, open, app.size, HOST)),
        None => slot,
    };
    row()
        .key("host")
        .w_full()
        .h_full()
        .child(
            row()
                .key("main")
                .grow(1.0)
                .min_w(t.layout.space.none)
                .h_full()
                .child(brain_page(t, &app.page, &app.search, HOST, app.size)),
        )
        .child(slot)
}
