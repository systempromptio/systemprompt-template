//! Typed identifier newtypes local to the web extension.
//!
//! Core's `define_id!` derives `schemars::JsonSchema` and gates its sqlx
//! support on a feature of the invoking crate, so ids that only exist in this
//! workspace are declared with `web_define_id!` instead. The generated type
//! is `#[serde(transparent)]` and `#[sqlx(transparent)]`: the wire and
//! column shape stay a bare string, and `query_as!` can bind and decode it
//! with `AS "col!: GroupId"`.

pub use systemprompt::identifiers::{MarketplaceId, PluginId, TraceId, UserId};

macro_rules! web_define_id {
    ($name:ident) => {
        #[derive(
            Debug,
            Clone,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            serde::Serialize,
            serde::Deserialize,
            sqlx::Type,
        )]
        #[serde(transparent)]
        #[sqlx(transparent)]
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

            #[must_use]
            pub fn into_inner(self) -> String {
                self.0
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl PartialEq<&str> for $name {
            fn eq(&self, other: &&str) -> bool {
                self.0 == *other
            }
        }
    };
}

web_define_id!(GroupId);
web_define_id!(ProjectId);
