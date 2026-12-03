//! The Sharing tab: the share panel's own view (who has access and at
//! what level, the public links, the invite field while the reader may
//! share) in a section card like the Details and History panes; every
//! press goes to the host as a share intent, none is handled here.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::section_card;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::words::WorkspaceWords as W;
use crate::drive::preview::muted;
use crate::drive::share::{ShareFields, ShareHost, SharePanel, share_panel};

// Why: the role menus and the transfer dialog mount in `layer`, the
// overlay the host places at its root.
pub fn drive_workspace_sharing<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, host): (SizeClass, ShareHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let rows = vec![share_panel(t, panel, fields, (size, host), layer)];
    section_card(
        t,
        "workspace-sharing",
        (Some(W::Sharing.text(panel.locale)), None),
        rows,
    )
}

pub(super) fn no_sharing(t: &Tokens, (size, locale): (SizeClass, Locale)) -> El {
    section_card(
        t,
        "workspace-sharing",
        (Some(W::Sharing.text(locale)), None),
        vec![muted(t, "no-sharing", W::NoSharing.text(locale), size)],
    )
}
