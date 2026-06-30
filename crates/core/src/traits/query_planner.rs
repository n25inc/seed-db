use crate::command::Command;
use crate::error::Result;
use crate::plan::ExecutionPlan;
use crate::types::CollectionOptions;

/// Turns commands into execution plans.
pub trait QueryPlanner: Send + Sync {
    fn plan(&self, command: &Command, collection: &CollectionOptions) -> Result<ExecutionPlan>;
}
