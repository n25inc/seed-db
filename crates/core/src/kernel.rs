use std::sync::Arc;

use serde_json::Value;

use crate::adapter::DefaultCommandAdapter;
use crate::command::Command;
use crate::error::Result;
use crate::executor::Executor;
use crate::planner::DefaultQueryPlanner;
use crate::traits::{
    Catalog, CommandAdapter, PlacementStrategy, QueryPlanner, ShardRouter, ShardRuntime,
};
use crate::types::{CollectionName, CollectionOptions, DocId};

/// Database-level coordinator owning catalog access and command dispatch.
pub struct Kernel<C, P, R, RT> {
    catalog: Arc<C>,
    adapter: Arc<DefaultCommandAdapter>,
    planner: DefaultQueryPlanner<Arc<R>>,
    executor: Executor<P, RT>,
}

impl<C, P, R, RT> Kernel<C, P, R, RT>
where
    C: Catalog,
    P: PlacementStrategy,
    R: ShardRouter,
    RT: ShardRuntime,
{
    pub fn new(
        catalog: Arc<C>,
        router: Arc<R>,
        placement: Arc<P>,
        runtime: Arc<RT>,
    ) -> Self {
        let planner = DefaultQueryPlanner::new(Arc::clone(&router));
        let executor = Executor::new(placement, runtime);
        Self {
            catalog,
            adapter: Arc::new(DefaultCommandAdapter::new()),
            planner,
            executor,
        }
    }

    pub async fn create_collection(
        &self,
        name: CollectionName,
        options: CollectionOptions,
    ) -> Result<()> {
        let command = Command::CreateCollection {
            name: name.clone(),
            options: options.clone(),
        };
        self.adapter.adapt(command)?;
        self.catalog.create_collection(&name, options).await
    }

    pub async fn open_collection(&self, name: &CollectionName) -> Result<CollectionOptions> {
        self.catalog.open_collection(name).await
    }

    pub async fn list_collections(&self) -> Result<Vec<CollectionName>> {
        self.catalog.list_collections().await
    }

    pub async fn insert_document(
        &self,
        collection: &CollectionName,
        doc_id: DocId,
        document: Value,
    ) -> Result<()> {
        let collection_opts = self.catalog.open_collection(collection).await?;
        let command = Command::InsertDocument {
            collection: collection.clone(),
            doc_id: doc_id.clone(),
            document: document.clone(),
        };
        let command = self.adapter.adapt(command)?;
        let plan = self.planner.plan(&command, &collection_opts)?;
        let bytes = serde_json::to_vec(&document)?;
        self.executor
            .execute_put(collection, &doc_id, bytes, &plan)
            .await
    }

    pub async fn get_document(
        &self,
        collection: &CollectionName,
        doc_id: &DocId,
    ) -> Result<Option<Value>> {
        let collection_opts = self.catalog.open_collection(collection).await?;
        let command = Command::GetDocument {
            collection: collection.clone(),
            doc_id: doc_id.clone(),
        };
        let command = self.adapter.adapt(command)?;
        let plan = self.planner.plan(&command, &collection_opts)?;
        let bytes = self
            .executor
            .execute_get(collection, doc_id, &plan)
            .await?;
        match bytes {
            Some(data) => Ok(Some(serde_json::from_slice(&data)?)),
            None => Ok(None),
        }
    }

    pub async fn delete_document(
        &self,
        collection: &CollectionName,
        doc_id: &DocId,
    ) -> Result<()> {
        let collection_opts = self.catalog.open_collection(collection).await?;
        let command = Command::DeleteDocument {
            collection: collection.clone(),
            doc_id: doc_id.clone(),
        };
        let command = self.adapter.adapt(command)?;
        let plan = self.planner.plan(&command, &collection_opts)?;
        self.executor
            .execute_delete(collection, doc_id, &plan)
            .await
    }

    pub async fn scan_collection(
        &self,
        collection: &CollectionName,
    ) -> Result<Vec<(DocId, Value)>> {
        let collection_opts = self.catalog.open_collection(collection).await?;
        let command = Command::ScanCollection {
            collection: collection.clone(),
        };
        let command = self.adapter.adapt(command)?;
        let plan = self.planner.plan(&command, &collection_opts)?;
        let entries = self.executor.execute_scan(collection, &plan).await?;
        let mut documents = Vec::with_capacity(entries.len());
        for (doc_id, bytes) in entries {
            let value = serde_json::from_slice(&bytes)?;
            documents.push((doc_id, value));
        }
        Ok(documents)
    }
}
