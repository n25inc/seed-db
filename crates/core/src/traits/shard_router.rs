use crate::error::Result;
use crate::types::ShardId;

/// Maps shard keys to logical shard identifiers.
pub trait ShardRouter: Send + Sync {
    fn route(&self, shard_key: Option<&str>) -> Result<ShardId>;
}
