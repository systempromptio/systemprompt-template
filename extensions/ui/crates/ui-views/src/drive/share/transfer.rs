//! The ownership transfer's confirmation in the kit's sheet dialog: who
//! will own the document, that the person keeps edit access, and Cancel
//! and Transfer, which the host carries out as the person.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::sheet_dialog::{Outcome, SheetAction, SheetDialog};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::model::SharePanel;
use super::strings::ShareWords as W;
use super::{ShareDispatch, ShareIntent};

pub fn transfer_dialog<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    (size, send): (SizeClass, ShareDispatch<S>),
    layer: &mut Vec<El>,
) {
    let Some(transfer) = &panel.transfer else {
        return;
    };
    let l = panel.locale;
    let person = transfer.name.as_str();
    SheetDialog::new(
        "share-transfer",
        W::TransferTitle.say(l, &[("name", panel.name.as_str())]),
    )
    .description(W::TransferText.say(l, &[("person", person)]))
    .locale(l)
    .size_class(size)
    .open(true)
    .on_leave(move |s: &mut S, outcome: Outcome| {
        if outcome != Outcome::Confirm {
            send(s, ShareIntent::CancelTransfer);
        }
    })
    .action(SheetAction::new(
        "share-transfer-cancel",
        W::Cancel.text(l),
        move |s: &mut S| send(s, ShareIntent::CancelTransfer),
    ))
    .action(
        SheetAction::new(
            "share-transfer-confirm",
            W::TransferConfirm.say(l, &[("person", person)]),
            move |s: &mut S| send(s, ShareIntent::ConfirmTransfer),
        )
        .kind(ButtonKind::Danger)
        .busy(panel.busy)
        .disabled(panel.busy),
    )
    .build(t, layer);
}
