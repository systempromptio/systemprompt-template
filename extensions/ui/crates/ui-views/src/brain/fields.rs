//! A kind's fields as typed inputs, shared by Add a fact and Edit fields.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::fact_row;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_components::typography;

use super::model::{FactFieldKind, FieldInput, FieldsForm};
use super::strings::MoreWords as M;
use super::{BrainIntent, Dispatch};
use crate::transcript::RowRef;

type Slot<S> = for<'a> fn(&'a mut S, usize) -> &'a mut TextEdit;

#[derive(Debug)]
pub(super) struct FieldHost<S> {
    pub prefix: &'static str,
    pub slot: Slot<S>,
    pub send: Dispatch<S>,
    pub flag: fn(RowRef) -> BrainIntent,
}

impl<S> Clone for FieldHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for FieldHost<S> {}

const fn hint(kind: Option<FactFieldKind>) -> Option<M> {
    match kind {
        Some(FactFieldKind::Date) => Some(M::HintDate),
        Some(FactFieldKind::Number) => Some(M::HintNumber),
        Some(FactFieldKind::Entity) => Some(M::HintEntity),
        Some(FactFieldKind::Choice) => Some(M::HintChoice),
        Some(FactFieldKind::Text | FactFieldKind::Bool) | None => None,
    }
}

fn label(field: &FieldInput, locale: Locale) -> String {
    if field.required {
        field.label.clone()
    } else {
        M::FieldOptional.say(locale, &[("label", &field.label)])
    }
}

fn one<S: 'static>(
    t: &Tokens,
    (index, field): (usize, &FieldInput),
    (size, locale): (SizeClass, Locale),
    host: FieldHost<S>,
) -> El {
    let key = format!("{}-field-{}", host.prefix, field.name);
    if field.fixed {
        let name = M::FixedField.say(locale, &[("label", &field.label)]);
        return fact_row(t, size, &key, (&name, &field.edit.text));
    }
    if field.kind == Some(FactFieldKind::Bool) {
        let (send, flag, now) = (host.send, host.flag, field.flag);
        let name = field.name.clone();
        let options = vec![
            M::Yes.text(locale).to_owned(),
            M::No.text(locale).to_owned(),
        ];
        let switch = SegmentedProps::new(key.clone(), label(field, locale), options)
            .selected(Some(usize::from(!now)))
            .view(t, move |state: &mut S, picked: usize| {
                if (picked == 0) != now {
                    send(state, flag(RowRef(name.clone())));
                }
            });
        return col()
            .key(format!("{key}-field"))
            .w_full()
            .gap(t.layout.space.xxs)
            .child(typography::body(t, size, label(field, locale)).key(format!("{key}-label")))
            .child(switch);
    }
    let slot = host.slot;
    let mut props = TextFieldProps::new(key, label(field, locale));
    if let Some(words) = hint(field.kind) {
        props = props.hint(words.text(locale));
    }
    props.view(t, &field.edit, move |state: &mut S| slot(state, index))
}

pub(super) fn inputs<S: 'static>(
    t: &Tokens,
    form: &FieldsForm,
    at: (SizeClass, Locale),
    host: FieldHost<S>,
) -> Vec<El> {
    form.fields
        .iter()
        .enumerate()
        .map(|field| one(t, field, at, host))
        .collect()
}
