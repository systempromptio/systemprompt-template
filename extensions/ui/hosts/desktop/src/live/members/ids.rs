//! The typed ids of the business members' records, as their routes name
//! them: each a plain string on the wire, never mixed with another kind.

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
    /// A page the page editor can open: `content:<source>/<slug>` or `config:<file>`.
    PageRef,
    /// A page draft or proposal.
    PageDraftId,
    /// A published page revision.
    PageRevisionId,
    /// A site-relative path the SEO member tracks, such as `/guides/x`.
    SeoPath,
    /// An SEO issue row.
    SeoIssueId,
    /// A CRM contact.
    ContactId,
    /// A CRM company.
    CompanyId,
    /// A CRM deal.
    DealId,
    /// A CRM pipeline stage, by its slug.
    StageSlug,
    /// A CRM task.
    CrmTaskId,
    /// A CRM email draft.
    EmailDraftId,
    /// A CRM interaction.
    InteractionId,
    /// A Google Drive file linked by the crm-google member.
    DriveFileId,
}
