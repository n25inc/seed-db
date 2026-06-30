use std::sync::Arc;

use async_trait::async_trait;

use crate::error::Result;
use crate::types::{CollectionName, CollectionOptions, Placement, ShardId, ShardOp, ShardOpResult};

use super::catalog::Catalog;
use super::placement_strategy::PlacementStrategy;
use super::shard_router::ShardRouter;
use super::shard_runtime::ShardRuntime;

impl<T: ShardRouter + ?Sized> ShardRouter for Arc<T> {
    fn route(&self, shard_key: Option<&str>) -> Result<ShardId> {
        self.as_ref().route(shard_key)
    }
}

#[async_trait]
impl<T: PlacementStrategy + ?Sized> PlacementStrategy for Arc<T> {
    async fn resolve(&self, shard_id: ShardId) -> Result<Placement> {
        self.as_ref().resolve(shard_id).await
    }
}

#[async_trait]
impl<T: ShardRuntime + ?Sized> ShardRuntime for Arc<T> {
    async fn execute(&self, placement: &Placement, op: ShardOp) -> Result<ShardOpResult> {
        self.as_ref().execute(placement, op).await
    }
}

#[async_trait]
impl<T: Catalog + ?Sized> Catalog for Arc<T> {
    async fn create_collection(
        &self,
        name: &CollectionName,
        options: CollectionOptions,
    ) -> Result<()> {
        self.as_ref().create_collection(name, options).await
    }

    async fn open_collection(&self, name: &CollectionName) -> Result<CollectionOptions> {
        self.as_ref().open_collection(name).await
    }

    async fn list_collections(&self) -> Result<Vec<CollectionName>> {
        self.as_ref().list_collections().await
    }

    async fn delete_collection(&self, name: &CollectionName) -> Result<()> {
        self.as_ref().delete_collection(name).await
    }
}
