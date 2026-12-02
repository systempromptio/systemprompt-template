//! The tree-assertion pattern: render a view headless with Rune's Runtime and
//! assert on its element tree (role, label, text) instead of on pixels.

use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::hello::{self, GREETING, GREETING_LABEL, SIZE, State};

#[test]
fn hello_renders_one_labelled_text() {
    let env = Env {
        system_dark: true,
        scale: 2.0,
    };
    let mut rt = Runtime::new(State::default(), hello::view, SIZE, env);
    rt.frame(0.0);
    let elements = rt.elements();
    let greeting = elements
        .iter()
        .find(|e| e.key.as_deref() == Some("greeting"))
        .expect("the hello view has a greeting element");
    assert_eq!(greeting.role, "text");
    assert_eq!(greeting.label.as_deref(), Some(GREETING_LABEL));
    assert_eq!(greeting.text.as_deref(), Some(GREETING));
}
