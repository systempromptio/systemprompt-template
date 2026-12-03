//! The public entry a host mounts: the Rune app spec over [`PhoneState`],
//! with the poll that moves the client's snapshots into the state and the
//! back key that pops the route stack.
//!
//! A host builds the state for its viewport (`PhoneState::new` with a live
//! [`crate::Client`], or `PhoneState::offline`) and hands it to Rune with
//! this spec, for example `LayerHost::from_core_animation_layer(layer,
//! &spec(), state, viewport, scale, dark, waker)` on iOS. A resize needs no
//! call: the root view's layout reports the size (`PhoneState::set_viewport`).

use systemprompt_ui_components::theme::rune::{AppSpec, Key, KeyEvent, Tx, Waker};
use systemprompt_ui_components::theme::{Embedded, UiTheme, current, install};

use crate::state::PhoneState;
use crate::view;

pub const TITLE: &str = "systemprompt";
// Why: A phone's viewport in points, for the placeholder state and pictures.
pub const SIZE: (f32, f32) = (390.0, 844.0);

fn setup(state: &mut PhoneState, waker: Waker) {
    state.attach_waker(waker);
}

fn poll(state: &mut PhoneState, _seconds: f64, tx: &mut Tx) -> bool {
    state.poll(tx)
}

// Why: rune hands the system back gesture and the back key to the app as
// Escape (its Android platform does); the drawer's own modal takes it first.
fn on_key(state: &mut PhoneState, key: &KeyEvent, _tx: &mut Tx) -> bool {
    state.remote_key(key) || (key.key == Key::Escape && state.back())
}

// Why: installs the build's brand (`Embedded::BUILD`, the desktop's default
// too) once, before the first frame, unless a host installed one already;
// the person's colour theme lies over it, and the view picks the scheme
// from their choice or the system's on every frame (`view::view`).
pub fn install_theme() -> &'static UiTheme {
    install(UiTheme::embedded(Embedded::BUILD));
    current()
}

#[must_use]
pub fn spec() -> AppSpec<PhoneState> {
    let theme = install_theme();
    AppSpec::<PhoneState> {
        fonts: theme.fonts(),
        families: theme.families(),
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new(TITLE, SIZE, PhoneState::placeholder, view::view)
    }
}
