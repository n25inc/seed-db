use serde_json::Value;

use crate::error::Result;
use crate::kernel::Kernel;
use crate::traits::{Catalog, PlacementStrategy, ShardRouter, ShardRuntime};
use crate::types::{CollectionName, DocId};

/// Collection handle for document operations.
pub struct Collection<'a, C, P, R, RT> {
    name: CollectionName,
    kernel: &'a Kernel<C, P, R, RT>,
}

impl<'a, C, P, R, RT> Collection<'a, C, P, R, RT>
where
    C: Catalog,
    P: PlacementStrategy,
    R: ShardRouter,
    RT: ShardRuntime,
{
    pub fn new(name: CollectionName, kernel: &'a Kernel<C, P, R, RT>) -> Self {
        Self { name, kernel }
    }

    pub fn name(&self) -> &CollectionName {
        &self.name
    }

    pub async fn insert(&self, doc_id: impl Into<DocId>, document: Value) -> Result<()> {
        self.kernel
            .insert_document(&self.name, doc_id.into(), document)
            .await
    }

    pub async fn get(&self, doc_id: impl Into<DocId>) -> Result<Option<Value>> {
        self.kernel.get_document(&self.name, &doc_id.into()).await
    }

    pub async fn delete(&self, doc_id: impl Into<DocId>) -> Result<()> {
        self.kernel
            .delete_document(&self.name, &doc_id.into())
            .await
    }

    pub async fn scan(&self) -> Result<Vec<(DocId, Value)>> {
        self.kernel.scan_collection(&self.name).await
    }
}
