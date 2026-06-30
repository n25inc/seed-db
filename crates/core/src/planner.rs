use crate::command::Command;
use crate::error::Result;
use crate::plan::{AccessPath, ExecutionPlan, QueryPlan, QueryTarget};
use crate::traits::{QueryPlanner, ShardRouter};
use crate::types::{CollectionOptions, ShardId};

/// Default planner for primary-key and collection-scan access paths.
pub struct DefaultQueryPlanner<R> {
    router: R,
}

impl<R> DefaultQueryPlanner<R>
where
    R: ShardRouter,
{
    pub fn new(router: R) -> Self {
        Self { router }
    }

    fn route_shard(&self, collection: &CollectionOptions) -> Result<ShardId> {
        self.router
            .route(collection.shard_key.as_deref())
    }
}

impl<R> QueryPlanner for DefaultQueryPlanner<R>
where
    R: ShardRouter + Send + Sync,
{
    fn plan(&self, command: &Command, collection: &CollectionOptions) -> Result<ExecutionPlan> {
        let shard_id = self.route_shard(collection)?;
        let access_path = match command {
            Command::ScanCollection { .. } => AccessPath::CollectionScan,
            Command::GetDocument { .. }
            | Command::InsertDocument { .. }
            | Command::DeleteDocument { .. } => AccessPath::PrimaryKey,
            Command::CreateCollection { .. } => {
                return Err(crate::Error::InvalidArgument(
                    "create collection does not produce an execution plan".into(),
                ));
            }
        };

        Ok(ExecutionPlan {
            query: QueryPlan {
                target: QueryTarget::OneShard(shard_id),
                access_path,
            },
            shard_key: collection.shard_key.clone(),
        })
    }
}
