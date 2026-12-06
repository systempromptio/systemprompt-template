//! The text and motion groups of the appearance section: the interface
//! and code fonts, the font size, the conversation's text size and zoom, and
//! whether motion is reduced, each where the host offers it; a group with
//! nothing in it is left out.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::SettingsModel;
use super::appearance::{control, group};
use super::appearance_layout::{Segment, segmented};
use super::prefs::{CHAT_SIZES, FONT_STEPS, MotionPref, Pref, PrefsAccess, ZOOM_STEPS};
use super::strings::{LookWords, look};

const MOTION: [MotionPref; 3] = [MotionPref::System, MotionPref::On, MotionPref::Off];

pub(super) fn text<S: 'static>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> Option<El> {
    let p = &access.prefs;
    let l = model.1;
    let mut rows = Vec::new();
    if let Some(f) = &access.fonts {
        let ui = TextFieldProps::new("ui-font", LookWords::UiFont.text(l))
            .hint(LookWords::UiFontHint.text(l))
            .placeholder(LookWords::ThemeFont.text(l))
            .view(t, f.ui, f.ui_edit);
        let code = TextFieldProps::new("code-font", LookWords::CodeFont.text(l))
            .hint(LookWords::CodeFontHint.text(l))
            .placeholder(LookWords::ThemeFont.text(l))
            .view(t, f.code, f.code_edit);
        rows.push(control(t, "ui-font", ui, model, size));
        rows.push(control(t, "code-font", code, model, size));
    }
    if access.offers("font-size") {
        rows.push(segmented(
            t,
            model,
            access,
            size,
            Segment {
                key: "font-size",
                label: LookWords::FontSize.text(l),
                values: &FONT_STEPS[..],
                current: p.font_size,
                words: look::font_size,
                pref: Pref::FontSize,
            },
        ));
    }
    if access.offers("chat-size") {
        rows.push(segmented(
            t,
            model,
            access,
            size,
            Segment {
                key: "chat-size",
                label: LookWords::ChatSize.text(l),
                values: &CHAT_SIZES[..],
                current: p.chat_size,
                words: look::chat_size,
                pref: Pref::ChatSize,
            },
        ));
    }
    if access.offers("zoom") {
        rows.push(segmented(
            t,
            model,
            access,
            size,
            Segment {
                key: "zoom",
                label: LookWords::Zoom.text(l),
                values: &ZOOM_STEPS[..],
                current: p.zoom,
                words: look::zoom,
                pref: Pref::Zoom,
            },
        ));
    }
    (!rows.is_empty()).then(|| group(t, "text", LookWords::GroupText.text(l), size, rows))
}

pub(super) fn motion<S: 'static>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> Option<El> {
    if !access.offers("reduce-motion") {
        return None;
    }
    let reduce = segmented(
        t,
        model,
        access,
        size,
        Segment {
            key: "reduce-motion",
            label: LookWords::ReduceMotion.text(model.1),
            values: &MOTION[..],
            current: access.prefs.reduce_motion,
            words: look::motion,
            pref: Pref::ReduceMotion,
        },
    );
    Some(group(
        t,
        "motion",
        LookWords::GroupMotion.text(model.1),
        size,
        vec![reduce],
    ))
}
