use async_trait::async_trait;

use crate::error::Result;
use crate::types::{Placement, ShardId};

/// Maps logical shards to physical placement targets.
#[async_trait]
pub trait PlacementStrategy: Send + Sync {
    async fn resolve(&self, shard_id: ShardId) -> Result<Placement>;
}
