//! Messaging identifiers.
//!
//! Each is a bare string on the wire and in its column: a conversation, a
//! message, and a member, which names a user id for a person and the agent's
//! name for an agent. With the `sqlx` feature they bind and decode as text
//! (`AS "col!: ConversationId"`); with `generate` the server mints UUIDs.

macro_rules! wire_id {
    ($($name:ident),+ $(,)?) => {
        $(
            #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
            #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
            #[cfg_attr(feature = "sqlx", derive(sqlx::Type))]
            #[cfg_attr(feature = "sqlx", sqlx(transparent))]
            #[serde(transparent)]
            pub struct $name(String);

            impl $name {
                #[must_use]
                pub fn new(value: impl Into<String>) -> Self {
                    Self(value.into())
                }

                #[must_use]
                pub fn as_str(&self) -> &str {
                    &self.0
                }
            }

            impl std::fmt::Display for $name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str(&self.0)
                }
            }

            impl From<String> for $name {
                fn from(value: String) -> Self {
                    Self(value)
                }
            }

            #[cfg(feature = "generate")]
            impl $name {
                #[must_use]
                pub fn generate() -> Self {
                    Self(uuid::Uuid::new_v4().to_string())
                }
            }
        )+
    };
}

wire_id!(ConversationId, ChatMessageId, MemberId);
