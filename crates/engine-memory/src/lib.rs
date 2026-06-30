use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use futures::stream;
use seed_core::error::Result;
use seed_core::traits::StorageEngine;
use seed_core::types::BatchOp;
use tokio::sync::RwLock;

/// In-memory ordered key-value storage backed by a `BTreeMap`.
pub struct MemoryEngine {
    data: Arc<RwLock<BTreeMap<Vec<u8>, Vec<u8>>>>,
}

impl MemoryEngine {
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(BTreeMap::new())),
        }
    }
}

impl Default for MemoryEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StorageEngine for MemoryEngine {
    async fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        let data = self.data.read().await;
        Ok(data.get(key).cloned())
    }

    async fn put(&self, key: &[u8], value: &[u8]) -> Result<()> {
        let mut data = self.data.write().await;
        data.insert(key.to_vec(), value.to_vec());
        Ok(())
    }

    async fn delete(&self, key: &[u8]) -> Result<()> {
        let mut data = self.data.write().await;
        data.remove(key);
        Ok(())
    }

    async fn scan(&self, start: &[u8], end: &[u8]) -> Result<seed_core::traits::storage_engine::ScanStream> {
        let data = self.data.read().await;
        let entries: Vec<_> = data
            .range(start.to_vec()..=end.to_vec())
            .map(|(k, v)| Ok((k.clone(), v.clone())))
            .collect();
        Ok(Box::pin(stream::iter(entries)))
    }

    async fn flush(&self) -> Result<()> {
        Ok(())
    }

    async fn write_batch(&self, ops: Vec<BatchOp>) -> Result<()> {
        let mut data = self.data.write().await;
        for op in ops {
            match op {
                BatchOp::Put { key, value } => {
                    data.insert(key, value);
                }
                BatchOp::Delete { key } => {
                    data.remove(&key);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn put_get_roundtrip() {
        let engine = MemoryEngine::new();
        engine.put(b"k", b"v").await.unwrap();
        let value = engine.get(b"k").await.unwrap();
        assert_eq!(value, Some(b"v".to_vec()));
    }
}
