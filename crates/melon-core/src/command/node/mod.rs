use crate::command::context::command_context::CommandContext;
use crate::command::context::command_source::CommandSource;

pub use melon_command::node::*;

pub mod attached {
    pub use melon_command::node::attached::*;
    pub type AttachedNode =
        melon_command::node::attached::AttachedNode<crate::command::CommandSource>;
    pub type RootAttachedNode =
        melon_command::node::attached::RootAttachedNode<crate::command::CommandSource>;
    pub type LiteralAttachedNode =
        melon_command::node::attached::LiteralAttachedNode<crate::command::CommandSource>;
    pub type CommandAttachedNode =
        melon_command::node::attached::CommandAttachedNode<crate::command::CommandSource>;
    pub type ArgumentAttachedNode =
        melon_command::node::attached::ArgumentAttachedNode<crate::command::CommandSource>;
}

pub mod detached {
    pub use melon_command::node::detached::*;
    pub type DetachedNode =
        melon_command::node::detached::DetachedNode<crate::command::CommandSource>;
    pub type LiteralDetachedNode =
        melon_command::node::detached::LiteralDetachedNode<crate::command::CommandSource>;
    pub type CommandDetachedNode =
        melon_command::node::detached::CommandDetachedNode<crate::command::CommandSource>;
    pub type ArgumentDetachedNode =
        melon_command::node::detached::ArgumentDetachedNode<crate::command::CommandSource>;
}

pub mod tree {
    pub use melon_command::node::tree::*;
    pub type Tree = melon_command::node::tree::Tree<crate::command::CommandSource>;
}

pub mod dispatcher {
    pub use melon_command::dispatcher::*;
    pub type CommandDispatcher =
        melon_command::dispatcher::CommandDispatcher<crate::command::CommandSource>;
}

pub type Command = melon_command::node::Command<CommandSource>;
pub type Requirement = melon_command::node::Requirement<CommandSource>;
pub type Requirements = melon_command::node::Requirements<CommandSource>;
pub type RedirectModifier = melon_command::node::RedirectModifier<CommandSource>;
pub type RedirectModifierResult = melon_command::node::RedirectModifierResult<CommandSource>;
pub type RedirectModifierExecutor = melon_command::node::RedirectModifierExecutor<CommandSource>;

/// A struct implementing this trait is able to run with a given context.
pub trait CommandExecutor: Sync + Send {
    /// Executes this executor for a command.
    fn execute(&self, context: &CommandContext) -> melon_command::node::CommandExecutorResult;
}

pub struct CommandExecutorAdapter<T>(pub T);

impl<T: CommandExecutor> melon_command::node::CommandExecutor<CommandSource>
    for CommandExecutorAdapter<T>
{
    fn execute(
        &self,
        context: &melon_command::context::command_context::CommandContext<'_, CommandSource>,
    ) -> melon_command::node::CommandExecutorResult {
        self.0.execute(context)
    }
}

pub struct ArcCommandExecutorAdapter(pub std::sync::Arc<dyn CommandExecutor>);

impl melon_command::node::CommandExecutor<CommandSource> for ArcCommandExecutorAdapter {
    fn execute(
        &self,
        context: &melon_command::context::command_context::CommandContext<'_, CommandSource>,
    ) -> melon_command::node::CommandExecutorResult {
        self.0.execute(context)
    }
}
