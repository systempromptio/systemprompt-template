//! What a phone's composer shows beside the draft: each attachment with
//! where its upload stands (opening, sent of total, ready, refused with the
//! limit, failed with the cause), each removable before it is sent; the
//! dictation in progress with what was heard so far, or why it stopped; the
//! mic that starts and stops it; and a stop or retry that did nothing, with
//! why. The model chip can be left out (a conversation whose agent is set).
//! The default draws none of these and keeps the model chip, so a host that
//! passes it draws the composer it always did.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::strings::{self, ComposerWords as W};
use super::{ComposerIntent, Dispatch};
use crate::look;
use crate::transcript::RowRef;
use systemprompt_ui_components::locale::{Catalogue, Locale};

/// Where one attachment's upload stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadPhase {
    Opening,
    Uploading { sent: u64, total: u64 },
    Uploaded,
    Refused { cause: String },
    Failed { cause: String },
}

/// One attachment of the draft, named as the person picked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upload {
    pub name: String,
    pub phase: UploadPhase,
}

/// Dictation in progress with what was heard so far, or why it stopped
/// without words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dictating {
    Listening { heard: String },
    Stopped { cause: String },
}

/// What the composer shows beside the draft; see the module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposerExtras {
    pub uploads: Vec<Upload>,
    pub dictation: Option<Dictating>,
    pub mic: bool,
    pub model_chip: bool,
    pub control_fault: Option<String>,
    // Why: files are dragged over the window, so the composer shows it
    // takes them (the drop target, native bar 4.2).
    pub dropping: bool,
    // Why: pass `Cx::is_reduced_motion`: the listening mark is then still.
    pub reduced_motion: bool,
}

impl Default for ComposerExtras {
    fn default() -> Self {
        Self {
            uploads: Vec::new(),
            dictation: None,
            mic: false,
            model_chip: true,
            control_fault: None,
            dropping: false,
            reduced_motion: false,
        }
    }
}

impl ComposerExtras {
    // Why: dictation is listening while the mic is pressed for a stop.
    #[must_use]
    pub const fn listening(&self) -> bool {
        matches!(self.dictation, Some(Dictating::Listening { .. }))
    }
}

fn status(lang: Locale, phase: &UploadPhase) -> String {
    match phase {
        UploadPhase::Opening => W::UploadOpening.text(lang).to_owned(),
        UploadPhase::Uploading { sent, total } => strings::uploading(lang, *sent, *total),
        UploadPhase::Uploaded => W::Uploaded.text(lang).to_owned(),
        UploadPhase::Refused { cause } | UploadPhase::Failed { cause } => cause.clone(),
    }
}

fn upload<S: 'static>(
    t: &Tokens,
    (lang, i): (Locale, usize),
    item: &Upload,
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let target = RowRef(i.to_string());
    let words = status(lang, &item.phase);
    let failed = matches!(
        item.phase,
        UploadPhase::Refused { .. } | UploadPhase::Failed { .. }
    );
    let ink = if failed {
        Tone::Danger.colors(t).fg
    } else {
        k.c.text_muted
    };
    let remove = IconButtonProps::new(
        "remove",
        k.glyph.close,
        W::Remove.say(lang, &[("name", &item.name)]),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, move |state: &mut S| {
        send(state, ComposerIntent::RemoveAttachment(target.clone()));
    })
    .min_w(look::hit(t, size))
    .min_h(look::hit(t, size));
    row()
        .key(format!("upload-{i}"))
        .role("group")
        .label(format!("{}, {words}", item.name))
        .busy(matches!(
            item.phase,
            UploadPhase::Opening | UploadPhase::Uploading { .. }
        ))
        .w_full()
        .gap(s.xs)
        .pl(s.sm)
        .center_y()
        .radius(k.radius.sm)
        .fill(k.c.layer_02)
        .child(
            icon(&glyphs::FILE, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(item.name.clone())
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_base)
                .truncate()
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
        .child(row().grow(1.0))
        .child(
            text(words)
                .key("upload-status")
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(ink)
                .truncate()
                .shrink()
                .a11y_hidden(),
        )
        .child(remove)
}

pub(super) fn uploads<S: 'static>(
    t: &Tokens,
    lang: Locale,
    items: &[Upload],
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    row()
        .key("composer-uploads")
        .role("list")
        .label(W::Attachments.text(lang))
        .w_full()
        .gap(t.layout.space.xxs)
        .flex_wrap()
        .children(
            items
                .iter()
                .enumerate()
                .map(|(i, item)| upload(t, (lang, i), item, (size, send))),
        )
}

pub(super) fn dictation(t: &Tokens, lang: Locale, state: &Dictating, size: SizeClass) -> El {
    let (key, words) = match state {
        Dictating::Listening { heard } if heard.trim().is_empty() => {
            ("dictation-listening", W::Listening.text(lang).to_owned())
        },
        Dictating::Listening { heard } => ("dictation-listening", strings::heard(lang, heard)),
        Dictating::Stopped { cause } => ("dictation-stopped", cause.clone()),
    };
    let listening = matches!(state, Dictating::Listening { .. });
    text(words.clone())
        .key(key)
        .role("status")
        .label(words)
        .busy(listening)
        .live_region(LiveRegion::Polite)
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_muted)
        .wrap()
        .w_full()
}

pub(super) fn mic<S: 'static>(
    t: &Tokens,
    lang: Locale,
    listening: bool,
    (height, send): (f32, Dispatch<S>),
) -> El {
    let label = if listening {
        W::StopDictation.text(lang)
    } else {
        W::Dictate.text(lang)
    };
    let kind = if listening {
        IconButtonKind::Primary
    } else {
        IconButtonKind::Ghost
    };
    IconButtonProps::new("dictate", &glyphs::MIC, label)
        .kind(kind)
        .view(t, move |state: &mut S| send(state, ComposerIntent::Dictate))
        .w(height)
        .h(height)
        .help(label)
}
