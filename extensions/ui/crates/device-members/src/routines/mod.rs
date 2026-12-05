//! The `routines` extension: scheduled tasks on this device and in Cloud.
//!
//! [`RoutinesHandle`] is what the member provides to the shell: the proposal
//! desk the chat tools wait on, the local store kept beside the composition's
//! other state, the task settings, and the farm, cloud chat and sync clients
//! of the applied instance, reached through the routes of the
//! [`RoutinesConfig`] the composition root seeds. The
//! engine half offers the scheduled-task tools over the desk;
//! [`RoutinesClock`] ticks the local clock and syncs the store with the
//! instance; [`FarmExecutor`] starts runs of kind `farm` on the applied
//! instance's farm.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

pub mod chats;
mod clock;
pub mod config;
mod engine;
mod exec_error;
mod exec_farm;
mod exec_local;
mod exec_remote;
mod execution;
pub mod farm;
mod handle;
mod plan_files;
pub mod plans;
mod run_engine;
mod runner;
mod runs;

use std::sync::Arc;

use systemprompt::device::client::HttpClient;
use systemprompt::harness::contract::{
    BackgroundServicesSlot, DeviceContributions, EngineExtensionsSlot, ManifestAppliersSlot,
    RunExecutorsSlot, SpExtension,
};
use systemprompt::harness::extension::{
    AppliedInstance, ApplyError, ExtensionId, ExtensionMetadata, ManifestApplier, extension_id,
};
use systemprompt::routines::proposals::ProposalDesk;
use systemprompt::routines::store::{FileStorage, GovernedSync};

use crate::routines::chats::CloudChats;
use crate::routines::config::RoutinesConfig;
use crate::routines::farm::{FarmClient, GovernedFarm};

pub use clock::RoutinesClock;
pub use engine::{PERMISSION, RoutinesEngine};
pub use exec_error::ExecError;
pub use exec_farm::FarmExecutor;
pub use exec_remote::{RemoteCallError, RemoteSessions};
pub use execution::{
    EXEC_POLL, ExecOrigin, ExecRef, ExecStart, ExecUpdate, RoutinesExecutor, RunExecutor, RunPlace,
};
pub use handle::{RoutinesHandle, RoutinesHandleError, RoutinesTarget};
pub use plan_files::{
    DecisionAnswer, DecisionFile, PlanFileError, answer_decision, read_decisions, read_plan_front,
    set_phase_status, write_plan_front,
};
pub use run_engine::{RunEngine, RunStart, RunStartError};
pub use runner::{LOCAL_SERVER, RoutinesRunner};
pub use systemprompt::routines as contract;

/// Scheduled tasks as an instance-side extension.
#[derive(Debug, Default)]
pub struct RoutinesExtension {
    handle: RoutinesHandle,
}

impl RoutinesExtension {
    pub const ID: ExtensionId = extension_id!("routines");

    pub const fn handle(&self) -> &RoutinesHandle {
        &self.handle
    }

    pub(crate) const fn describe() -> ExtensionMetadata {
        ExtensionMetadata::new(Self::ID, "Routines")
    }
}

impl SpExtension for RoutinesExtension {
    fn metadata(&self) -> ExtensionMetadata {
        Self::describe()
    }

    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let ctx = c.ctx();
        let storage = FileStorage::in_dir(&ctx.paths.extension_state(&Self::ID));
        let settings = ctx.settings_for(&Self::ID);
        let provided = self.handle.clone();
        c.provide(move |r| {
            let config = r.get::<RoutinesConfig>()?;
            // Why: discard-ok: a second assembly keeps the first, the config is the same.
            let _kept = provided.execution().plan_context.set(config.plan_context);
            provided.attach(storage, settings);
            Ok(Arc::new(provided))
        });
        c.requires::<RoutinesConfig>();
        // Why: the headless run resolves the desk it answers proposals on as
        // `Arc<ProposalDesk>`.
        let desk: Arc<ProposalDesk> = Arc::new(self.handle.desk().clone());
        c.provide(move |_| Ok(Arc::new(desk)));
        c.slot::<EngineExtensionsSlot>()
            .add(Arc::new(RoutinesEngine::new(self.handle.desk().clone())));
        let handle = self.handle.clone();
        let http = ctx.http.clone();
        c.slot::<ManifestAppliersSlot>().add_with(move |r| {
            let config = r.get::<RoutinesConfig>()?;
            let applier: Arc<dyn ManifestApplier> = Arc::new(FollowInstance {
                handle,
                http,
                config,
            });
            Ok(applier)
        });
        c.slot::<BackgroundServicesSlot>()
            .add(Arc::new(RoutinesClock::new(
                self.handle.clone(),
                ctx.accounts.clone(),
            )))
            .add(Arc::new(RoutinesRunner::new(
                self.handle.clone(),
                ctx.paths.engine.home.clone(),
            )));
        let farm = FarmExecutor::new(self.handle.clone());
        let kind = systemprompt::harness::contract::RunExecutor::kind(&farm).clone();
        c.slot::<RunExecutorsSlot>().executor(kind, Arc::new(farm));
    }
}

struct FollowInstance {
    handle: RoutinesHandle,
    http: HttpClient,
    config: RoutinesConfig,
}

impl ManifestApplier for FollowInstance {
    fn apply(&self, instance: &AppliedInstance) -> Result<(), ApplyError> {
        let credentials = Arc::clone(&instance.credentials);
        let farm = GovernedFarm::new(
            &instance.client,
            self.http.clone(),
            Arc::clone(&credentials),
            &self.config.farm,
        );
        let chats = CloudChats::new(
            &instance.client,
            &self.config.chats_path,
            self.http.clone(),
            Arc::clone(&credentials),
        );
        let (Ok(farm), Ok(chats)) = (farm, chats) else {
            tracing::warn!("the instance address does not reach the routines clients");
            self.handle.withhold();
            return Ok(());
        };
        self.handle.follow(RoutinesTarget {
            account: instance.account.clone(),
            farm: FarmClient::new(Arc::new(farm)),
            chats,
            sync: GovernedSync::new(
                &instance.client,
                &self.config.routines_path,
                self.http.clone(),
                credentials,
            ),
        });
        Ok(())
    }

    fn clear(&self) {
        self.handle.withhold();
    }
}
