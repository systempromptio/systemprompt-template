//! Who the caller can message (only the agents their permissions reach; a
//! person by name, username or id, or by their whole verified email
//! address, never by a prefix of one), the public groups they can browse, and
//! the turn budget of a conversation with agents, which only a member, its
//! creator or its turn owner refills.

use systemprompt::identifiers::UserId;
use systemprompt::users::User;
use systemprompt_messaging_wire::MemberKind;

use super::{MessagingService, is_active_person};
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::{ChannelList, ConversationView, Directory, Person, RefillTurns};
use crate::repository::ConversationRepository;
use crate::rules::refilled_turns;

const DIRECTORY_PAGE: i64 = 50;

fn person_of(user: User) -> Person {
    Person {
        id: user.id,
        username: user.name,
        display_name: user.display_name,
    }
}

impl MessagingService {
    pub(crate) async fn directory(
        &self,
        user: &UserId,
        query: Option<&str>,
    ) -> Result<Directory, MessagingError> {
        let me = self
            .users
            .find_by_id(user)
            .await?
            .map(person_of)
            .ok_or_else(|| MessagingError::UnknownMember(user.as_str().to_owned()))?;
        let query = query.unwrap_or_default().trim();
        let people = self
            .users
            .search_active_people(query, DIRECTORY_PAGE)
            .await?
            .into_iter()
            .filter(|person| &person.id != user && is_active_person(person))
            .map(person_of)
            .collect();
        let held = self.held_permissions(user).await?;
        Ok(Directory {
            me,
            people,
            agents: self.agents.list(query, Some(&held)),
        })
    }

    pub(crate) async fn channels(&self, user: &UserId) -> Result<ChannelList, MessagingError> {
        let channels = self.conversations.list_public_channels(user).await?;
        Ok(ChannelList { channels })
    }

    pub(crate) async fn refill_turns(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        request: RefillTurns,
    ) -> Result<ConversationView, MessagingError> {
        self.require_steward(conversation, user).await?;
        let has_agent = self
            .conversations
            .list_members(conversation)
            .await?
            .iter()
            .any(|member| member.kind() == MemberKind::Agent);
        if !has_agent {
            return Err(MessagingError::Invalid(
                "only a conversation with agents has turns",
            ));
        }
        let mut tx = self.conversations.begin().await?;
        ConversationRepository::set_turn_budget(
            &mut tx,
            conversation,
            refilled_turns(request.turns),
        )
        .await?;
        #[cfg(feature = "agent-replies")]
        ConversationRepository::set_turn_owner(&mut tx, conversation, user).await?;
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        #[cfg(feature = "agent-replies")]
        self.respond_after(conversation, None);
        self.view_for(conversation, user).await
    }
}
