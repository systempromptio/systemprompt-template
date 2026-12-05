//! The cloud provider of cloud runs' chats, as `DynWork`'s patch 10 has it.
//!
//! Never offered in the model picker, listed after every other provider so
//! nothing falls back onto it, and the composer's model chip left out of a
//! chat that answers only from it.

use systemprompt_models::session::run::ModelSpec;

use super::LiveApp;

// Why: the provider id DynWork's server plugin registers for Cloud chats.
const CLOUD_PROVIDER: &str = "dynwork-cloud";

fn is_cloud(model: &ModelSpec) -> bool {
    model
        .provider
        .as_ref()
        .is_some_and(|p| p.id.as_str() == CLOUD_PROVIDER)
}

// Why: a stable sort keeps the instance's order within each side.
pub(super) fn cloud_last(models: &mut [ModelSpec]) {
    models.sort_by_key(is_cloud);
}

impl LiveApp {
    // Why: the models the picker offers: every one but the cloud's.
    #[must_use]
    pub fn pickable_models(&self) -> Vec<ModelSpec> {
        self.models
            .iter()
            .filter(|m| !is_cloud(m))
            .cloned()
            .collect()
    }

    // Why: the open chat runs on the cloud provider, so its model is not
    // the person's to change.
    #[must_use]
    pub fn model_locked(&self) -> bool {
        let Some(id) = self
            .open
            .as_ref()
            .and_then(|o| o.session.as_ref())
            .and_then(|s| s.model.as_deref())
        else {
            return false;
        };
        self.models.iter().any(|m| m.id == id && is_cloud(m))
    }
}
