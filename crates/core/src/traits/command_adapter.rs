use crate::command::Command;
use crate::error::Result;

/// Converts external requests into internal commands.
pub trait CommandAdapter: Send + Sync {
    fn adapt(&self, command: Command) -> Result<Command>;
}
