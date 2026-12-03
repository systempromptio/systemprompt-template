//! Every access intent on a key or in the command palette. An intent on a
//! row takes the focused grant.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::AccessWords as W;
use super::{GrantSubjectKind, KnowledgeAccessIntent};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for KnowledgeAccessIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn knowledge_access_bindings(locale: Locale) -> Vec<Binding<KnowledgeAccessIntent>> {
    let l = locale;
    vec![
        palette(KnowledgeAccessIntent::Retry, W::CmdRetry.text(l)),
        chord(KnowledgeAccessIntent::OpenLevels, "Enter"),
        palette(KnowledgeAccessIntent::OpenLevels, W::CmdLevels.text(l)),
        palette(KnowledgeAccessIntent::set_level, W::CmdSetLevel.text(l)),
        chord(KnowledgeAccessIntent::Revoke, "Delete"),
        palette(KnowledgeAccessIntent::Revoke, W::CmdRevoke.text(l)),
        palette(KnowledgeAccessIntent::OpenKinds, W::CmdKinds.text(l)),
        palette(
            KnowledgeAccessIntent::ChooseKind(GrantSubjectKind::User),
            W::AddPerson.text(l),
        ),
        palette(
            KnowledgeAccessIntent::ChooseKind(GrantSubjectKind::Role),
            W::AddRole.text(l),
        ),
        palette(
            KnowledgeAccessIntent::ChooseKind(GrantSubjectKind::Group),
            W::AddGroup.text(l),
        ),
        chord(KnowledgeAccessIntent::Add, "Mod+Enter"),
        palette(KnowledgeAccessIntent::Add, W::CmdAdd.text(l)),
        palette(KnowledgeAccessIntent::InheritOn, W::CmdInheritOn.text(l)),
        palette(
            KnowledgeAccessIntent::AskInheritOff,
            W::CmdInheritOff.text(l),
        ),
        palette(
            KnowledgeAccessIntent::InheritOffCopy,
            W::InheritCopy.text(l),
        ),
        palette(
            KnowledgeAccessIntent::InheritOffEmpty,
            W::InheritEmpty.text(l),
        ),
        palette(
            KnowledgeAccessIntent::CancelInheritOff,
            W::CmdCancelInherit.text(l),
        ),
        palette(KnowledgeAccessIntent::Explain, W::CmdExplain.text(l)),
        palette(
            KnowledgeAccessIntent::CloseExplain,
            W::CmdCloseExplain.text(l),
        ),
        palette(KnowledgeAccessIntent::DismissFailure, W::CmdDismiss.text(l)),
    ]
}
