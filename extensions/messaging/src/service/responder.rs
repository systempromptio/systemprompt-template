//! Agent replies in a conversation: who speaks next, the turn budget, the
//! invocation with its transcript, and the stop line when no agent answers.

use std::sync::Arc;
use std::time::Duration;

use systemprompt::identifiers::{AgentName, ContextId, UserId};
use systemprompt::traits::{AgentInvocation, AgentInvoker, BackgroundTasks};
use systemprompt_messaging_wire::system::{AGENT_UNAVAILABLE, TURN_BUDGET_SPENT};
use systemprompt_messaging_wire::{ConversationClass, ConversationKind, MemberKind};

use super::MessagingService;
use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::rules::{MAX_BODY_CHARS, conversation_class};
use crate::turns::{
    CONTEXT_PLATFORM, Line, MAX_TRANSCRIPT_CHARS, TRANSCRIPT_MESSAGES, agent_prompt, chain_trigger,
    continues_chain, reply_targets, spends_turns, truncate_chars, turn_budget_spent_already,
    unseen,
};

const REPLY_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone)]
pub(crate) struct AgentReplies {
    invoker: Option<Arc<dyn AgentInvoker>>,
    tasks: BackgroundTasks,
}

impl AgentReplies {
    pub(crate) fn new(invoker: Option<Arc<dyn AgentInvoker>>, tasks: BackgroundTasks) -> Self {
        Self { invoker, tasks }
    }
}

struct Turn {
    class: ConversationClass,
    agents: Vec<String>,
    acting: UserId,
    trigger: Line,
    earlier: Vec<Line>,
}

enum Outcome {
    Replied,
    Stopped,
}

impl MessagingService {
    pub(crate) fn respond_after(
        &self,
        conversation: &ConversationId,
        trigger: Option<ChatMessageId>,
    ) {
        let Some(replies) = self.replies.clone() else {
            return;
        };
        let service = self.clone();
        let conversation = conversation.clone();
        replies.tasks.spawn("messaging_agent_responder", async move {
            if let Err(error) = service.respond(&conversation, trigger.as_ref()).await {
                tracing::warn!(conversation = %conversation.as_str(), %error, "agent responder failed");
            }
        });
    }

    async fn respond(
        &self,
        conversation: &ConversationId,
        trigger: Option<&ChatMessageId>,
    ) -> Result<(), MessagingError> {
        let lock = self.conversations.lock_responder(conversation).await?;
        let outcome = self.run_chain(conversation, trigger).await;
        let released = lock.release().await;
        outcome?;
        released?;
        Ok(())
    }

    async fn run_chain(
        &self,
        conversation: &ConversationId,
        mut trigger: Option<&ChatMessageId>,
    ) -> Result<(), MessagingError> {
        loop {
            let Some(turn) = self.next_turn(conversation, trigger).await? else {
                return Ok(());
            };
            trigger = None;
            let targets = reply_targets(
                turn.class,
                turn.trigger.author_kind,
                &turn.trigger.author_id,
                &turn.trigger.body,
                &turn.agents,
            );
            if targets.is_empty() {
                return Ok(());
            }
            for agent in &targets {
                if let Outcome::Stopped = self.take_turn(conversation, &turn, agent).await? {
                    return Ok(());
                }
            }
            if !continues_chain(turn.class) {
                return Ok(());
            }
        }
    }

    async fn take_turn(
        &self,
        conversation: &ConversationId,
        turn: &Turn,
        agent: &str,
    ) -> Result<Outcome, MessagingError> {
        if spends_turns(turn.class)
            && self
                .conversations
                .update_spend_turn(conversation)
                .await?
                .is_none()
        {
            let mut lines = turn.earlier.clone();
            lines.push(turn.trigger.clone());
            if !turn_budget_spent_already(&lines, TURN_BUDGET_SPENT) {
                self.post_system(conversation, TURN_BUDGET_SPENT).await?;
            }
            return Ok(Outcome::Stopped);
        }
        let prompt = agent_prompt(
            unseen(&turn.earlier, agent),
            &turn.trigger,
            MAX_TRANSCRIPT_CHARS,
        );
        match self.invoke(conversation, &turn.acting, agent, prompt).await {
            Some(reply) => {
                let human = (turn.class == ConversationClass::Agent).then_some(&turn.acting);
                self.post_reply(conversation, agent, &reply, human).await?;
                Ok(Outcome::Replied)
            },
            None => {
                self.post_system(conversation, AGENT_UNAVAILABLE).await?;
                Ok(Outcome::Stopped)
            },
        }
    }

    async fn invoke(
        &self,
        conversation: &ConversationId,
        acting: &UserId,
        agent: &str,
        text: String,
    ) -> Option<String> {
        let invoker = self.replies.as_ref()?.invoker.as_ref()?;
        let name = match AgentName::try_new(agent) {
            Ok(name) => name,
            Err(error) => {
                tracing::warn!(agent, %error, "agent member has no valid agent name");
                return None;
            },
        };
        let request = AgentInvocation {
            user: acting.clone(),
            agent: name,
            context: ContextId::derived_from_messaging(
                CONTEXT_PLATFORM,
                conversation.as_str(),
                agent,
            ),
            text,
        };
        match tokio::time::timeout(REPLY_TIMEOUT, invoker.invoke(request)).await {
            Ok(Ok(reply)) if !reply.text.trim().is_empty() => {
                Some(truncate_chars(reply.text.trim(), MAX_BODY_CHARS))
            },
            Ok(Ok(_)) => {
                tracing::warn!(conversation = %conversation.as_str(), agent, "agent replied with no text");
                None
            },
            Ok(Err(error)) => {
                tracing::warn!(conversation = %conversation.as_str(), agent, %error, "agent invocation failed");
                None
            },
            Err(_) => {
                tracing::warn!(conversation = %conversation.as_str(), agent, "agent invocation timed out");
                None
            },
        }
    }

    async fn next_turn(
        &self,
        conversation: &ConversationId,
        trigger: Option<&ChatMessageId>,
    ) -> Result<Option<Turn>, MessagingError> {
        let Some(facts) = self.conversations.find_turn_facts(conversation).await? else {
            return Ok(None);
        };
        let members = self.conversations.list_members(conversation).await?;
        let kinds: Vec<MemberKind> = members.iter().map(|member| member.kind()).collect();
        let class = conversation_class(
            ConversationKind::from_stored(&facts.kind),
            facts.agent_only,
            &kinds,
        );
        let agents: Vec<String> = members
            .iter()
            .filter(|member| member.kind() == MemberKind::Agent)
            .map(|member| member.id.clone())
            .collect();
        if agents.is_empty() {
            return Ok(None);
        }
        let rows = self
            .messages
            .list_page(conversation, None, None, TRANSCRIPT_MESSAGES)
            .await?;
        let mut lines = self.lines(rows).await?;
        let position = match trigger {
            Some(id) => lines.iter().rposition(|(row_id, _)| row_id == id),
            None => chain_trigger(
                &lines
                    .iter()
                    .map(|(_, line)| line.clone())
                    .collect::<Vec<_>>(),
            )
            .and_then(|found| lines.iter().rposition(|(_, line)| line == found)),
        };
        let Some(position) = position else {
            return Ok(None);
        };
        lines.truncate(position + 1);
        let Some((_, trigger)) = lines.pop() else {
            return Ok(None);
        };
        let acting = if class == ConversationClass::AgentOnly {
            UserId::new(facts.owner)
        } else {
            UserId::new(trigger.author_id.as_str())
        };
        Ok(Some(Turn {
            class,
            agents,
            acting,
            trigger,
            earlier: lines.into_iter().map(|(_, line)| line).collect(),
        }))
    }
}
