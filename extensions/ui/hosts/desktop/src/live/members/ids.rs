//! The typed ids of the messaging member's records, as its routes name them:
//! each a plain string on the wire, never mixed with another kind.

macro_rules! member_id {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {
        $(
            $(#[$meta])*
            #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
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
        )+
    };
}

member_id! {
    /// A messaging conversation.
    ConversationId,
    /// A message in a conversation.
    ChatMessageId,
    /// A user of the instance, as messaging names members and authors.
    MemberUserId,
}
