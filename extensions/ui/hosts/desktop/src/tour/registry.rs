//! Every state of the desktop tour. scripts/check-tour-ledger.sh reads the
//! `id` and `screen` fields of this file, so each stays a string literal.

use systemprompt_ui_tour::Script;
use systemprompt_ui_views::hello::{self, SIZE, State};

use super::{Scheme, Screen, TourState};

const HELLO: Script<State> = Script {
    seed: State::default,
    view: hello::view,
    regular: SIZE,
    steps: &[],
};

pub const STATES: &[TourState] = &[TourState {
    id: "hello",
    row: None,
    group: "hello",
    screen: "hello",
    title: "The hello view",
    subject: "greeting",
    purpose: "The greeting, labelled, centred on the page",
    schemes: &[Scheme::Light, Scheme::Dark],
    script: Screen::Hello(&HELLO),
}];
