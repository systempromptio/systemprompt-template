//! What stands over a Brain page.
//!
//! Content a host presents its own way (a bottom sheet on a phone): the
//! statuses to filter by, the reason of a dispute or a retraction, the form of
//! a new fact, the open fact's fields, and the words of the question before an
//! erasure.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps, TextFieldProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::brain::{
    BrainIntent, BrainNotice, BrainState, DraftProblem, FactAct, FactStatus, Over, Write,
};

use super::look::{status_key, status_words};
use super::words::BrainCards as W;
use super::{Section, action};
use crate::compact::touch;

// Why: a reason and a fact's fields start at a few lines and grow to what a
// phone shows above its keyboard.
const AREA_ROWS: (usize, usize) = (3, 8);

/// One status of the filter: the key its choice carries, its words and
/// whether it is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusChoice {
    pub status: FactStatus,
    pub key: &'static str,
    pub words: &'static str,
    pub chosen: bool,
}

#[must_use]
pub fn status_choices(state: &BrainState) -> Vec<StatusChoice> {
    FactStatus::ALL
        .into_iter()
        .map(|status| StatusChoice {
            status,
            key: status_key(status),
            words: status_words(status).text(state.locale),
            chosen: state.filter.has(status),
        })
        .collect()
}

/// The words of the question before an erasure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EraseAsk {
    pub title: &'static str,
    pub body: &'static str,
    pub cancel: &'static str,
    pub confirm: &'static str,
}

#[must_use]
pub fn erase_ask(locale: Locale) -> EraseAsk {
    EraseAsk {
        title: W::EraseTitle.text(locale),
        body: W::EraseBody.text(locale),
        cancel: W::Cancel.text(locale),
        confirm: W::Erase.text(locale),
    }
}

// Why: the title of what stands over the page, for the host's sheet.
#[must_use]
pub fn over_title(over: Over, locale: Locale) -> &'static str {
    let key = match over {
        Over::Filter => W::FilterTitle,
        Over::Reason(FactAct::Retract) => W::RetractTitle,
        Over::Reason(_) => W::DisputeTitle,
        Over::Enter => W::AddFact,
        Over::Edit => W::EditFields,
        Over::Erase => W::EraseTitle,
    };
    key.text(locale)
}

#[must_use]
pub fn filter_all(locale: Locale) -> &'static str {
    W::FilterAll.text(locale)
}

#[must_use]
pub fn done(locale: Locale) -> &'static str {
    W::Done.text(locale)
}

fn problem_line(t: &Tokens, key: &str, words: String, size: SizeClass) -> El {
    typography::caption(t, size, words.clone())
        .key(key.to_owned())
        .role("alert")
        .label(words)
        .wrap()
        .live_region(LiveRegion::Polite)
}

// Why: a change the instance refused is said on the form it was sent from.
fn refusal(t: &Tokens, state: &BrainState, size: SizeClass) -> Option<El> {
    let Some(BrainNotice::Refused(problem)) = &state.notice else {
        return None;
    };
    Some(
        InlineNotice::new("brain-form-refused", problem.text(state.locale))
            .size_class(size)
            .build(t)
            .live_region(LiveRegion::Polite),
    )
}

fn area<S: 'static>(
    t: &Tokens,
    (key, label, hint): (&str, &str, &str),
    (text, invalid, size): (&TextEdit, bool, SizeClass),
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
) -> El {
    let field = TextAreaProps::new(key.to_owned(), label.to_owned())
        .placeholder(hint.to_owned())
        .grow(AREA_ROWS.0, AREA_ROWS.1)
        .invalid(invalid)
        .view_with::<S, _>(t, &t.kit, AreaDraft::new::<S>(text, lens), |area| area);
    col()
        .key(format!("{key}-field"))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, label.to_owned()).a11y_hidden())
        .child(field)
}

fn form(t: &Tokens, key: &str, children: Vec<El>) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .gap(t.layout.space.sm)
        .children(children)
}

/// The reason of a dispute or a retraction, and its Send.
pub fn reason_form<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    size: SizeClass,
    host: Section<S>,
) -> El {
    let l = state.locale;
    let problem = state.draft_problem.filter(|p| *p == DraftProblem::Reason);
    let mut out = vec![area(
        t,
        ("brain-reason", W::Reason.text(l), W::ReasonHint.text(l)),
        (&state.reason, problem.is_some(), size),
        move |s: &mut S| &mut (host.state)(s).reason,
    )];
    out.extend(problem.map(|p| problem_line(t, "brain-reason-problem", p.text(l), size)));
    out.push(action(
        t,
        ("brain-reason-send", W::Send.text(l), ButtonKind::Primary),
        (false, false, size),
        host,
        BrainIntent::SubmitReason,
    ));
    form(t, "brain-reason-form", out)
}

/// The form of a new fact: its kind, what it is about and its fields.
pub fn enter_form<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    size: SizeClass,
    host: Section<S>,
) -> El {
    let l = state.locale;
    let problem = state.draft_problem;
    let said = |wanted: DraftProblem| problem.filter(|p| *p == wanted).map(|p| p.text(l));
    let kind = TextFieldProps::new("brain-enter-kind", W::Kind.text(l))
        .placeholder(W::KindHint.text(l))
        .error(said(DraftProblem::Kind))
        .view(t, &state.kind, move |s: &mut S| &mut (host.state)(s).kind);
    let subject = TextFieldProps::new("brain-enter-subject", W::Subject.text(l))
        .placeholder(W::SubjectHint.text(l))
        .error(said(DraftProblem::Subject))
        .view(t, &state.subject, move |s: &mut S| {
            &mut (host.state)(s).subject
        });
    let fields_problem =
        problem.filter(|p| matches!(p, DraftProblem::NoFields | DraftProblem::Field { .. }));
    let mut out: Vec<El> = refusal(t, state, size).into_iter().collect();
    out.push(touch(t, size, kind).w_full());
    out.push(touch(t, size, subject).w_full());
    out.push(area(
        t,
        (
            "brain-enter-fields",
            W::Fields.text(l),
            W::FieldsHint.text(l),
        ),
        (&state.fields, fields_problem.is_some(), size),
        move |s: &mut S| &mut (host.state)(s).fields,
    ));
    out.extend(fields_problem.map(|p| problem_line(t, "brain-enter-problem", p.text(l), size)));
    out.push(action(
        t,
        ("brain-enter-send", W::AddFact.text(l), ButtonKind::Primary),
        (state.saving == Some(Write::Enter), false, size),
        host,
        BrainIntent::SubmitFact,
    ));
    form(t, "brain-enter-form", out)
}

/// The open fact's fields, one line each, and their Save.
pub fn edit_form<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    size: SizeClass,
    host: Section<S>,
) -> El {
    let l = state.locale;
    let problem = state.draft_problem;
    let mut out: Vec<El> = refusal(t, state, size).into_iter().collect();
    out.push(area(
        t,
        ("brain-edit", W::Fields.text(l), W::FieldsHint.text(l)),
        (&state.edit, problem.is_some(), size),
        move |s: &mut S| &mut (host.state)(s).edit,
    ));
    out.extend(problem.map(|p| problem_line(t, "brain-edit-problem", p.text(l), size)));
    out.push(action(
        t,
        ("brain-edit-save", W::Save.text(l), ButtonKind::Primary),
        (state.saving == Some(Write::Edit), false, size),
        host,
        BrainIntent::SaveFields,
    ));
    form(t, "brain-edit-form", out)
}
