use async_trait::async_trait;
use seed_core::error::Result;
use seed_core::traits::PlacementStrategy;
use seed_core::types::{Placement, ShardId};

/// Maps every shard to a local placement target.
pub struct LocalPlacement;

impl LocalPlacement {
    pub fn new() -> Self {
        Self
    }
}

impl Default for LocalPlacement {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PlacementStrategy for LocalPlacement {
    async fn resolve(&self, shard_id: ShardId) -> Result<Placement> {
        Ok(Placement::Local { shard_id })
    }
}
