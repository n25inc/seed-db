use std::sync::Arc;

use crate::codec;
use crate::error::{Error, Result};
use crate::plan::{AccessPath, QueryTarget};
use crate::traits::{PlacementStrategy, ShardRuntime};
use crate::types::{CollectionName, DocId, Placement, ShardOp, ShardOpResult};

/// Orchestrates execution plans across placement and shard runtimes.
pub struct Executor<P, R> {
    placement: Arc<P>,
    runtime: Arc<R>,
}

impl<P, R> Executor<P, R>
where
    P: PlacementStrategy,
    R: ShardRuntime,
{
    pub fn new(placement: Arc<P>, runtime: Arc<R>) -> Self {
        Self { placement, runtime }
    }

    pub async fn execute_get(
        &self,
        collection: &CollectionName,
        doc_id: &DocId,
        plan: &crate::plan::ExecutionPlan,
    ) -> Result<Option<Vec<u8>>> {
        let placement = self.resolve_placement(plan).await?;
        let key = codec::doc_key(collection, doc_id);
        let result = self
            .runtime
            .execute(&placement, ShardOp::Get { key })
            .await?;

        match result {
            ShardOpResult::Value(bytes) => Ok(Some(bytes)),
            ShardOpResult::None => Ok(None),
            other => Err(Error::Other(format!("unexpected get result: {other:?}"))),
        }
    }

    pub async fn execute_put(
        &self,
        collection: &CollectionName,
        doc_id: &DocId,
        value: Vec<u8>,
        plan: &crate::plan::ExecutionPlan,
    ) -> Result<()> {
        let placement = self.resolve_placement(plan).await?;
        let key = codec::doc_key(collection, doc_id);
        self.runtime
            .execute(
                &placement,
                ShardOp::Put {
                    key,
                    value,
                },
            )
            .await?;
        Ok(())
    }

    pub async fn execute_delete(
        &self,
        collection: &CollectionName,
        doc_id: &DocId,
        plan: &crate::plan::ExecutionPlan,
    ) -> Result<()> {
        let placement = self.resolve_placement(plan).await?;
        let key = codec::doc_key(collection, doc_id);
        self.runtime
            .execute(&placement, ShardOp::Delete { key })
            .await?;
        Ok(())
    }

    pub async fn execute_scan(
        &self,
        collection: &CollectionName,
        plan: &crate::plan::ExecutionPlan,
    ) -> Result<Vec<(DocId, Vec<u8>)>> {
        if plan.query.access_path != AccessPath::CollectionScan {
            return Err(Error::InvalidArgument(
                "scan requires collection scan access path".into(),
            ));
        }

        let placement = self.resolve_placement(plan).await?;
        let (start, end) = codec::doc_scan_range(collection);
        let result = self
            .runtime
            .execute(
                &placement,
                ShardOp::Scan { start, end },
            )
            .await?;

        match result {
            ShardOpResult::ScanEntries(entries) => {
                let prefix = format!("doc:{}:", collection.as_str());
                let prefix_len = prefix.len();
                let mut docs = Vec::with_capacity(entries.len());
                for (key, value) in entries {
                    let key_str = String::from_utf8_lossy(&key);
                    if !key_str.starts_with(&prefix) {
                        continue;
                    }
                    let doc_id = key_str[prefix_len..].to_string();
                    docs.push((DocId::new(doc_id), value));
                }
                Ok(docs)
            }
            other => Err(Error::Other(format!("unexpected scan result: {other:?}"))),
        }
    }

    async fn resolve_placement(&self, plan: &crate::plan::ExecutionPlan) -> Result<Placement> {
        let shard_id = match plan.query.target {
            QueryTarget::OneShard(id) => id,
            QueryTarget::SomeShards(_) | QueryTarget::AllShards => {
                return Err(Error::Unsupported(
                    "multi-shard execution is not implemented".into(),
                ));
            }
        };
        self.placement.resolve(shard_id).await
    }
}
