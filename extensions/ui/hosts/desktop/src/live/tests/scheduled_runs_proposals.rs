//! The routine proposal card driven by the harness's desk: a proposal arrives
//! and is accepted into the store, accepted after an edit with the edited
//! fields, and rejected with its reason.

use systemprompt_routines::model::{ChatAnswer, ChatRequest, RoutineId, RoutineInstructions};
use systemprompt_routines::proposals::{DeskEvent, ProposalDesk};
use systemprompt_routines::store::{StoredRoutines, apply_edit};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::scheduled::proposals::{
    ProposalKind, ProposalStage, RoutineProposalIntent,
};
use systemprompt_ui_views::transcript::RowRef;
use tokio::runtime::Builder;
use tokio::task::JoinHandle;

use super::super::scheduled::runs::proposals::{ProposalCards, ProposalOutcome};

fn request(id: &str) -> ChatRequest {
    let raw = serde_json::json!({
        "id": id,
        "session": "chat-1",
        "kind": "propose",
        "proposal": {
            "name": "Morning digest",
            "repeat": "daily",
            "time": "08:30",
            "instructions": "Summarise the inbox"
        }
    });
    serde_json::from_value(raw).unwrap_or_else(|e| panic!("{e}"))
}

fn fresh() -> RoutineId {
    RoutineId::try_new("routine-1").unwrap_or_else(|e| panic!("{e}"))
}

fn asked(desk: &ProposalDesk, id: &str) -> JoinHandle<Option<ChatAnswer>> {
    let desk = desk.clone();
    let request = request(id);
    tokio::spawn(async move { desk.ask(request).await.ok() })
}

// Why: the card is seeded from what waits, as a window that opens late is.
async fn arrived(desk: &ProposalDesk, cards: &mut ProposalCards) {
    while desk.pending().requests.is_empty() {
        tokio::task::yield_now().await;
    }
    cards.seed(desk);
}

fn run<F: Future<Output = ()>>(test: F) {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
        .block_on(test);
}

#[test]
fn a_proposal_arrives_and_is_accepted_into_the_store() {
    run(async {
        let desk = ProposalDesk::new();
        let mut events = desk.subscribe();
        let mut cards = ProposalCards::default();
        let answer = asked(&desk, "req-1");
        let Ok(heard) = events.recv().await else {
            panic!("the desk tells the window");
        };
        assert!(matches!(heard, DeskEvent::Request(_)));
        cards.heard(heard);
        let card = cards.waiting().cloned().unwrap_or_else(|| panic!("a card"));
        assert_eq!(card.kind, ProposalKind::Create);
        assert_eq!(card.name, "Morning digest");

        let edit = cards.on_intent(
            &desk,
            RoutineProposalIntent::Accept(card.id.clone()),
            (fresh(), 0),
        );
        let Some(ProposalOutcome::Edit(edit)) = edit else {
            panic!("an accepted proposal is a store edit");
        };
        let mut store = StoredRoutines::default();
        apply_edit(&mut store, *edit, 0, None).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(store.routines.len(), 1);
        let said = answer
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("answered"));
        assert!(!said.error);
        assert!(cards.waiting().is_none());
        assert_eq!(cards.cards[0].stage, ProposalStage::Accepted);
    });
}

#[test]
fn an_edited_proposal_is_accepted_with_the_edited_fields() {
    run(async {
        let desk = ProposalDesk::new();
        let mut cards = ProposalCards::default();
        let answer = asked(&desk, "req-2");
        arrived(&desk, &mut cards).await;
        let row = RowRef("req-2".to_owned());
        cards.on_intent(
            &desk,
            RoutineProposalIntent::Edit(row.clone()),
            (fresh(), 0),
        );
        assert_eq!(cards.name.text, "Morning digest");
        cards.name = TextEdit::new("Evening digest");
        cards.instructions = TextEdit::new("Only unread mail");
        let edit = cards.on_intent(&desk, RoutineProposalIntent::Accept(row), (fresh(), 0));
        let mut store = StoredRoutines::default();
        let Some(ProposalOutcome::Edit(edit)) = edit else {
            panic!("a store edit");
        };
        apply_edit(&mut store, *edit, 0, None).unwrap_or_else(|e| panic!("{e}"));
        let definition = &store.routines[0].definition;
        assert_eq!(definition.name, "Evening digest");
        assert!(matches!(
            &definition.instructions,
            RoutineInstructions::Prompt { text } if text == "Only unread mail"
        ));
        assert!(
            definition
                .schedule
                .as_ref()
                .is_some_and(|s| s.cron == "30 08 * * *")
        );
        assert!(answer.await.ok().flatten().is_some_and(|said| !said.error));
    });
}

#[test]
fn a_proposal_is_rejected_with_its_reason() {
    run(async {
        let desk = ProposalDesk::new();
        let mut cards = ProposalCards::default();
        let answer = asked(&desk, "req-3");
        arrived(&desk, &mut cards).await;
        let row = RowRef("req-3".to_owned());
        cards.on_intent(
            &desk,
            RoutineProposalIntent::OpenReject(row.clone()),
            (fresh(), 0),
        );
        assert_eq!(cards.cards[0].stage, ProposalStage::Rejecting);
        cards.reason = TextEdit::new("Too early in the day");
        let edit = cards.on_intent(&desk, RoutineProposalIntent::reject(row), (fresh(), 0));
        assert!(edit.is_none(), "a rejection touches no store");
        let said = answer
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("answered"));
        assert!(said.error);
        assert!(said.text.contains("Too early in the day"));
        assert_eq!(
            cards.cards[0].stage,
            ProposalStage::Rejected {
                reason: Some("Too early in the day".to_owned())
            }
        );
    });
}

#[test]
fn a_withdrawn_request_drops_its_card() {
    run(async {
        let desk = ProposalDesk::new();
        let mut cards = ProposalCards::default();
        let answer = asked(&desk, "req-4");
        arrived(&desk, &mut cards).await;
        answer.abort();
        let mut events = desk.subscribe();
        while desk.pending().requests.len() == 1 {
            tokio::task::yield_now().await;
        }
        drop(events.try_recv());
        cards.heard(DeskEvent::Withdraw(
            systemprompt_routines::model::ChatWithdraw {
                id: systemprompt_routines::model::ChatRequestId::try_new("req-4")
                    .unwrap_or_else(|e| panic!("{e}")),
            },
        ));
        assert_eq!(cards.cards.len(), 0);
    });
}
