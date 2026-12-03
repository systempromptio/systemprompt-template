//! The Members destination's calls to the messaging member.

use super::client::{Call, MembersClient};
use super::error::MembersError;
use super::people::{PeopleEffect, PeopleEvent};
use super::wire_messages::ConversationView;
use super::wire_people::{CreateConversation, PersonPage};

const BASE: &str = "/api/messaging";
const PAGE: &str = "50";

async fn create(
    client: &MembersClient,
    body: CreateConversation,
) -> Result<ConversationView, MembersError> {
    let call = Call::post(
        "POST /api/messaging/conversations",
        format!("{BASE}/conversations"),
    );
    client.json(call, Some(&body)).await
}

pub async fn run(client: &MembersClient, effect: PeopleEffect) -> PeopleEvent {
    match effect {
        PeopleEffect::List { query, cursor } => {
            let call = Call::get("GET /api/messaging/people", format!("{BASE}/people"))
                .with("query", query)
                .with("cursor", cursor.clone().unwrap_or_default())
                .with("limit", PAGE);
            PeopleEvent::Listed {
                appended: cursor.is_some(),
                result: client.get::<PersonPage>(call).await,
            }
        },
        PeopleEffect::StartDm(with) => PeopleEvent::Started {
            group: false,
            result: create(client, CreateConversation::Dm { with }).await,
        },
        PeopleEffect::StartGroup { name, members } => PeopleEvent::Started {
            group: true,
            result: create(client, CreateConversation::Channel { name, members }).await,
        },
    }
}

#[must_use]
pub fn refused(effect: PeopleEffect, cause: MembersError) -> PeopleEvent {
    match effect {
        PeopleEffect::List { cursor, .. } => PeopleEvent::Listed {
            appended: cursor.is_some(),
            result: Err(cause),
        },
        PeopleEffect::StartDm(_) => PeopleEvent::Started {
            group: false,
            result: Err(cause),
        },
        PeopleEffect::StartGroup { .. } => PeopleEvent::Started {
            group: true,
            result: Err(cause),
        },
    }
}
