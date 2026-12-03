//! Every project list intent on a key or in the command palette.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::ProjectOrderIntent;
use super::strings::ProjectWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for ProjectOrderIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn project_order_bindings(locale: Locale) -> Vec<Binding<ProjectOrderIntent>> {
    vec![
        chord(ProjectOrderIntent::Open, "Enter"),
        palette(ProjectOrderIntent::Open, W::CmdOpen.text(locale)),
        chord(ProjectOrderIntent::MoveEarlier, "Alt+Up"),
        palette(ProjectOrderIntent::MoveEarlier, W::CmdEarlier.text(locale)),
        chord(ProjectOrderIntent::MoveLater, "Alt+Down"),
        palette(ProjectOrderIntent::MoveLater, W::CmdLater.text(locale)),
        palette(ProjectOrderIntent::MoveFirst, W::CmdFirst.text(locale)),
        palette(ProjectOrderIntent::MoveLast, W::CmdLast.text(locale)),
        palette(ProjectOrderIntent::OpenOther, W::CmdOther.text(locale)),
        palette(ProjectOrderIntent::Retry, W::Retry.text(locale)),
        palette(ProjectOrderIntent::Add, W::Add.text(locale)),
        chord(ProjectOrderIntent::CancelDrag, "Escape"),
        palette(ProjectOrderIntent::CancelDrag, W::CmdCancel.text(locale)),
    ]
}
