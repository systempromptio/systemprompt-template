//! Component gallery. Shows the hello view until the components stage adds
//! stories. Takes Rune's headless flags like the desktop host.

use systemprompt_ui_views::components::theme::rune::{self, AppSpec};
use systemprompt_ui_views::hello::{self, SIZE, State};

fn main() {
    rune::run(AppSpec::<State>::new(
        "Enterprise Demo gallery",
        SIZE,
        State::default,
        hello::view,
    ));
}
