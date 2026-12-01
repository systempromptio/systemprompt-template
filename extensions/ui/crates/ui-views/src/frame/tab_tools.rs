//! The trailing tools of a desktop window's caption row with tabs (the
//! top strip and the caption over side tabs): the project switcher, the
//! command palette and the details toggle, the same controls the compact
//! title bar carries, each drawn only where the host offers it.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::titlebar_controls::{details, palette, project_button};
use super::{Dispatch, SizeClass, TitleBarStatus};

// Why: the bar's `TitleBarStatus` is what `FrameOffers` is read from, so a
// tool drawn here is exactly one whose chord and palette entry reach the
// host.
pub(super) fn tab_tools<S: 'static>(
    t: &Tokens,
    status: &TitleBarStatus<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let mut tools = Vec::with_capacity(3);
    if let Some(open) = status.switcher {
        tools.push(project_button(t, open, size, send));
    }
    if let Some(open) = status.palette {
        tools.push(palette(t, open, size, send));
    }
    if let Some(open) = status.inspector {
        tools.push(details(t, open, size, send));
    }
    tools
}
