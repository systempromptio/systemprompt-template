//! What stands over the knowledge base: a new page's title and an edit on
//! a bottom sheet, the bin as a centred question. The list opens the new
//! page's sheet and the reader the other two, so one page draws each.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps, TextFieldProps};
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_sections::knowledge::{KnowledgeIntent, KnowledgeOver, Writing};

use super::super::Ctx;
use super::super::overlay::{Confirm, Sheet};
use super::words::PhoneKnowledgeWords as W;
use super::{button, send, word};
use crate::state::PhoneState;

const SHEET: &str = "kb-over";
const BODY_ROWS: (usize, usize) = (6, 12);

fn title_field(c: &Ctx<'_>, s: &PhoneState) -> El {
    let missing = s
        .knowledge
        .needs_title
        .then(|| word(s, W::NeedTitle).to_owned());
    TextFieldProps::new("kb-title", word(s, W::PageTitle))
        .error(missing)
        .view(c.t, &s.knowledge.title, |s: &mut PhoneState| {
            &mut s.knowledge.title
        })
}

fn form(c: &Ctx<'_>, children: Vec<El>) -> El {
    col()
        .key("kb-form")
        .w_full()
        .gap(c.t.layout.space.sm)
        .children(children)
}

fn new_page(c: &Ctx<'_>, s: &PhoneState) -> El {
    let busy = s.knowledge.writing == Some(Writing::Create);
    let look = ("kb-create", word(s, W::Create), ButtonKind::Primary);
    form(
        c,
        vec![
            title_field(c, s),
            button(c, look, busy, KnowledgeIntent::SubmitNew),
        ],
    )
}

fn edit(c: &Ctx<'_>, s: &PhoneState) -> El {
    let busy = s.knowledge.writing == Some(Writing::Save);
    let body = TextAreaProps::new("kb-body-edit", word(s, W::Body))
        .grow(BODY_ROWS.0, BODY_ROWS.1)
        .view_with::<PhoneState, _>(
            c.t,
            &c.t.kit,
            AreaDraft::new::<PhoneState>(&s.knowledge.body, |s: &mut PhoneState| {
                &mut s.knowledge.body
            }),
            |area| area,
        );
    let look = ("kb-save", word(s, W::Save), ButtonKind::Primary);
    form(
        c,
        vec![
            title_field(c, s),
            body,
            button(c, look, busy, KnowledgeIntent::SavePage),
        ],
    )
}

// Why: `reading` is whether the page drawing is the reader; each thing over
// the knowledge base belongs to one of the two pages.
pub(super) fn over(c: &Ctx<'_>, s: &PhoneState, reading: bool) {
    let Some(over) = s.knowledge.over else {
        return;
    };
    if reading != (over != KnowledgeOver::New) {
        return;
    }
    let dismiss = send(KnowledgeIntent::Dismiss);
    match over {
        KnowledgeOver::Bin => {
            let ask = Confirm {
                key: "kb-bin-ask",
                title: word(s, W::BinAsk).to_owned(),
                body: word(s, W::BinBody).to_owned(),
                cancel: word(s, W::Cancel).to_owned(),
                confirm: word(s, W::Bin).to_owned(),
                destructive: true,
            };
            c.overlay
                .confirm(c, ask, dismiss, send(KnowledgeIntent::Bin));
        },
        KnowledgeOver::New => {
            let sheet = Sheet::new(SHEET, word(s, W::NewPage), dismiss).child(new_page(c, s));
            c.overlay.sheet(c, s, sheet);
        },
        KnowledgeOver::Edit => {
            let sheet = Sheet::new(SHEET, word(s, W::EditPage), dismiss).child(edit(c, s));
            c.overlay.sheet(c, s, sheet);
        },
    }
}
