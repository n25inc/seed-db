use std::path::PathBuf;
use std::sync::Arc;

use seed_catalog_memory::MemoryCatalog;
use seed_core::collection::Collection;
use seed_core::error::Result;
use seed_core::types::{CollectionName, CollectionOptions, ShardingMode};
use seed_core::Db as CoreDb;
use seed_engine_memory::MemoryEngine;
use seed_placement_local::LocalPlacement;
use seed_router_single::SingleShardRouter;
use seed_runtime_local::LocalShardRuntime;

type WiredDb = CoreDb<MemoryCatalog, LocalPlacement, SingleShardRouter, LocalShardRuntime>;

/// Main database handle with default in-memory plugins wired.
pub struct Db(WiredDb);

/// Builder for opening a database with default in-memory plugins.
pub struct DbBuilder {
    path: Option<PathBuf>,
    sharding: ShardingMode,
}

impl DbBuilder {
    pub fn path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn sharding(mut self, mode: ShardingMode) -> Self {
        self.sharding = mode;
        self
    }

    pub async fn open(self) -> Result<Db> {
        let engine = Arc::new(MemoryEngine::new());
        let catalog = Arc::new(MemoryCatalog::new());
        let router = Arc::new(SingleShardRouter::new());
        let placement = Arc::new(LocalPlacement::new());
        let runtime = Arc::new(LocalShardRuntime::new(engine));

        let mut builder = WiredDb::builder()
            .catalog(catalog)
            .router(router)
            .placement(placement)
            .runtime(runtime)
            .sharding(self.sharding);

        if let Some(path) = self.path {
            builder = builder.path(path);
        }

        Ok(Db(builder.open().await?))
    }
}

impl Default for DbBuilder {
    fn default() -> Self {
        Self {
            path: None,
            sharding: ShardingMode::Single,
        }
    }
}

impl Db {
    pub fn builder() -> DbBuilder {
        DbBuilder::default()
    }

    pub async fn create_collection(
        &self,
        name: impl Into<CollectionName>,
        options: CollectionOptions,
    ) -> Result<()> {
        self.0.create_collection(name, options).await
    }

    pub async fn collection(
        &self,
        name: impl Into<CollectionName>,
    ) -> Result<Collection<'_, MemoryCatalog, LocalPlacement, SingleShardRouter, LocalShardRuntime>>
    {
        self.0.collection(name).await
    }

    pub async fn list_collections(&self) -> Result<Vec<CollectionName>> {
        self.0.list_collections().await
    }
}
