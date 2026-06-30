use serde::{Deserialize, Serialize};

/// Logical shard identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShardId(pub u32);

/// Collection name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CollectionName(pub String);

impl CollectionName {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for CollectionName {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

/// Document identifier within a collection.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocId(pub String);

impl DocId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for DocId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

/// Per-collection configuration stored in the catalog.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CollectionOptions {
    pub shard_key: Option<String>,
}

/// Sharding mode for database configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShardingMode {
    Single,
    Hash { num_shards: u32 },
}

impl Default for ShardingMode {
    fn default() -> Self {
        Self::Single
    }
}

/// Physical placement target for a logical shard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placement {
    Local { shard_id: ShardId },
}

/// A single write operation in a storage batch.
#[derive(Debug, Clone)]
pub enum BatchOp {
    Put { key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8> },
}

/// Operation executed against a shard runtime.
#[derive(Debug, Clone)]
pub enum ShardOp {
    Get { key: Vec<u8> },
    Put { key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8> },
    WriteBatch { ops: Vec<BatchOp> },
    Scan { start: Vec<u8>, end: Vec<u8> },
}

/// Result of a shard operation.
#[derive(Debug, Clone)]
pub enum ShardOpResult {
    None,
    Value(Vec<u8>),
    ScanEntries(Vec<(Vec<u8>, Vec<u8>)>),
}
