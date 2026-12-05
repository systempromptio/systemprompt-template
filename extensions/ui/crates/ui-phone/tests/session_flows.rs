// The session's end against core's scripted instance: once the phone has
// signed out, the client opens a fresh sign-in, so the person can reach the
// instance's sign-in options again without the app being restarted.

use systemprompt_scripted_instance::ScriptedInstance;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::SignInStage;
use systemprompt_ui_phone::{Client, Screen};
use systemprompt_ui_sections::settings::SettingsIntent;

use crate::flows::{phone, sign_in, until};

#[tokio::test(flavor = "multi_thread")]
async fn signs_out_and_reaches_the_sign_in_again() {
    let instance = ScriptedInstance::builder()
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    rt.update(|s, _| {
        s.settings_intent(SettingsIntent::AskSignOut);
        s.settings_intent(SettingsIntent::ConfirmSignOut);
    });
    until(&mut rt, "the sign-in again", |s| {
        s.routes.root() == &Screen::SignIn
            && s.client().is_some_and(Client::sign_in_open)
            && matches!(
                s.signin,
                SignInStage::Address { .. } | SignInStage::Options { .. }
            )
    })
    .await;
    if matches!(rt.state.signin, SignInStage::Address { .. }) {
        let address = instance.base_url().to_owned();
        rt.update(move |s, _| {
            s.address = TextEdit::new(address);
            s.submit_address();
        });
    }
    until(&mut rt, "the sign-in options again", |s| {
        matches!(s.signin, SignInStage::Options { .. })
    })
    .await;
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}
