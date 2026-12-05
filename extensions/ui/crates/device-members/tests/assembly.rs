//! Members assembled the way the composition root assembles them: each
//! contributes, the values and slots are built once, and a test reads the
//! results from the assembled dependencies.

use std::sync::Arc;

use systemprompt::engine::store::Store;
use systemprompt::harness::contract::{
    BackgroundServices, Dependencies, EngineExtensions, SpExtension, SpExtensions,
};
use systemprompt::harness::extension::{
    AppliedInstance, EnabledExtensions, EngineExtension, ExtensionError, ExtensionId,
    ManifestAppliers, SpContext,
};

pub(crate) struct Assembly {
    deps: Dependencies,
}

pub(crate) fn member<E: SpExtension>(extension: &Arc<E>) -> Arc<dyn SpExtension> {
    Arc::<E>::clone(extension)
}

pub(crate) fn assemble(
    ctx: &SpContext,
    members: impl IntoIterator<Item = Arc<dyn SpExtension>>,
) -> Assembly {
    let seed = Dependencies::new().with(Store::open_in_memory().unwrap());
    let deps = SpExtensions::from_extensions(members)
        .unwrap()
        .assemble(ctx, seed)
        .unwrap();
    Assembly { deps }
}

impl Assembly {
    pub(crate) fn provided<T: Send + Sync + 'static>(&self) -> Arc<T> {
        self.deps.get_arc::<T>().unwrap()
    }

    pub(crate) fn is_provided<T: Send + Sync + 'static>(&self) -> bool {
        self.deps.get_arc::<T>().is_ok()
    }

    pub(crate) fn engines(&self) -> Arc<EngineExtensions> {
        Arc::clone(self.deps.get::<Arc<EngineExtensions>>().unwrap())
    }

    pub(crate) fn engine(&self, id: &ExtensionId) -> Arc<dyn EngineExtension> {
        self.engines()
            .iter()
            .find(|extension| &extension.metadata().id == id)
            .map(Arc::clone)
            .unwrap()
    }

    pub(crate) fn appliers(&self) -> Arc<ManifestAppliers> {
        Arc::clone(self.deps.get::<Arc<ManifestAppliers>>().unwrap())
    }

    pub(crate) fn services(&self) -> Arc<BackgroundServices> {
        Arc::clone(self.deps.get::<Arc<BackgroundServices>>().unwrap())
    }

    pub(crate) fn follow(
        &self,
        instance: &AppliedInstance,
        enabled: &ExtensionId,
    ) -> Result<(), ExtensionError> {
        let mut instance = instance.clone();
        instance.extensions = Some(EnabledExtensions::from_iter([enabled.clone()]));
        self.appliers().apply(&instance)
    }
}
