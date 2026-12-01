//! The text and motion groups of the appearance section: the interface
//! and code fonts, the font size and zoom, and whether motion is reduced,
//! each where the host offers it; a group with nothing in it is left out.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::appearance::{control, group};
use super::appearance_layout::{Segment, segmented};
use super::prefs::{FONT_STEPS, MotionPref, Pref, PrefsAccess, ZOOM_STEPS};
use super::{SettingsModel, strings};

const MOTION: [MotionPref; 3] = [MotionPref::System, MotionPref::On, MotionPref::Off];

pub(super) fn text<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> Option<El> {
    let p = &access.prefs;
    let mut rows = Vec::new();
    if let Some(f) = &access.fonts {
        let ui = TextFieldProps::new("ui-font", strings::UI_FONT)
            .hint(strings::UI_FONT_HINT)
            .placeholder(strings::THEME_FONT)
            .view(t, f.ui, f.ui_edit);
        let code = TextFieldProps::new("code-font", strings::CODE_FONT)
            .hint(strings::CODE_FONT_HINT)
            .placeholder(strings::THEME_FONT)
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
                label: strings::FONT_SIZE,
                values: &FONT_STEPS[..],
                current: p.font_size,
                words: strings::font_size,
                pref: Pref::FontSize,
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
                label: strings::ZOOM,
                values: &ZOOM_STEPS[..],
                current: p.zoom,
                words: strings::zoom,
                pref: Pref::Zoom,
            },
        ));
    }
    (!rows.is_empty()).then(|| group(t, "text", strings::GROUP_TEXT, size, rows))
}

pub(super) fn motion<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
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
            label: strings::REDUCE_MOTION,
            values: &MOTION[..],
            current: access.prefs.reduce_motion,
            words: strings::motion,
            pref: Pref::ReduceMotion,
        },
    );
    Some(group(
        t,
        "motion",
        strings::GROUP_MOTION,
        size,
        vec![reduce],
    ))
}
