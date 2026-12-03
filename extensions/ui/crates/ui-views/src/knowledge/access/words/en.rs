//! The access panel's words in English.

use super::AccessWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Title => "Access",
        W::LedeDocument => {
            "The Brain decides who can open and change this document. You: {{role}}."
        },
        W::LedeSpace => "The Brain decides who can open and change this space. You: {{role}}.",
        W::Mirror => {
            "Read-only for everyone here, because the document is mirrored from Git. Write access is managed in the repository."
        },
        W::LevelNone => "No access",
        W::LevelRead => "Can read",
        W::LevelWrite => "Can edit",
        W::LevelManage => "Can manage",
        W::Inherited => "Inherited",
        W::Explicit => "Explicit",
        W::FromSpace => "From {{space}}",
        W::FromDoc => "Set on this document",
        W::FromThisSpace => "Set on this space",
        W::KindUser => "Person",
        W::KindRole => "Role",
        W::KindGroup => "Group",
        W::LevelOf => "Access for {{group}}",
        W::Revoke => "Remove access",
        W::Explain => "Why?",
        W::ExplainOf => "Why {{name}} has this access",
        W::AddPerson => "Share with a person",
        W::AddRole => "Share with a role",
        W::AddGroup => "Share with a group",
        W::AddKind => "Who to share with: {{kind}}",
        W::AddField => "Name who gets access",
        W::Add => "Share",
        W::Pending => "Saving",
        W::Failed => "The change was not saved: {{cause}}",
        W::Dismiss => "Dismiss",
        W::Empty => "No one has access here yet beyond the owner and administrators.",
        W::Grants => "Who has access",
        W::Loading => "Loading who has access",
        W::Offline => "Offline: this is who had access when it last loaded",
        W::RefusedTitle => "You cannot see who has access",
        W::RefusedCause => "Only people who can manage this document see its access list.",
        W::RefusedNext => "Ask someone who manages it.",
        W::FailedTitle => "Access did not load",
        W::FailedNext => "Try again in a moment.",
        W::Retry => "Try again",
        W::ReadOnly => {
            "You can see who has access. Only people who can manage this document change it."
        },
        W::Inherit => "Inherit access from {{from}}",
        W::InheritHint => "Who has access to {{from}} has it here too.",
        W::InheritOffTitle => "Stop inheriting access?",
        W::InheritOffText => {
            "{{name}} stops taking access from {{from}}. Copy what it inherits to keep the same people, or start with only its own grants."
        },
        W::InheritCopy => "Copy inherited access",
        W::InheritEmpty => "Start empty",
        W::Cancel => "Cancel",
        W::ExplainNone => "{{name}} has no access here.",
        W::ExplainLevel => "{{name}}: {{level}}",
        W::ExplainStep => "{{via}}: {{level}}",
        W::ViaOwn => "Granted on this document",
        W::ViaInherited => "Inherited from {{from}}",
        W::ViaRole => "Through the role {{name}}",
        W::ViaGroup => "Through the group {{name}}",
        W::ViaOwner => "Owns the space",
        W::ViaAdmin => "Is an administrator",
        W::ViaCut => "No access set on {{from}} stops what is inherited",
        W::Close => "Close",
        W::CmdRetry => "Load access again",
        W::CmdLevels => "Change access of the focused entry",
        W::CmdSetLevel => "Set the focused entry to read",
        W::CmdRevoke => "Remove access of the focused entry",
        W::CmdKinds => "Choose who to share with",
        W::CmdAdd => "Share with who is named",
        W::CmdInheritOn => "Inherit access again",
        W::CmdInheritOff => "Stop inheriting access",
        W::CmdCancelInherit => "Keep inheriting access",
        W::CmdExplain => "Explain the focused person’s access",
        W::CmdCloseExplain => "Close the access explanation",
        W::CmdDismiss => "Dismiss the failed change",
    }
}
