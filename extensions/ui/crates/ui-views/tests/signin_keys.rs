// The sign-in flow by keyboard alone: Tab reaches the primary action and
// Space takes it, as it takes any button.
#![expect(clippy::panic, reason = "a test helper fails by panicking")]

use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{SignInIntent, SignInStage};

use crate::signin_host::{SignInHost, view};
use crate::views_support::{BRAND, REGULAR, focused, press, read, run};

fn tab_to(rt: &mut systemprompt_ui_views::components::theme::rune::Runtime<SignInHost>, key: &str) {
    for _ in 0..12 {
        if focused(rt).as_deref() == Some(key) {
            return;
        }
        press(rt, Key::Tab);
    }
    panic!("Tab never reached {key}; focus is on {:?}", focused(rt));
}

#[test]
fn the_flow_starts_and_retries_from_the_keyboard() {
    let mut rt = run(
        SignInHost::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    tab_to(&mut rt, "begin");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |h| h.intents.contains(&SignInIntent::Begin)));

    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.stage = SignInStage::Problem(systemprompt_ui_views::signin::SignInProblem::Refused);
    let mut rt = run(host, view, REGULAR, false);
    tab_to(&mut rt, "retry");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |h| h.intents.contains(&SignInIntent::Retry)));
}
