//! [`MessagingExtension`]: the messaging member and its composition root.
//!
//! It contributes the four messaging tables and their migrations under
//! `schema/migrations/`, the `#team` seed, the user purge
//! and owner reassignment of every user-keyed column, the `message.posted`
//! router and `msg_conversation` visibility on the notifications slot, and
//! the route set and the `messages` MCP toolset. Its provide fn builds the repositories over the kernel's
//! pool, starts the replica's realtime fan-out on the pool's `LISTEN` hub and
//! reads the notification sink when the notifications member is admitted.

use std::sync::Arc;

use systemprompt::database::DbPool;
use systemprompt::extension::prelude::*;
use systemprompt::extension::{
    DynNotificationSink, NotificationRouter, ReassignAction, ResourceVisibility,
};
use systemprompt::manifest::ConfigView;
use systemprompt::mcp::host::ToolsetSlot;
use systemprompt::notifications::NotificationsSlot;

use crate::grants::DocumentGrants;
use crate::handlers::route_set;
use crate::mcp;
use crate::notify::{ConversationVisibility, MessagePostedRouter};
use crate::realtime::MessagingNotifier;
use crate::repository::{ConversationRepository, MessagingRepositories};
use crate::service::MessagingService;

const SCHEMAS: &[(&str, &str)] = &[
    ("msg_conversations", include_str!("../schema/msg_conversations.sql")),
    ("msg_members", include_str!("../schema/msg_members.sql")),
    ("msg_messages", include_str!("../schema/msg_messages.sql")),
    ("msg_attachments", include_str!("../schema/msg_attachments.sql")),
];

#[derive(Debug, Clone, Copy, Default)]
pub struct MessagingExtension;

impl MessagingExtension {
    pub const ID: &'static str = "messaging";
}

impl Extension for MessagingExtension {
    fn metadata(&self) -> ExtensionMetadata {
        ExtensionMetadata {
            id: Self::ID,
            name: "Team messaging",
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    fn contribute(&self, c: &mut Contributions<'_>) -> Result<(), ContributionError> {
        for (table, sql) in SCHEMAS {
            c.schema(SchemaDefinition::new(*table, *sql));
        }
        c.migrations(extension_migrations!());
        c.seed(Seed::new(
            "messaging_team_channel",
            include_str!("../schema/seeds/team_channel.sql"),
        ));
        contribute_ownership(c);
        contribute_notifications(c);
        c.provide::<Arc<MessagingService>, _>(|r: &Resolved<'_>| {
            let db = r.get::<DbPool>()?;
            let config = r.get::<Arc<ConfigView>>()?;
            let notifier = MessagingNotifier::spawn(r.tasks(), db.notifications());
            Ok(Arc::new(MessagingService::new(
                MessagingRepositories::new(&db),
                r.optional::<DynNotificationSink>(),
                DocumentGrants::new(&config.api_internal_url),
                notifier,
            )))
        })
        .routes(route_set());
        c.slot::<ToolsetSlot>().toolset(mcp::TOOLSET_ID, mcp::build);
        Ok(())
    }
}

fn contribute_ownership(c: &mut Contributions<'_>) {
    c.user_purge(UserPurgeTable {
        table: "msg_members",
        column: "user_id",
        predicate: None,
    })
    .user_purge(UserPurgeTable {
        table: "msg_messages",
        column: "author_id",
        predicate: None,
    })
    .owner_reassignment(OwnerReassignment {
        table: "msg_members",
        column: "user_id",
        action: ReassignAction::Update {
            touch: None,
            keep_target_on: &["conversation_id"],
        },
    })
    .owner_reassignment(OwnerReassignment {
        table: "msg_messages",
        column: "author_id",
        action: ReassignAction::UPDATE,
    })
    .owner_reassignment(OwnerReassignment {
        table: "msg_conversations",
        column: "created_by",
        action: ReassignAction::UPDATE,
    });
}

fn contribute_notifications(c: &mut Contributions<'_>) {
    c.slot::<NotificationsSlot>()
        .router(|_: &Resolved<'_>| -> Result<Arc<dyn NotificationRouter>, FactoryError> {
            Ok(Arc::new(MessagePostedRouter))
        })
        .resource_visibility(
            |r: &Resolved<'_>| -> Result<Arc<dyn ResourceVisibility>, FactoryError> {
                let db = r.get::<DbPool>()?;
                Ok(Arc::new(ConversationVisibility::new(
                    ConversationRepository::new(&db),
                )))
            },
        );
}
