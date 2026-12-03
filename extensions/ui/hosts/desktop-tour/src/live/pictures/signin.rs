//! The first run's gate at each of its steps: the welcome, the instance's
//! address, the browser waiting with its code, the success and the first
//! sync finishing.

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_ui_desktop::live::{Gate, LiveApp};
use systemprompt_ui_views::signin::SignInStage;

use super::super::{Observed, SceneError, settled, start};

const INSTANCE: &str = "https://acme.example";

fn at(o: &Observed, stage: SignInStage) -> Result<LiveApp, SceneError> {
    let mut app = start(o, AccountsSnapshot::default());
    if app.gate.is_none() {
        return Err(SceneError::Unmet("the sign-in gate did not show"));
    }
    app.gate = Some(Gate::at(stage));
    Ok(settled(app))
}

pub(super) fn welcome(o: &Observed) -> Result<LiveApp, SceneError> {
    at(o, SignInStage::Welcome)
}

pub(super) fn instance(o: &Observed) -> Result<LiveApp, SceneError> {
    at(
        o,
        SignInStage::Instance {
            checking: false,
            problem: None,
        },
    )
}

pub(super) fn browser(o: &Observed) -> Result<LiveApp, SceneError> {
    at(
        o,
        SignInStage::Browser {
            instance: INSTANCE.to_owned(),
            waiting: true,
            code: Some("KXQT-7342".to_owned()),
        },
    )
}

pub(super) fn success(o: &Observed) -> Result<LiveApp, SceneError> {
    at(
        o,
        SignInStage::Success {
            instance: INSTANCE.to_owned(),
        },
    )
}

pub(super) fn finalizing(o: &Observed) -> Result<LiveApp, SceneError> {
    at(
        o,
        SignInStage::Finalizing {
            synced: 4,
            total: 9,
        },
    )
}
