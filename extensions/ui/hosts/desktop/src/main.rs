//! Desktop host: one window showing the hello view.
//!
//! Headless rendering is the main development and test path. The command line
//! goes to Rune's own tooling parser (`rune::run`), so the flags are the ones
//! Rune supports at the pinned rev, among them:
//!   --snap <png>          render offscreen, no window, to a PNG
//!   --tree <json>         write the element tree as JSON
//!   --settle              settle layout callbacks before the capture
//!   --size <W>x<H>        viewport size in points
//!   --scale <f>           device pixels per point (default 2)
//!   --theme dark|light    system appearance
//!   --script <json>       replay a timestamped input script
//!   --scene <name>        start from a named state (scripts/ui/tour.sh)
//! There is no reduced-motion flag at this rev. With no flags it opens a
//! window.

use systemprompt_ui_views::components::theme::rune::{self, AppSpec};
use systemprompt_ui_views::hello::{self, SIZE, State, TITLE};

fn main() {
    rune::run(AppSpec::<State> {
        scenes: hello::SCENES,
        ..AppSpec::new(TITLE, SIZE, State::default, hello::view)
    });
}
