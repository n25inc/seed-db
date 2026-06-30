use async_trait::async_trait;

use crate::error::Result;
use crate::types::{CollectionName, CollectionOptions};

/// Stores collection and index metadata.
#[async_trait]
pub trait Catalog: Send + Sync {
    async fn create_collection(
        &self,
        name: &CollectionName,
        options: CollectionOptions,
    ) -> Result<()>;

    async fn open_collection(&self, name: &CollectionName) -> Result<CollectionOptions>;

    async fn list_collections(&self) -> Result<Vec<CollectionName>>;

    async fn delete_collection(&self, name: &CollectionName) -> Result<()>;
}
