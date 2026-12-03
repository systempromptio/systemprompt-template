//! The sign-in the instance ended and the one it refused: each says why and
//! offers the way back.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::PhoneSignInWords as W;
use super::{Step, back, button, words};
use crate::model::SignInStage;
use crate::state::{Intent, PhoneState};
use crate::view::Ctx;

pub(super) fn lapsed(c: &Ctx<'_>, locale: Locale, instance: &str, address: &str) -> Step {
    let again = address.to_owned();
    Step {
        heading: W::LapsedTitle.text(locale).to_owned(),
        body: vec![words(
            c,
            W::LapsedBody.say(locale, &[("instance", instance)]),
        )],
        actions: vec![
            button(
                c,
                ("signin-again", W::SignInAgain.text(locale)),
                ButtonKind::Primary,
                move |s: &mut PhoneState| {
                    s.send(Intent::SubmitAddress(again.clone()));
                },
            ),
            button(
                c,
                ("signin-other", W::OtherInstance.text(locale)),
                ButtonKind::Ghost,
                |s: &mut PhoneState| s.signin = SignInStage::default(),
            ),
        ],
    }
}

pub(super) fn denied(c: &Ctx<'_>, locale: Locale, instance: &str) -> Step {
    Step {
        heading: W::DeniedTitle.text(locale).to_owned(),
        body: vec![words(
            c,
            W::DeniedBody.say(locale, &[("instance", instance)]),
        )],
        actions: vec![back(c, W::OtherInstance.text(locale))],
    }
}
