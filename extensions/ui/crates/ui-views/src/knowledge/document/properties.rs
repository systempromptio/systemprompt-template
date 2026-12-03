//! The typed properties panel: each property's label and value when
//! reading, and its editor by type while editing.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::model::{KnowledgeProperty, PropertyChoice, PropertyField, property_pick};
use super::words::{DocumentWords as W, say};
use super::{
    KnowledgeDocumentHost, KnowledgeDocumentIntent, KnowledgeDocumentPage, KnowledgeDocumentParts,
};
use crate::governance::touch_height;
use crate::knowledge::modes::KnowledgeMode;
use crate::transcript::RowRef;

pub const KNOWLEDGE_PROPERTIES_KEY: &str = "knowledge-properties";

fn label_of(options: &[PropertyChoice], value: &str) -> String {
    options
        .iter()
        .find(|o| o.value == value)
        .map_or_else(|| value.to_owned(), |o| o.label.clone())
}

#[must_use]
pub(super) fn shown_value(p: &KnowledgeProperty, l: Locale) -> String {
    let unset = || W::NotSet.text(l).to_owned();
    match &p.field {
        PropertyField::Flag(on) => (if *on { W::Yes } else { W::No }).text(l).to_owned(),
        PropertyField::Words { value, .. } if value.is_empty() => unset(),
        PropertyField::Words { value, .. } => value.clone(),
        PropertyField::Choice { options, value } => value
            .as_deref()
            .map_or_else(unset, |v| label_of(options, v)),
        PropertyField::Tags { values, .. } if values.is_empty() => unset(),
        PropertyField::Tags { options, values } => values
            .iter()
            .map(|v| label_of(options, v))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

fn reading(
    t: &Tokens,
    p: &KnowledgeProperty,
    page: &KnowledgeDocumentPage,
    size: systemprompt_ui_components::size_class::SizeClass,
) -> El {
    let value = shown_value(p, page.locale);
    let line = say(
        W::Property,
        page.locale,
        &[("name", &p.label), ("value", &value)],
    );
    col()
        .key(format!("knowledge-prop-{}", p.name))
        .role("text")
        .label(line)
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, p.label.clone()))
        .child(typography::body(t, size, value).wrap())
}

fn choice<S: 'static>(
    t: &Tokens,
    p: &KnowledgeProperty,
    (options, value): (&[PropertyChoice], Option<&str>),
    (page, host): (&KnowledgeDocumentPage, KnowledgeDocumentHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let send = host.send;
    let labels: Vec<String> = options.iter().map(|o| o.label.clone()).collect();
    let values: Vec<String> = options.iter().map(|o| o.value.clone()).collect();
    let (name, picked) = (p.name.clone(), labels.clone());
    let opened = p.name.clone();
    let events = SelectEvents {
        open: Box::new(move |s: &mut S, open: bool| {
            let intent = if open {
                KnowledgeDocumentIntent::OpenChoice(RowRef(opened.clone()))
            } else {
                KnowledgeDocumentIntent::CloseChoice
            };
            send(s, intent);
        }),
        choose: Box::new(move |s: &mut S, label: &str| {
            if let Some(i) = picked.iter().position(|x| x == label) {
                send(
                    s,
                    KnowledgeDocumentIntent::Choose(property_pick(&name, &values[i])),
                );
            }
        }),
    };
    SelectProps::new(
        format!("knowledge-prop-{}", p.name),
        p.label.clone(),
        labels,
    )
    .current(value.map(|v| label_of(options, v)))
    .placeholder(W::NotSet.text(page.locale))
    .open(page.choosing.as_deref() == Some(p.name.as_str()))
    .view(t, layer, events)
}

// Why: tags, and a choice at Compact, as touch-sized chips; `make` is the
// intent a chip's pick sends.
fn chips<S: 'static>(
    t: &Tokens,
    p: &KnowledgeProperty,
    (options, values): (&[PropertyChoice], &[String]),
    size: systemprompt_ui_components::size_class::SizeClass,
    (send, make): (
        super::DocumentSend<S>,
        fn(RowRef) -> KnowledgeDocumentIntent,
    ),
) -> El {
    let mut chips = row().w_full().gap(t.layout.space.xs).flex_wrap();
    for o in options {
        let pick = property_pick(&p.name, &o.value);
        chips = chips.child(
            Chip::new(
                format!("knowledge-tag-{}-{}", p.name, o.value),
                o.label.clone(),
            )
            .selected(values.contains(&o.value))
            .size_class(size)
            .on_press(move |s: &mut S| send(s, make(pick.clone())))
            .build(t),
        );
    }
    col()
        .key(format!("knowledge-prop-{}", p.name))
        .role("group")
        .label(p.label.clone())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, p.label.clone()))
        .child(chips)
}

fn editing<S: 'static>(
    t: &Tokens,
    p: &KnowledgeProperty,
    (page, parts, host): (
        &KnowledgeDocumentPage,
        KnowledgeDocumentParts<'_>,
        KnowledgeDocumentHost<S>,
    ),
    layer: &mut Vec<El>,
) -> El {
    let send = host.send;
    let key = format!("knowledge-prop-{}", p.name);
    match &p.field {
        PropertyField::Flag(on) => {
            let name = RowRef(p.name.clone());
            SwitchProps::new(key, p.label.clone(), *on)
                .view(t, move |s: &mut S| {
                    send(s, KnowledgeDocumentIntent::ToggleFlag(name.clone()));
                })
                .min_h(touch_height(t, parts.size))
        },
        PropertyField::Words { .. } => {
            let blank = TextEdit::default();
            let edit = parts.fields.get(&p.name).unwrap_or(&blank);
            let (name, field) = (p.name.clone(), host.field);
            TextFieldProps::new(key, p.label.clone())
                .view(t, edit, move |s: &mut S| field(s, &name))
        },
        PropertyField::Choice { options, value } if parts.size.is_compact() => {
            let picked: Vec<String> = value.iter().cloned().collect();
            let make = KnowledgeDocumentIntent::Choose;
            chips(t, p, (options, &picked), parts.size, (send, make))
        },
        PropertyField::Choice { options, value } => {
            choice(t, p, (options, value.as_deref()), (page, host), layer)
        },
        PropertyField::Tags { options, values } => {
            let make = KnowledgeDocumentIntent::ToggleTag;
            chips(t, p, (options, values), parts.size, (send, make))
        },
    }
}

pub(super) fn panel<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    (parts, host): (KnowledgeDocumentParts<'_>, KnowledgeDocumentHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let (size, l) = (parts.size, page.locale);
    let mut out = col()
        .key(KNOWLEDGE_PROPERTIES_KEY)
        .role("group")
        .label(W::Properties.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .child(typography::section_title(t, size, W::Properties.text(l)));
    if page.properties.is_empty() {
        return out.child(
            EmptyState::new("knowledge-properties-empty", W::NoProperties.text(l)).build(t),
        );
    }
    let edit = page.modes.mode == KnowledgeMode::Edit;
    for p in &page.properties {
        out = out.child(if edit {
            editing(t, p, (page, parts, host), layer)
        } else {
            reading(t, p, page, size)
        });
    }
    out
}
