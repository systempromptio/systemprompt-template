//! Who a post reaches: the people it notifies and the agents it addresses,
//! from the conversation's kind, its agent-only flag and the `@` mentions.

use systemprompt::identifiers::UserId;
use systemprompt_messaging_wire::MemberKind;

use super::MessagingService;
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::mentioned_names;
use crate::repository::MemberRow;

pub(super) fn member_agents(members: &[MemberRow]) -> Vec<String> {
    members
        .iter()
        .filter(|member| member.kind() == MemberKind::Agent)
        .map(|member| member.id.clone())
        .collect()
}

pub(super) struct Mentions {
    pub(super) people: Vec<UserId>,
    pub(super) agents: Vec<String>,
}

impl MessagingService {
    pub(super) async fn is_agent_only(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<bool, MessagingError> {
        Ok(self
            .conversations
            .find_access_facts(conversation, user)
            .await?
            .is_some_and(|facts| facts.agent_only))
    }

    pub(super) async fn mentioned(
        &self,
        members: &[MemberRow],
        author: &UserId,
        body: &str,
    ) -> Result<Mentions, MessagingError> {
        let names = mentioned_names(body);
        if names.is_empty() {
            return Ok(Mentions {
                people: Vec::new(),
                agents: Vec::new(),
            });
        }
        let member_people: Vec<UserId> = members
            .iter()
            .filter(|member| member.kind() == MemberKind::User)
            .map(|member| UserId::new(member.id.as_str()))
            .collect();
        let mut people: Vec<UserId> = self
            .users
            .find_by_ids(&member_people)
            .await?
            .into_iter()
            .filter(|user| names.contains(&user.name.to_lowercase()))
            .map(|user| user.id)
            .collect();
        people.retain(|candidate| candidate != author);
        people.sort();
        people.dedup();
        let agents = members
            .iter()
            .filter(|member| {
                member.kind() == MemberKind::Agent && names.contains(&member.id.to_lowercase())
            })
            .map(|member| member.id.clone())
            .collect();
        Ok(Mentions { people, agents })
    }
}
