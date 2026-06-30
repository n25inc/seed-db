use std::path::PathBuf;
use std::sync::Arc;

use crate::collection::Collection;
use crate::error::Result;
use crate::kernel::Kernel;
use crate::traits::{Catalog, PlacementStrategy, ShardRouter, ShardRuntime};
use crate::types::{CollectionName, CollectionOptions, ShardingMode};

/// Wired plugin components required to open a database.
pub struct DbComponents<C, P, R, RT> {
    pub catalog: Arc<C>,
    pub router: Arc<R>,
    pub placement: Arc<P>,
    pub runtime: Arc<RT>,
}

/// Database builder for composing plugin implementations.
pub struct DbBuilder<C, P, R, RT> {
    path: Option<PathBuf>,
    sharding: ShardingMode,
    catalog: Option<Arc<C>>,
    router: Option<Arc<R>>,
    placement: Option<Arc<P>>,
    runtime: Option<Arc<RT>>,
}

impl<C, P, R, RT> DbBuilder<C, P, R, RT>
where
    C: Catalog,
    P: PlacementStrategy,
    R: ShardRouter,
    RT: ShardRuntime,
{
    pub fn new() -> Self {
        Self {
            path: None,
            sharding: ShardingMode::Single,
            catalog: None,
            router: None,
            placement: None,
            runtime: None,
        }
    }

    pub fn path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn sharding(mut self, mode: ShardingMode) -> Self {
        self.sharding = mode;
        self
    }

    pub fn catalog(mut self, catalog: Arc<C>) -> Self {
        self.catalog = Some(catalog);
        self
    }

    pub fn router(mut self, router: Arc<R>) -> Self {
        self.router = Some(router);
        self
    }

    pub fn placement(mut self, placement: Arc<P>) -> Self {
        self.placement = Some(placement);
        self
    }

    pub fn runtime(mut self, runtime: Arc<RT>) -> Self {
        self.runtime = Some(runtime);
        self
    }

    pub fn components(mut self, components: DbComponents<C, P, R, RT>) -> Self {
        self.catalog = Some(components.catalog);
        self.router = Some(components.router);
        self.placement = Some(components.placement);
        self.runtime = Some(components.runtime);
        self
    }

    pub async fn open(self) -> Result<Db<C, P, R, RT>> {
        let _path = self.path;
        if matches!(self.sharding, ShardingMode::Hash { .. }) {
            return Err(crate::Error::Unsupported(
                "hash sharding is not implemented".into(),
            ));
        }

        let catalog = self
            .catalog
            .ok_or_else(|| crate::Error::InvalidArgument("catalog plugin is required".into()))?;
        let router = self
            .router
            .ok_or_else(|| crate::Error::InvalidArgument("router plugin is required".into()))?;
        let placement = self
            .placement
            .ok_or_else(|| crate::Error::InvalidArgument("placement plugin is required".into()))?;
        let runtime = self
            .runtime
            .ok_or_else(|| crate::Error::InvalidArgument("runtime plugin is required".into()))?;

        let kernel = Kernel::new(catalog, router, placement, runtime);
        Ok(Db { kernel })
    }
}

impl<C, P, R, RT> Default for DbBuilder<C, P, R, RT>
where
    C: Catalog,
    P: PlacementStrategy,
    R: ShardRouter,
    RT: ShardRuntime,
{
    fn default() -> Self {
        Self::new()
    }
}

/// Open database handle.
pub struct Db<C, P, R, RT> {
    kernel: Kernel<C, P, R, RT>,
}

impl<C, P, R, RT> Db<C, P, R, RT>
where
    C: Catalog,
    P: PlacementStrategy,
    R: ShardRouter,
    RT: ShardRuntime,
{
    pub fn builder() -> DbBuilder<C, P, R, RT> {
        DbBuilder::new()
    }

    pub async fn create_collection(
        &self,
        name: impl Into<CollectionName>,
        options: CollectionOptions,
    ) -> Result<()> {
        self.kernel.create_collection(name.into(), options).await
    }

    pub async fn collection(&self, name: impl Into<CollectionName>) -> Result<Collection<C, P, R, RT>> {
        let name = name.into();
        self.kernel.open_collection(&name).await?;
        Ok(Collection::new(name, &self.kernel))
    }

    pub async fn list_collections(&self) -> Result<Vec<CollectionName>> {
        self.kernel.list_collections().await
    }
}
