use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use seed_core::codec;
use seed_core::error::{Error, Result};
use seed_core::traits::Catalog;
use seed_core::types::{CollectionName, CollectionOptions};
use tokio::sync::RwLock;

/// Ephemeral in-memory catalog.
pub struct MemoryCatalog {
    collections: Arc<RwLock<HashMap<String, CollectionOptions>>>,
}

impl MemoryCatalog {
    pub fn new() -> Self {
        Self {
            collections: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for MemoryCatalog {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Catalog for MemoryCatalog {
    async fn create_collection(
        &self,
        name: &CollectionName,
        options: CollectionOptions,
    ) -> Result<()> {
        let mut collections = self.collections.write().await;
        if collections.contains_key(name.as_str()) {
            return Err(Error::CollectionAlreadyExists(name.as_str().to_string()));
        }
        let _meta_key = codec::collection_meta_key(name);
        collections.insert(name.as_str().to_string(), options);
        Ok(())
    }

    async fn open_collection(&self, name: &CollectionName) -> Result<CollectionOptions> {
        let collections = self.collections.read().await;
        collections
            .get(name.as_str())
            .cloned()
            .ok_or_else(|| Error::CollectionNotFound(name.as_str().to_string()))
    }

    async fn list_collections(&self) -> Result<Vec<CollectionName>> {
        let collections = self.collections.read().await;
        Ok(collections
            .keys()
            .map(|name| CollectionName::new(name.clone()))
            .collect())
    }

    async fn delete_collection(&self, name: &CollectionName) -> Result<()> {
        let mut collections = self.collections.write().await;
        collections
            .remove(name.as_str())
            .ok_or_else(|| Error::CollectionNotFound(name.as_str().to_string()))?;
        Ok(())
    }
}
