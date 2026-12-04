//! Each Brain effect carried out against the service, and the event it answers
//! with.

use chrono::{Duration, Utc};
use systemprompt_harness::members::brain::{BrainService, DisputeQuery, RecallsQuery, SearchQuery};
use systemprompt_models::brain::client::ReplayRequest;
use systemprompt_models::brain::views::DisputeState;

use super::super::Event;
use super::brain::{BrainEffect, BrainEvent};
use super::brain_intents::failure;

const PAGE: u32 = 50;
const REPLAY_DAYS: i64 = 30;

async fn reads(service: &BrainService, effect: BrainEffect) -> BrainEvent {
    match effect {
        BrainEffect::Overview => {
            BrainEvent::Overview(Box::new(service.overview().await.map_err(|e| failure(&e))))
        },
        BrainEffect::Kinds => BrainEvent::Kinds(service.kinds().await.map_err(|e| failure(&e))),
        BrainEffect::Topics => BrainEvent::Topics(service.topics().await.map_err(|e| failure(&e))),
        BrainEffect::Search {
            generation,
            query,
            filter,
        } => {
            let ask = SearchQuery {
                q: query,
                kind: filter.kind,
                statuses: filter.statuses,
                limit: Some(PAGE),
                ..SearchQuery::default()
            };
            let result = service.search(&ask).await.map_err(|e| failure(&e));
            BrainEvent::Searched { generation, result }
        },
        BrainEffect::Recalls {
            generation,
            mine,
            after,
        } => {
            let appending = after.is_some();
            let ask = RecallsQuery {
                mine,
                limit: Some(PAGE),
                after,
            };
            let result = service.recalls(&ask).await.map_err(|e| failure(&e));
            BrainEvent::Recalls {
                generation,
                appending,
                result,
            }
        },
        BrainEffect::Recall(id) => {
            let result = service.recall(&id).await.map_err(|e| failure(&e));
            BrainEvent::Recall {
                id,
                result: Box::new(result),
            }
        },
        BrainEffect::Graph { generation, query } => BrainEvent::Graph {
            generation,
            result: Box::new(service.graph(&query).await.map_err(|e| failure(&e))),
        },
        BrainEffect::Subject(subject) => {
            let result = service
                .subject(&subject, Some(PAGE), None)
                .await
                .map_err(|e| failure(&e));
            BrainEvent::Subject { subject, result }
        },
        BrainEffect::Disputes => {
            let ask = DisputeQuery {
                status: Some(DisputeState::Open),
                limit: Some(PAGE),
                ..DisputeQuery::default()
            };
            BrainEvent::Disputes(service.disputes(&ask).await.map_err(|e| failure(&e)))
        },
        other => writes(service, other).await,
    }
}

async fn writes(service: &BrainService, effect: BrainEffect) -> BrainEvent {
    match effect {
        BrainEffect::Resolve { id, request } => {
            let result = service
                .resolve_dispute(&id, &request)
                .await
                .map_err(|e| failure(&e));
            BrainEvent::Resolved { id, result }
        },
        BrainEffect::Replay(id) => {
            let until = Utc::now();
            let ask = ReplayRequest {
                since: until - Duration::days(REPLAY_DAYS),
                until,
            };
            let result = service.replay(&id, &ask).await.map_err(|e| failure(&e));
            BrainEvent::Replayed {
                id,
                result: Box::new(result),
            }
        },
        BrainEffect::Edit { id, fields } => {
            let result = service
                .edit_fields(&id, *fields)
                .await
                .map(|_| ())
                .map_err(|e| failure(&e));
            BrainEvent::Edited { id, result }
        },
        BrainEffect::Act { id, action } => super::brain_actions::run(service, id, action).await,
        BrainEffect::Facts {
            generation,
            filter,
            after,
        } => {
            let query = filter.page(after);
            let result = service.facts(&query).await.map_err(|e| failure(&e));
            BrainEvent::Facts { generation, result }
        },
        BrainEffect::Why(id) => {
            let result = service.why(&id, None).await.map_err(|e| failure(&e));
            BrainEvent::Why {
                result: Box::new(result),
                id,
            }
        },
        BrainEffect::Enter(fact) => BrainEvent::Entered(
            service
                .enter(&fact)
                .await
                .map(|_| ())
                .map_err(|e| failure(&e)),
        ),
        BrainEffect::Proposals => {
            BrainEvent::Proposals(service.proposals(None).await.map_err(|e| failure(&e)))
        },
        other => Box::pin(opened(service, other)).await,
    }
}

async fn opened(service: &BrainService, effect: BrainEffect) -> BrainEvent {
    match effect {
        BrainEffect::Fact(id) => {
            let (fact, timeline) = tokio::join!(service.fact(&id), service.timeline(&id));
            BrainEvent::Fact {
                fact: Box::new(fact.map_err(|e| failure(&e))),
                timeline: timeline.map_err(|e| failure(&e)),
                id,
            }
        },
        BrainEffect::Decide { id, approve } => {
            let result = if approve {
                service.approve(&id).await
            } else {
                service.reject(&id).await
            };
            BrainEvent::Decided {
                result: result.map_err(|e| failure(&e)),
                id,
            }
        },
        other => Box::pin(reads(service, other)).await,
    }
}

pub async fn run(service: BrainService, effect: BrainEffect) -> Event {
    Event::Brain(reads(&service, effect).await)
}
