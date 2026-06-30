use std::pin::Pin;

use async_trait::async_trait;
use futures::Stream;

use crate::error::Result;
use crate::types::BatchOp;

pub type ScanStream = Pin<Box<dyn Stream<Item = Result<(Vec<u8>, Vec<u8>)>> + Send>>;

/// Ordered key-value storage engine interface.
#[async_trait]
pub trait StorageEngine: Send + Sync {
    async fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>>;

    async fn put(&self, key: &[u8], value: &[u8]) -> Result<()>;

    async fn delete(&self, key: &[u8]) -> Result<()>;

    async fn scan(&self, start: &[u8], end: &[u8]) -> Result<ScanStream>;

    async fn flush(&self) -> Result<()>;

    async fn write_batch(&self, ops: Vec<BatchOp>) -> Result<()>;
}
