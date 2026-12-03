//! The instances drawn into the window: the Instances page in the centre,
//! the pill for the title bar's instance zone, the lapse banner over the
//! work and the expiry dialog in the window's layer, and the page's keys.

use systemprompt_ui_views::accounts::{
    accounts_bindings, expiry_dialog, instance_pill, instances_page, lapse_banner,
};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{Chord, El, KeyEvent};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::Reach;

use super::super::LiveApp;
use super::model::{expiry_model, lapse_model, page_model, pill_model};
use super::{intent, is_open, row_id};

pub fn page(
    app: &LiveApp,
    t: &'static Tokens,
    (size, reduced_motion): (SizeClass, bool),
    layer: &mut Vec<El>,
) -> El {
    instances_page::<LiveApp>(
        t,
        &page_model(app),
        &app.instances.edits,
        (size, reduced_motion),
        layer,
    )
}

// Why: drawn once an instance is known; before that the gate is the window.
#[must_use]
pub fn pill(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> Option<El> {
    if app.accounts.accounts.is_empty() {
        return None;
    }
    Some(instance_pill(t, &pill_model(app), size, intent, layer))
}

#[must_use]
pub fn banner(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    lapse_model(app).map(|notice| lapse_banner(t, &notice, size, intent))
}

pub fn expiry_layer(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) {
    if app.gate.is_none() {
        expiry_dialog(t, expiry_model(app).as_ref(), (size, intent), layer);
    }
}

// Why: the page's keys act on the focused row, else the active one; while
// a name or an address is typed the field keeps its keys.
pub fn page_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    let desk = &app.instances;
    if !is_open(app) || desk.renaming.is_some() || desk.adding.is_some() {
        return false;
    }
    let focused = desk
        .focus
        .clone()
        .or_else(|| app.accounts.active.as_ref().map(row_id));
    let found = accounts_bindings(app.locale)
        .iter()
        .find_map(|binding| match binding.reach {
            Reach::Chord(spec) if Chord::parse(spec).is_ok_and(|c| c.matches(ev)) => {
                binding.intent(focused.clone())
            },
            Reach::Chord(_) | Reach::Palette(_) => None,
        });
    found.is_some_and(|found| {
        intent(app, found);
        true
    })
}
