use seed_core::error::Result;
use seed_core::traits::ShardRouter;
use seed_core::types::ShardId;

/// Routes all shard keys to `ShardId(0)`.
pub struct SingleShardRouter;

impl SingleShardRouter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SingleShardRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl ShardRouter for SingleShardRouter {
    fn route(&self, _shard_key: Option<&str>) -> Result<ShardId> {
        Ok(ShardId(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn always_routes_to_shard_zero() {
        let router = SingleShardRouter::new();
        assert_eq!(router.route(None).unwrap(), ShardId(0));
        assert_eq!(router.route(Some("tenant")).unwrap(), ShardId(0));
    }
}
