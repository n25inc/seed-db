use crate::types::ShardId;

/// How a query targets shards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryTarget {
    OneShard(ShardId),
    SomeShards(Vec<ShardId>),
    AllShards,
}

/// How a query accesses data within a shard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessPath {
    PrimaryKey,
    CollectionScan,
}

/// Planned query shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryPlan {
    pub target: QueryTarget,
    pub access_path: AccessPath,
}

/// Executable plan produced by the planner.
#[derive(Debug, Clone)]
pub struct ExecutionPlan {
    pub query: QueryPlan,
    pub shard_key: Option<String>,
}
