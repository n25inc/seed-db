use std::sync::Arc;

use async_trait::async_trait;
use futures::StreamExt;
use seed_core::error::Result;
use seed_core::traits::{ShardRuntime, StorageEngine};
use seed_core::types::{Placement, ShardOp, ShardOpResult};

/// Executes shard operations against a local storage engine.
pub struct LocalShardRuntime {
    engine: Arc<dyn StorageEngine>,
}

impl LocalShardRuntime {
    pub fn new(engine: Arc<dyn StorageEngine>) -> Self {
        Self { engine }
    }
}

#[async_trait]
impl ShardRuntime for LocalShardRuntime {
    async fn execute(&self, placement: &Placement, op: ShardOp) -> Result<ShardOpResult> {
        match placement {
            Placement::Local { .. } => {}
        }

        match op {
            ShardOp::Get { key } => {
                let value = self.engine.get(&key).await?;
                Ok(match value {
                    Some(bytes) => ShardOpResult::Value(bytes),
                    None => ShardOpResult::None,
                })
            }
            ShardOp::Put { key, value } => {
                self.engine.put(&key, &value).await?;
                Ok(ShardOpResult::None)
            }
            ShardOp::Delete { key } => {
                self.engine.delete(&key).await?;
                Ok(ShardOpResult::None)
            }
            ShardOp::WriteBatch { ops } => {
                self.engine.write_batch(ops).await?;
                Ok(ShardOpResult::None)
            }
            ShardOp::Scan { start, end } => {
                let mut stream = self.engine.scan(&start, &end).await?;
                let mut entries = Vec::new();
                while let Some(item) = stream.next().await {
                    entries.push(item?);
                }
                Ok(ShardOpResult::ScanEntries(entries))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use seed_core::types::ShardId;
    use seed_engine_memory::MemoryEngine;

    use super::*;

    #[tokio::test]
    async fn executes_put_and_get() {
        let engine = Arc::new(MemoryEngine::new());
        let runtime = LocalShardRuntime::new(engine);
        let placement = Placement::Local {
            shard_id: ShardId(0),
        };

        runtime
            .execute(
                &placement,
                ShardOp::Put {
                    key: b"k".to_vec(),
                    value: b"v".to_vec(),
                },
            )
            .await
            .unwrap();

        let result = runtime
            .execute(
                &placement,
                ShardOp::Get {
                    key: b"k".to_vec(),
                },
            )
            .await
            .unwrap();

        match result {
            ShardOpResult::Value(bytes) => assert_eq!(bytes, b"v".to_vec()),
            other => panic!("unexpected result: {other:?}"),
        }
    }
}
