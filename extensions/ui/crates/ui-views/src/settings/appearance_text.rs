//! The text and motion groups of the appearance section: the interface
//! and code fonts, the font size and zoom, and whether motion is reduced.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::appearance::{control, group};
use super::appearance_layout::segmented;
use super::prefs::{FONT_STEPS, MotionPref, Pref, PrefsAccess, ZOOM_STEPS};
use super::{SettingsModel, strings};

const MOTION: [MotionPref; 3] = [MotionPref::System, MotionPref::On, MotionPref::Off];

pub(super) fn text<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> El {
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
    rows.push(segmented(
        t,
        model,
        access,
        size,
        (
            "font-size",
            strings::FONT_SIZE,
            &FONT_STEPS[..],
            p.font_size,
        ),
        strings::font_size,
        Pref::FontSize,
    ));
    rows.push(segmented(
        t,
        model,
        access,
        size,
        ("zoom", strings::ZOOM, &ZOOM_STEPS[..], p.zoom),
        strings::zoom,
        Pref::Zoom,
    ));
    group(t, "text", strings::GROUP_TEXT, size, rows)
}

pub(super) fn motion<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> El {
    let reduce = segmented(
        t,
        model,
        access,
        size,
        (
            "reduce-motion",
            strings::REDUCE_MOTION,
            &MOTION[..],
            access.prefs.reduce_motion,
        ),
        strings::motion,
        Pref::ReduceMotion,
    );
    group(t, "motion", strings::GROUP_MOTION, size, vec![reduce])
}
