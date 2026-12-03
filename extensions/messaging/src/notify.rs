//! The member's notification seams for `message.posted`.
//!
//! [`MessagePostedRouter`] raises each direct recipient of a posted message
//! (the other member of a DM, or a member mentioned in a channel) to `human`
//! attention. [`ConversationVisibility`] answers the `msg_conversation`
//! subject kind: a reader sees the notification, and its excerpt, only while
//! they are a member of the conversation.

use systemprompt::extension::{
    NotificationRouter, NotificationRouterError, ResourceVisibility, Visibility, VisibilityError,
};
use systemprompt::identifiers::UserId;
use systemprompt::models::notifications::{
    Attention, AttentionReason, NotificationEvent, RecipientDecision, RoutePlan, SubjectRef,
};

use crate::ids::ConversationId;
use crate::repository::ConversationRepository;

pub(crate) const MESSAGE_POSTED: &str = "message.posted";
pub(crate) const SUBJECT_KIND: &str = "msg_conversation";
const SUBJECT_KINDS: &[&str] = &[SUBJECT_KIND];

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct MessagePostedRouter;

#[async_trait::async_trait]
impl NotificationRouter for MessagePostedRouter {
    fn name(&self) -> &'static str {
        "messaging"
    }

    async fn route(&self, event: &NotificationEvent) -> Result<RoutePlan, NotificationRouterError> {
        if event.kind.as_str() != MESSAGE_POSTED {
            return Ok(RoutePlan::default());
        }
        let recipients = event
            .direct_recipients
            .iter()
            .filter(|recipient| recipient.user != event.actor)
            .map(|recipient| RecipientDecision {
                user: recipient.user.clone(),
                attention: Attention::Human,
                reason: AttentionReason::Sender,
            })
            .collect();
        Ok(RoutePlan {
            recipients,
            stream: None,
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ConversationVisibility {
    conversations: ConversationRepository,
}

impl ConversationVisibility {
    pub(crate) const fn new(conversations: ConversationRepository) -> Self {
        Self { conversations }
    }
}

#[async_trait::async_trait]
impl ResourceVisibility for ConversationVisibility {
    fn kinds(&self) -> &'static [&'static str] {
        SUBJECT_KINDS
    }

    async fn visible(
        &self,
        subject: &SubjectRef,
        reader: &UserId,
    ) -> Result<Visibility, VisibilityError> {
        if subject.kind != SUBJECT_KIND {
            return Ok(Visibility::Hidden);
        }
        let conversation = ConversationId::new(subject.id.as_str());
        let member = self
            .conversations
            .find_kind_if_member(&conversation, reader)
            .await?;
        Ok(member.map_or(Visibility::Hidden, |_| Visibility::Visible {
            excerpt_allowed: true,
        }))
    }
}

pub(crate) fn posted_event(
    actor: &UserId,
    conversation: &ConversationId,
    title: String,
    excerpt: &str,
    recipients: &[UserId],
) -> Result<NotificationEvent, crate::MessagingError> {
    let kind = systemprompt::models::notifications::NotificationKind::new(MESSAGE_POSTED)?;
    let event = recipients.iter().fold(
        NotificationEvent::new(kind, actor.clone(), chrono::Utc::now())
            .with_subject(SubjectRef::new(SUBJECT_KIND, conversation.as_str()))
            .with_title(title)
            .with_body(excerpt_of(excerpt)),
        |event, user| event.with_direct_recipient(user.clone(), Some(Attention::Human)),
    );
    Ok(event)
}

pub(crate) fn excerpt_of(body: &str) -> String {
    const MAX: usize = 200;
    if body.chars().count() <= MAX {
        return body.to_owned();
    }
    let mut cut: String = body.chars().take(MAX).collect();
    cut.push_str("...");
    cut
}
