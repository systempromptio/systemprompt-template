//! The Brain on the grouped ground, drawn by the shared views from the
//! section's state: the facts and the proposals as the root page, one fact
//! pushed over the list, and what stands over either on a bottom sheet (the
//! filter, a reason, a new fact, the fields) or as a centred question (an
//! erasure).

use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::brain::{BrainIntent, BrainState, Over};
use systemprompt_ui_views::brain::compact::forms::{
    done, edit_form, enter_form, erase_ask, filter_all, over_title, reason_form, status_choices,
};
use systemprompt_ui_views::brain::compact::{Section, brain_cards, fact_cards};

use super::Ctx;
use super::overlay::{Confirm, Sheet};
use super::states::scroll_page;
use super::words::ShellWords as W;
use crate::route::Screen;
use crate::state::PhoneState;

const SHEET: &str = "brain-over";

fn section(s: &mut PhoneState) -> &mut BrainState {
    &mut s.brain
}

const HOST: Section<PhoneState> = Section {
    state: section,
    send: PhoneState::brain_intent,
};

fn dismiss(s: &mut PhoneState) {
    s.brain_intent(BrainIntent::Dismiss);
}

// Why: a status is a row with a switch, since several may be chosen; the
// sheet stays up until Done.
fn filter_sheet(c: &Ctx<'_>, s: &PhoneState, sheet: Sheet) -> Sheet {
    let locale = s.brain.locale;
    let sheet = sheet.action(c, format!("{SHEET}-all"), filter_all(locale), |s| {
        s.brain_intent(BrainIntent::ClearFilter);
    });
    let sheet = status_choices(&s.brain)
        .into_iter()
        .fold(sheet, |sheet, choice| {
            let status = choice.status;
            let row = GroupedRow::new(format!("{SHEET}-{}", choice.key), choice.words)
                .trailing(grouped::toggle(c.t, choice.chosen))
                .on_press(move |s: &mut PhoneState| {
                    s.brain_intent(BrainIntent::ToggleStatus(status));
                })
                .build(c.t);
            sheet.child(row)
        });
    sheet.action(c, format!("{SHEET}-done"), done(locale), dismiss)
}

fn over(c: &Ctx<'_>, s: &PhoneState) {
    let Some(over) = s.brain.over else {
        return;
    };
    let locale = s.brain.locale;
    if over == Over::Erase {
        let words = erase_ask(locale);
        let ask = Confirm {
            key: "brain-erase-ask",
            title: words.title.to_owned(),
            body: words.body.to_owned(),
            cancel: words.cancel.to_owned(),
            confirm: words.confirm.to_owned(),
            destructive: true,
        };
        c.overlay.confirm(c, ask, dismiss, |s| {
            s.brain_intent(BrainIntent::Erase);
        });
        return;
    }
    let sheet = Sheet::new(SHEET, over_title(over, locale), dismiss);
    let sheet = match over {
        Over::Filter => filter_sheet(c, s, sheet),
        Over::Reason(_) => sheet.child(reason_form(c.t, &s.brain, c.size, HOST)),
        Over::Enter => sheet.child(enter_form(c.t, &s.brain, c.size, HOST)),
        Over::Edit | Over::Erase => sheet.child(edit_form(c.t, &s.brain, c.size, HOST)),
    };
    c.overlay.sheet(c, s, sheet);
}

pub(super) fn brain(c: &Ctx<'_>, s: &PhoneState) -> El {
    // Why: at Compact the list stays drawn under a pushed fact, whose page
    // then opens what stands over it.
    if !(c.size.is_compact() && matches!(s.routes.top(), Screen::Fact(_))) {
        over(c, s);
    }
    let cards = brain_cards(c.t, &s.brain, c.now, c.size, HOST);
    scroll_page(c, s, "brain-list", W::Brain.text(c.locale), cards)
}

pub(super) fn fact(c: &Ctx<'_>, s: &PhoneState) -> El {
    // Why: at Regular the list is drawn beside the fact and has already
    // opened what stands over them.
    if c.size.is_compact() {
        over(c, s);
    }
    let cards = fact_cards(c.t, &s.brain, c.now, c.size, HOST);
    scroll_page(c, s, "fact-detail", W::Fact.text(c.locale), cards)
}
