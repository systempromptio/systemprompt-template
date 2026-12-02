//! The add form: the kind of secret with what it is for, the name it is
//! used by, and the secret itself in a masked field that never echoes it.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::radio::{RadioGroupProps, RadioOption};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::draw::{button, kind_word};
use super::intent::{CredentialsHost, CredentialsIntent as I, credentials_dispatch as dispatch};
use super::model::{CredentialKind, CredentialsPane};
use super::rules::{CredentialField, CredentialProblem};
use super::words::{CredentialsWords as W, one};

const fn hint(kind: CredentialKind) -> W {
    match kind {
        CredentialKind::GitToken => W::TypeGitHint,
        CredentialKind::McpToken => W::TypeMcpHint,
        CredentialKind::McpUrl => W::TypeUrlHint,
        CredentialKind::Generic => W::TypeGenericHint,
    }
}

// Why: a problem in the person's language.
fn problem_text(l: Locale, problem: &CredentialProblem) -> String {
    let word = match problem {
        CredentialProblem::ExistsOther { name, kind } => {
            return W::ExistsOther.say(l, &[("name", name), ("type", kind_word(l, *kind))]);
        },
        CredentialProblem::NameEmpty => W::NameEmpty,
        CredentialProblem::NameLong => W::NameLong,
        CredentialProblem::NameStart => W::NameStart,
        CredentialProblem::NameChars => W::NameChars,
        CredentialProblem::ValueEmpty => W::ValueEmpty,
        CredentialProblem::ValueLong => W::ValueLong,
        CredentialProblem::ValueSpaces => W::ValueSpaces,
        CredentialProblem::ValueUrl => W::ValueUrl,
        CredentialProblem::ValueShort => W::ValueShort,
    };
    word.text(l).to_owned()
}

fn error(pane: &CredentialsPane, field: CredentialField) -> Option<String> {
    pane.problems()
        .into_iter()
        .find(|(f, _)| *f == field)
        .map(|(_, p)| problem_text(pane.locale, &p))
}

fn kinds<S: CredentialsHost>(t: &Tokens, pane: &CredentialsPane, size: SizeClass) -> El {
    let l = pane.locale;
    if size.is_compact() {
        return col()
            .key("credential-kind")
            .w_full()
            .gap(t.layout.space.xs)
            .child(
                row()
                    .key("credential-kind-chips")
                    .role("radiogroup")
                    .label(W::Kind.text(l))
                    .w_full()
                    .gap(t.layout.space.xs)
                    .flex_wrap()
                    .children(CredentialKind::ALL.iter().enumerate().map(|(i, kind)| {
                        let kind = *kind;
                        Chip::new(format!("credential-kind-{i}"), kind_word(l, kind))
                            .size(ChipSize::Md)
                            .size_class(size)
                            .selected(pane.kind == kind)
                            .on_press(move |s: &mut S| dispatch(s, I::PickKind(kind)))
                            .build(t)
                    })),
            )
            .child(
                typography::caption(t, size, hint(pane.kind).text(l)).key("credential-kind-hint"),
            );
    }
    let options = CredentialKind::ALL
        .iter()
        .map(|k| RadioOption::new(kind_word(l, *k)).description(hint(*k).text(l)))
        .collect();
    let at = CredentialKind::ALL.iter().position(|k| *k == pane.kind);
    RadioGroupProps::new("credential-kind", W::Kind.text(l), options)
        .selected(at)
        .disabled(pane.saving)
        .view(t, |s: &mut S, i: usize| {
            if let Some(kind) = CredentialKind::ALL.get(i) {
                dispatch(s, I::PickKind(*kind));
            }
        })
}

fn actions<S: CredentialsHost>(t: &Tokens, pane: &CredentialsPane, size: SizeClass) -> El {
    let l = pane.locale;
    let label = if pane.saving { W::Saving } else { W::Save };
    row()
        .key("credential-form-actions")
        .w_full()
        .gap(t.layout.space.sm)
        .justify_end()
        .child(button(
            t,
            (
                "credential-close".to_owned(),
                W::Close.text(l),
                ButtonKind::Ghost,
            ),
            (pane.saving, false, size),
            |s: &mut S| dispatch(s, I::CloseAdd),
        ))
        .child(button(
            t,
            (
                "credential-save".to_owned(),
                label.text(l),
                ButtonKind::Primary,
            ),
            (false, pane.saving, size),
            |s: &mut S| dispatch(s, I::Save),
        ))
}

pub(super) fn add_form<S: CredentialsHost>(
    t: &Tokens,
    pane: &CredentialsPane,
    size: SizeClass,
) -> El {
    let l = pane.locale;
    let name = TextFieldProps::new("credential-name", W::Label.text(l))
        .hint(W::LabelHint.text(l))
        .error(error(pane, CredentialField::Name))
        .disabled(pane.saving)
        .view(t, &pane.label, |s: &mut S| &mut s.credentials_pane().label);
    let secret = TextFieldProps::new("credential-secret", W::Secret.text(l))
        .hint(W::SecretHint.text(l))
        .error(error(pane, CredentialField::Value))
        .disabled(pane.saving)
        .view_with(
            t,
            &pane.secret,
            |s: &mut S| &mut s.credentials_pane().secret,
            systemprompt_ui_components::theme::rune_kit::TextInput::secure,
        );
    let mut form = col()
        .key("credential-form")
        .role("form")
        .label(W::Add.text(l))
        .busy(pane.saving)
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::item_title(t, size, W::Add.text(l))
                .key("credential-form-title")
                .role("heading")
                .label(W::Add.text(l))
                .level(2),
        )
        .child(kinds::<S>(t, pane, size))
        .child(name)
        .child(secret);
    if let Some(cause) = &pane.fault {
        let words = one(W::Fault, l, ("cause", cause));
        form = form.child(
            typography::caption(t, size, words.clone())
                .key("credential-fault")
                .role("alert")
                .label(words)
                .live_region(LiveRegion::Polite),
        );
    }
    form.child(actions::<S>(t, pane, size))
}
