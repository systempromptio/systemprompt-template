//! Every plans panel and plans dock intent in the command palette, in the
//! table shape the transcript's uses. A phase or decision intent takes the
//! focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::PlanWords as W;
use super::{PlanDockIntent, PlanModel, PlanTab, PlansPanelIntent};
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for PlansPanelIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl IntoMake<Self> for PlanDockIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn plans_panel_bindings_in(locale: Locale) -> Vec<Binding<PlansPanelIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(PlansPanelIntent::Open, say(W::CmdOpen)),
        palette(PlansPanelIntent::Back, say(W::CmdBack)),
        palette(PlansPanelIntent::Tab(PlanTab::Phases), say(W::CmdPhases)),
        palette(
            PlansPanelIntent::Tab(PlanTab::Decisions),
            say(W::CmdDecisions),
        ),
        palette(
            PlansPanelIntent::Tab(PlanTab::Activity),
            say(W::CmdActivity),
        ),
        palette(PlansPanelIntent::Activate, say(W::CmdActivate)),
        palette(PlansPanelIntent::Revise, say(W::CmdRevise)),
        palette(PlansPanelIntent::RunAll, say(W::CmdRunAll)),
        palette(PlansPanelIntent::RunNext, say(W::CmdRunNext)),
        palette(PlansPanelIntent::Pause, say(W::CmdPause)),
        palette(PlansPanelIntent::CancelPlan, say(W::CmdCancelPlan)),
        palette(PlansPanelIntent::RunStep, say(W::CmdRunStep)),
        palette(PlansPanelIntent::RetryStep, say(W::CmdRetryStep)),
        palette(PlansPanelIntent::ApproveStep, say(W::CmdApproveStep)),
        palette(PlansPanelIntent::MarkDone, say(W::CmdMarkDone)),
        palette(PlansPanelIntent::CancelStep, say(W::CmdCancelStep)),
        palette(PlansPanelIntent::Answer, say(W::CmdAnswer)),
        palette(PlansPanelIntent::Refresh, say(W::CmdRefresh)),
        palette(PlansPanelIntent::AskAccess, say(W::CmdAskAccess)),
        palette(PlansPanelIntent::Tab(PlanTab::Changes), say(W::CmdChanges)),
        palette(PlansPanelIntent::ReviseSend, say(W::CmdReviseSend)),
        palette(PlansPanelIntent::ReviseClose, say(W::CmdReviseClose)),
        palette(PlansPanelIntent::View, say(W::CmdView)),
        palette(PlansPanelIntent::CloseView, say(W::CmdCloseView)),
        palette(
            PlansPanelIntent::pick_model(PlanModel::Haiku),
            say(W::CmdPickHaiku),
        ),
        palette(
            PlansPanelIntent::pick_model(PlanModel::Sonnet),
            say(W::CmdPickSonnet),
        ),
        palette(
            PlansPanelIntent::pick_model(PlanModel::Opus),
            say(W::CmdPickOpus),
        ),
    ]
}

#[must_use]
pub fn plan_dock_bindings_in(locale: Locale) -> Vec<Binding<PlanDockIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(PlanDockIntent::Pick(0), say(W::CmdPickFirst)),
        palette(PlanDockIntent::Send, say(W::CmdSend)),
        palette(PlanDockIntent::Later, say(W::CmdLater)),
        palette(PlanDockIntent::Retry, say(W::CmdRetryAnswer)),
    ]
}
