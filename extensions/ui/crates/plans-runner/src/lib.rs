//! The conversation plans runner (docs/ui/dynwork-plans-runner-design.md
//! section 2).
//!
//! A plan's phases driven one at a time through core's `RunExecutor`, the
//! agent's plan tools, and [`PlansHandle`], the API the desktop host's plans
//! views call.
//!
//! No person-visible wording lives here: the runner writes codes with their
//! values, and [`message`] holds the catalogue of those codes with the English
//! kept as their reserve text; saying them in a language belongs to the views.

mod change;
pub mod decisions;
pub mod error;
pub mod files;
pub mod handle;
pub mod here;
pub mod machine;
pub mod message;
pub mod mode;
pub mod reason;
pub mod runner;
pub mod skills;
pub mod store;
pub mod tools;
pub mod verify;

use std::sync::Arc;

use systemprompt_device_members::routines::RoutinesHandle;
use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_harness::contract::{
    BackgroundServicesSlot, DeviceContributions, EngineExtensionsSlot, SpExtension,
};
use systemprompt_harness::extension::{ExtensionId, ExtensionMetadata, extension_id};

pub use handle::{
    ChangeKind, PlanChange, PlanRunMode, PlanRunScope, PlansCommand, PlansError, PlansHandle,
};
pub use here::HerePrompt;
pub use runner::PlansRunner;

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

#[derive(Debug, Default)]
pub struct PlansExtension {
    handle: PlansHandle,
}

impl PlansExtension {
    pub const ID: ExtensionId = extension_id!("plans");

    pub const fn handle(&self) -> &PlansHandle {
        &self.handle
    }

    pub const fn describe() -> ExtensionMetadata {
        ExtensionMetadata::new(Self::ID, "Plans")
    }
}

impl SpExtension for PlansExtension {
    fn metadata(&self) -> ExtensionMetadata {
        Self::describe()
    }

    // Why: the executor is the routines member's, so this member comes after
    // it; the plans folder is the routines config's.
    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let ctx = c.ctx();
        let state = ctx.paths.extension_state(&Self::ID);
        self.handle.attach_state(state.clone());
        let provided = self.handle.clone();
        c.provide(move |r| {
            let routines = r.get::<RoutinesHandle>()?;
            provided.attach_executor(routines.executor());
            Ok(Arc::new(provided))
        });
        c.requires::<RoutinesHandle>();
        c.requires::<RoutinesConfig>();
        let handle = self.handle.clone();
        let locks = self.handle.shared_locks();
        c.slot::<EngineExtensionsSlot>().add_with(move |r| {
            let config = r.get::<RoutinesConfig>()?;
            let engine: Arc<dyn systemprompt_engine::run::extension::EngineExtension> =
                Arc::new(tools::PlansEngine {
                    plans: config.plans_dir,
                    locks,
                });
            Ok(engine)
        });
        c.slot::<BackgroundServicesSlot>().add_with(move |r| {
            let config = r.get::<RoutinesConfig>()?;
            let service: Arc<dyn systemprompt_harness::extension::BackgroundService> =
                Arc::new(PlansRunner::new(handle, state, config.plans_dir));
            Ok(service)
        });
    }
}
