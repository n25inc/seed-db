use async_trait::async_trait;

use crate::error::Result;
use crate::types::{Placement, ShardOp, ShardOpResult};

/// Executes operations against a placed shard.
#[async_trait]
pub trait ShardRuntime: Send + Sync {
    async fn execute(&self, placement: &Placement, op: ShardOp) -> Result<ShardOpResult>;
}
