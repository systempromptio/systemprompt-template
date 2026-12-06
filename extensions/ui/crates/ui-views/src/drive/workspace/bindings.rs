//! Every workspace intent on a key or in the command palette, in the table
//! shape the transcript's uses. An intent on one thread or heading takes
//! the focused row.

use systemprompt_ui_components::drawer_tabs::DrawerTab;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::WorkspaceWords as W;
use super::{DocModeIntent, WorkspaceIntent};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for WorkspaceIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl IntoMake<Self> for DocModeIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn doc_mode_bindings(locale: Locale) -> Vec<Binding<DocModeIntent>> {
    vec![
        chord(DocModeIntent::Edit, "Mod+Alt+E"),
        palette(DocModeIntent::Edit, W::CmdEdit.text(locale)),
        palette(DocModeIntent::Read, W::CmdRead.text(locale)),
    ]
}

#[must_use]
pub fn workspace_bindings(locale: Locale) -> Vec<Binding<WorkspaceIntent>> {
    let mut table = vec![
        palette(WorkspaceIntent::Back, W::CmdBack.text(locale)),
        chord(WorkspaceIntent::ToggleOutline, "Mod+Alt+I"),
        palette(WorkspaceIntent::ToggleOutline, W::CmdOutline.text(locale)),
        palette(WorkspaceIntent::OpenOutline, W::CmdOpenOutline.text(locale)),
        palette(
            WorkspaceIntent::CloseOutline,
            W::CmdCloseOutline.text(locale),
        ),
        chord(WorkspaceIntent::ToggleMarks, "Mod+Alt+M"),
        palette(WorkspaceIntent::ToggleMarks, W::CmdMarks.text(locale)),
        chord(WorkspaceIntent::ToggleDrawer, "Mod+Alt+D"),
        palette(WorkspaceIntent::ToggleDrawer, W::CmdDrawer.text(locale)),
        palette(WorkspaceIntent::GoToHeading, W::CmdHeading.text(locale)),
        chord(WorkspaceIntent::Present, "Mod+Alt+P"),
        palette(WorkspaceIntent::Present, W::CmdPresent.text(locale)),
        chord(WorkspaceIntent::ExitPresent, "Escape"),
        palette(WorkspaceIntent::ExitPresent, W::CmdExitPresent.text(locale)),
        palette(WorkspaceIntent::Share, W::CmdShare.text(locale)),
        palette(WorkspaceIntent::ToggleMore, W::CmdMore.text(locale)),
        palette(WorkspaceIntent::CloseMore, W::CmdCloseMore.text(locale)),
        palette(WorkspaceIntent::OpenInDrive, W::CmdOpenInDrive.text(locale)),
        palette(WorkspaceIntent::Download, W::CmdDownload.text(locale)),
        palette(WorkspaceIntent::ExportPdf, W::CmdExportPdf.text(locale)),
        palette(
            WorkspaceIntent::ExportMarkdown,
            W::CmdExportMarkdown.text(locale),
        ),
        palette(WorkspaceIntent::AskAgent, W::CmdAskAgent.text(locale)),
        palette(WorkspaceIntent::ToggleNameMenu, W::CmdNameMenu.text(locale)),
        palette(
            WorkspaceIntent::OpenTab(DrawerTab::Info),
            W::CmdOpenInfo.text(locale),
        ),
        palette(
            WorkspaceIntent::OpenTab(DrawerTab::Comments),
            W::CmdOpenComments.text(locale),
        ),
        palette(
            WorkspaceIntent::OpenTab(DrawerTab::Versions),
            W::CmdOpenVersions.text(locale),
        ),
        palette(
            WorkspaceIntent::OpenTab(DrawerTab::Proposals),
            W::CmdOpenProposals.text(locale),
        ),
        palette(
            WorkspaceIntent::OpenTab(DrawerTab::LinkedChats),
            W::CmdOpenChats.text(locale),
        ),
        palette(WorkspaceIntent::Rename, W::CmdRename.text(locale)),
        palette(WorkspaceIntent::Move, W::CmdMove.text(locale)),
        chord(WorkspaceIntent::PreviousPage, "PageUp"),
        palette(WorkspaceIntent::PreviousPage, W::CmdPrevious.text(locale)),
        chord(WorkspaceIntent::NextPage, "PageDown"),
        palette(WorkspaceIntent::NextPage, W::CmdNext.text(locale)),
        chord(WorkspaceIntent::CommentOn, "C"),
        palette(WorkspaceIntent::CommentOn, W::CmdNewComment.text(locale)),
    ];
    table.extend(thread_bindings(locale));
    table
}

fn thread_bindings(locale: Locale) -> Vec<Binding<WorkspaceIntent>> {
    vec![
        palette(WorkspaceIntent::SendComment, W::CmdSendComment.text(locale)),
        palette(WorkspaceIntent::OpenThread, W::CmdOpenThread.text(locale)),
        palette(
            WorkspaceIntent::SelectThread,
            W::CmdSelectThread.text(locale),
        ),
        palette(WorkspaceIntent::ClosePopup, W::CmdClosePopup.text(locale)),
        chord(WorkspaceIntent::ReplyTo, "Mod+Alt+R"),
        palette(WorkspaceIntent::ReplyTo, W::CmdReplyTo.text(locale)),
        chord(WorkspaceIntent::SendReply, "Mod+Enter"),
        palette(WorkspaceIntent::SendReply, W::CmdSendReply.text(locale)),
        palette(WorkspaceIntent::CancelReply, W::CmdCancelReply.text(locale)),
        palette(WorkspaceIntent::Resolve, W::CmdResolve.text(locale)),
        palette(WorkspaceIntent::Reopen, W::CmdReopen.text(locale)),
        palette(WorkspaceIntent::Restore, W::CmdRestore.text(locale)),
        palette(
            WorkspaceIntent::ShowOpenComments,
            W::CmdShowOpen.text(locale),
        ),
        palette(
            WorkspaceIntent::ShowResolvedComments,
            W::CmdShowResolved.text(locale),
        ),
        palette(WorkspaceIntent::OpenOutline, W::CmdOpenOutline.text(locale)),
        palette(
            WorkspaceIntent::CloseOutline,
            W::CmdCloseOutline.text(locale),
        ),
        palette(
            WorkspaceIntent::SelectThread,
            W::CmdSelectThread.text(locale),
        ),
        palette(WorkspaceIntent::ClosePopup, W::CmdClosePopup.text(locale)),
    ]
}
