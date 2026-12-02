//! A debug build's launch sign-in:
//!
//! the instance, the pairing path and code the activity read from its launch
//! arguments, sent to the shell's own sign-in as the intents a person's presses
//! send, each when the sign-in shows the step it answers.
//!
//! Nothing here decides; the machine refuses or moves on exactly as it would
//! for typing.

use std::sync::{Mutex, MutexGuard, PoisonError};

use systemprompt_ui_phone::model::SignInStage;
use systemprompt_ui_phone::{Intent, PhoneState};

// Why: the step the launch sign-in answers next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Address,
    Path,
    Code,
}

// Why: a launch sign-in in progress, kept across polls.
#[derive(Debug)]
struct Launch {
    instance: String,
    pairing: bool,
    code: Option<String>,
    next: Step,
}

static LAUNCH: Mutex<Option<Launch>> = Mutex::new(None);

fn locked() -> MutexGuard<'static, Option<Launch>> {
    LAUNCH.lock().unwrap_or_else(PoisonError::into_inner)
}

// Why: a later launch sign-in replaces one still in progress, as a second
// set of typed answers would.
pub fn begin(instance: String, pairing: bool, code: Option<String>) {
    *locked() = Some(Launch {
        instance,
        pairing: pairing || code.is_some(),
        code,
        next: Step::Address,
    });
}

// Why: true when a step was sent this frame.
pub fn advance(state: &mut PhoneState) -> bool {
    let mut slot = locked();
    let Some(launch) = slot.as_mut() else {
        return false;
    };
    let ready = matches!(
        (launch.next, &state.signin),
        (
            Step::Address,
            SignInStage::Address {
                checking: false,
                ..
            } | SignInStage::Managed {
                checking: false,
                ..
            },
        ) | (Step::Path, SignInStage::Options { pairing: true, .. })
            | (
                Step::Code,
                SignInStage::Pairing {
                    checking: false,
                    ..
                },
            )
    );
    // Why: the stage alone can show before the client's start task has made
    // the sign-in, and a step sent then fails; it waits for a later poll.
    let open = state
        .client()
        .is_some_and(systemprompt_ui_phone::Client::sign_in_open);
    if !ready || !open {
        return false;
    }
    match launch.next {
        Step::Address => {
            state.send(Intent::SubmitAddress(launch.instance.clone()));
            launch.next = Step::Path;
            if !launch.pairing {
                *slot = None;
            }
        },
        Step::Path => {
            state.send(Intent::ChoosePairing);
            launch.next = Step::Code;
            if launch.code.is_none() {
                *slot = None;
            }
        },
        Step::Code => {
            if let Some(code) = launch.code.take() {
                state.send(Intent::PairingCode(code));
            }
            *slot = None;
        },
    }
    true
}
