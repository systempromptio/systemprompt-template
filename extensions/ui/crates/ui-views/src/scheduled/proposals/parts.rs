//! The card's words by kind and its body: the fields (or, for a change,
//! each field as before and after), the instructions, the warnings, the
//! credentials still missing and the full input on demand.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::words::ProposalWords as W;
use super::{
    ProposalChange, ProposalField, ProposalKind, ProposalValue, ProposalWarning, RoutineProposal,
    RoutineProposalIntent,
};

pub(super) type Send<S> = fn(&mut S, RoutineProposalIntent);

pub(super) const fn kind_words(kind: ProposalKind) -> (W, W, W) {
    match kind {
        ProposalKind::Create => (W::CreateTitle, W::CreateNote, W::Schedule),
        ProposalKind::Update => (W::UpdateTitle, W::UpdateNote, W::Save),
        ProposalKind::Delete => (W::DeleteTitle, W::DeleteNote, W::Delete),
        ProposalKind::Run => (W::RunTitle, W::RunNote, W::RunNow),
        ProposalKind::Settings => (W::SettingsTitle, W::UpdateNote, W::Save),
    }
}

const fn field_word(field: ProposalField) -> W {
    match field {
        ProposalField::Routine => W::FieldRoutine,
        ProposalField::Schedule => W::FieldSchedule,
        ProposalField::Place => W::FieldPlace,
        ProposalField::Permissions => W::FieldPermissions,
        ProposalField::Folder => W::FieldFolder,
        ProposalField::Connectors => W::FieldConnectors,
        ProposalField::Notify => W::FieldNotify,
        ProposalField::Runs => W::FieldRuns,
        ProposalField::Check => W::FieldCheck,
        ProposalField::Retry => W::FieldRetry,
        ProposalField::Background => W::FieldBackground,
        ProposalField::Origin => W::FieldOrigin,
        ProposalField::Event => W::FieldEvent,
        ProposalField::Command => W::FieldCommand,
    }
}

const fn warning_word(warning: ProposalWarning) -> W {
    match warning {
        ProposalWarning::Bypass => W::WarnBypass,
        ProposalWarning::Command => W::WarnCommand,
        ProposalWarning::AsksEachRun => W::WarnAsks,
    }
}

fn value_words(value: &ProposalValue, l: Locale) -> String {
    match value {
        ProposalValue::Text(text) | ProposalValue::Withheld(text) => text.clone(),
        ProposalValue::Switch(true) => W::On.text(l).to_owned(),
        ProposalValue::Switch(false) => W::Off.text(l).to_owned(),
        ProposalValue::Unset => W::None.text(l).to_owned(),
        ProposalValue::Retry { attempts, minutes } => W::RetryValue.say(
            l,
            &[
                ("attempts", &attempts.to_string()),
                ("minutes", &minutes.to_string()),
            ],
        ),
    }
}

pub(super) fn change_words(change: &ProposalChange, l: Locale) -> String {
    let field = field_word(change.field).text(l);
    let after = value_words(&change.value, l);
    if matches!(change.value, ProposalValue::Withheld(_)) {
        return W::WithheldLine.say(l, &[("field", field), ("value", &after)]);
    }
    change.before.as_ref().map_or_else(
        || W::FieldLine.say(l, &[("field", field), ("value", &after)]),
        |before| {
            let was = value_words(before, l);
            W::ChangeLine.say(l, &[("field", field), ("before", &was), ("after", &after)])
        },
    )
}

fn fields(t: &Tokens, card: &RoutineProposal, size: SizeClass) -> El {
    let l = card.locale;
    let changing = card.changes.iter().any(|c| c.before.is_some());
    let title = if changing { W::Changes } else { W::Fields };
    col()
        .key("routine-proposal-diff")
        .role("list")
        .label(title.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .children(card.changes.iter().enumerate().map(|(i, change)| {
            let said = change_words(change, l);
            typography::body(t, size, said.clone())
                .key(format!("routine-proposal-field-{i}"))
                .role("listitem")
                .label(said)
                .wrap()
        }))
}

pub(super) fn ghost<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    busy: bool,
    (send, intent): (Send<S>, RoutineProposalIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .disabled(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
}

fn input<S: 'static>(t: &Tokens, card: &RoutineProposal, (size, send): (SizeClass, Send<S>)) -> El {
    let l = card.locale;
    let label = if card.input_open {
        W::HideInput
    } else {
        W::ShowInput
    };
    let toggle = ghost(
        t,
        ("routine-proposal-input-toggle", label.text(l)),
        false,
        (send, RoutineProposalIntent::ToggleInput(card.id.clone())),
    );
    let mut part = col()
        .key("routine-proposal-input")
        .w_full()
        .gap(t.layout.space.xxs)
        .child(toggle);
    if card.input_open {
        part = part.child(
            typography::mono(t, size, card.input.clone())
                .key("routine-proposal-input-body")
                .wrap(),
        );
    }
    part
}

pub(super) fn body<S: 'static>(
    t: &Tokens,
    card: &RoutineProposal,
    (size, send): (SizeClass, Send<S>),
) -> Vec<El> {
    let l = card.locale;
    let mut out = vec![fields(t, card, size)];
    if let (Some(text), false) = (
        &card.instructions,
        card.stage == super::ProposalStage::Editing,
    ) {
        let heading = if card.kind == ProposalKind::Update {
            W::NewInstructions
        } else {
            W::Instructions
        };
        out.push(
            typography::meta(t, size, heading.text(l)).key("routine-proposal-instructions-title"),
        );
        out.push(
            typography::body(t, size, text.clone())
                .key("routine-proposal-instructions")
                .wrap(),
        );
    }
    for (i, warning) in card.warnings.iter().enumerate() {
        out.push(
            InlineNotice::new(
                format!("routine-proposal-warning-{i}"),
                warning_word(*warning).text(l),
            )
            .size_class(size)
            .build(t),
        );
    }
    if !card.missing.is_empty() {
        let names = card.missing.join(", ");
        let open = RoutineProposalIntent::OpenCredentials(card.id.clone());
        out.push(
            InlineNotice::new(
                "routine-proposal-missing",
                W::Missing.say(l, &[("names", &names)]),
            )
            .size_class(size)
            .build(t),
        );
        out.push(ghost(
            t,
            ("routine-proposal-credentials", W::Credentials.text(l)),
            false,
            (send, open),
        ));
    }
    out.push(input(t, card, (size, send)));
    out
}
