//! Governance on the grouped ground, drawn by the shared views from the
//! section's state: the decisions as the root page, the filter chosen on a
//! bottom sheet, and one decision pushed over the list.

use systemprompt_ui_components::action_sheet::ActionRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::governance::GovernanceIntent;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::governance::cards::{
    decision_cards, decisions_cards, filter_choices, filter_title,
};

use super::Ctx;
use super::overlay::Sheet;
use super::states::scroll_page;
use super::words::ShellWords as W;
use crate::state::PhoneState;

const FILTER_SHEET: &str = "governance-filters";

fn filter_sheet(c: &Ctx<'_>, s: &PhoneState) {
    let locale = s.governance.locale;
    let sheet = Sheet::new(FILTER_SHEET, filter_title(locale), |s| {
        s.governance_intent(GovernanceIntent::CloseFilter);
    });
    let sheet = filter_choices(locale)
        .into_iter()
        .fold(sheet, |sheet, (filter, key, words)| {
            let row = ActionRow::new(format!("{FILTER_SHEET}-{key}"), words)
                .checked(s.governance.filter == filter)
                .on_press(move |s: &mut PhoneState| {
                    s.governance_intent(GovernanceIntent::Show(filter));
                });
            sheet.command(c, row)
        });
    c.overlay.sheet(c, s, sheet);
}

pub(super) fn decisions(c: &Ctx<'_>, s: &PhoneState) -> El {
    if s.governance.choosing_filter {
        filter_sheet(c, s);
    }
    let cards = decisions_cards(
        c.t,
        &s.governance,
        c.now,
        c.size,
        PhoneState::governance_intent,
    );
    scroll_page(c, s, "governance-list", W::Governance.text(c.locale), cards)
}

pub(super) fn decision(c: &Ctx<'_>, s: &PhoneState, id: &str) -> El {
    let cards = decision_cards(c.t, &s.governance, &RowRef(id.to_owned()), c.now, c.size);
    scroll_page(c, s, "decision-detail", W::Decision.text(c.locale), cards)
}
