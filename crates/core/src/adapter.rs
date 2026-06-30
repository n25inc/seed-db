use crate::command::Command;
use crate::error::Result;
use crate::traits::CommandAdapter;

/// Pass-through command adapter for v0.
pub struct DefaultCommandAdapter;

impl DefaultCommandAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultCommandAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandAdapter for DefaultCommandAdapter {
    fn adapt(&self, command: Command) -> Result<Command> {
        Ok(command)
    }
}
