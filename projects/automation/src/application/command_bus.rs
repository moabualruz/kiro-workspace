//! Command bus for dispatching commands to handlers.
//!
//! The command bus is the central dispatcher for commands. It maintains
//! a registry of command handlers and routes commands to the appropriate handler.
//! Handlers are registered by command type and can be retrieved for execution.
//!
//! # Architecture
//!
//! The command bus implements the following patterns:
//! - **Handler Registration**: Handlers are registered by command type using TypeId
//! - **Async Dispatch**: Commands are dispatched asynchronously to handlers
//! - **Type-Safe Routing**: Handler lookup uses TypeId for type safety
//! - **Error Handling**: Missing handlers and execution errors are reported with context
//! - **Validation**: Handlers can be validated before dispatch
//! - **Thread Safety**: Uses DashMap for lock-free concurrent access
//!
//! # CQRS Pattern
//!
//! The command bus is part of the CQRS (Command Query Responsibility Segregation) pattern:
//! - Commands modify application state
//! - Each command type has exactly one handler
//! - Handlers are registered at application startup
//! - Commands are dispatched through the bus for consistent processing
//!
//! # Handler Registration
//!
//! Handlers must implement the `CommandHandler<C>` trait for their command type.
//! Handlers are registered with the bus using the `register` method:
//!
//! ```ignore
//! let bus = CommandBus::new();
//! let handler = Arc::new(CreateProjectHandler::new(repository));
//! bus.register::<CreateProjectCommand, _>(handler);
//! ```
//!
//! # Command Dispatch
//!
//! Commands are dispatched through the bus using the `dispatch` method:
//!
//! ```ignore
//! let command = CreateProjectCommand::new(...);
//! let result = bus.dispatch(command).await?;
//! ```
//!
//! The bus will:
//! 1. Look up the handler for the command type
//! 2. Call the handler's `handle` method
//! 3. Return the result or error
//!
//! # Error Handling
//!
//! The command bus returns `CommandError` for various failure scenarios:
//! - `HandlerNotFound`: No handler registered for command type
//! - `ValidationError`: Command validation failed
//! - `ExecutionError`: Command execution failed
//! - `NotFound`: Referenced entity not found
//! - `Conflict`: State conflict prevents operation
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::CommandBus;
//! use crate::application::commands::CreateProjectCommand;
//! use crate::application::handlers::CreateProjectHandler;
//!
//! // Create and configure bus
//! let bus = CommandBus::new();
//! let handler = Arc::new(CreateProjectHandler::new(repository));
//! bus.register::<CreateProjectCommand, _>(handler);
//!
//! // Dispatch command
//! let command = CreateProjectCommand::new(
//!     "my-project".to_string(),
//!     "layered".to_string(),
//!     "rust".to_string(),
//!     "backend".to_string(),
//!     vec![],
//! );
//! let result = bus.dispatch(command).await?;
//! ```
//!
//! # Thread Safety
//!
//! The command bus is thread-safe and can be shared across threads using `Arc<CommandBus>`.
//! It uses `DashMap` for lock-free concurrent access to handlers, enabling efficient
//! concurrent command dispatch.

use dashmap::DashMap;
use std::any::{Any, TypeId};
use std::sync::Arc;

use crate::application::commands::Command;
use crate::application::errors::CommandError;
use crate::application::handlers::CommandHandler;

/// Type alias for the complex handler dispatch return type
type HandlerDispatchFuture = std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<Box<dyn Any + Send + Sync>, CommandError>> + Send>,
>;

/// Wrapper trait for storing handlers in the command bus.
/// This allows us to store handlers of different types in a single map.
trait HandlerWrapper: Send + Sync {
    /// Dispatch a command to the handler.
    /// This method is called by the command bus to execute the handler.
    fn dispatch_any(&self, command: &dyn Any) -> HandlerDispatchFuture;
}

/// Concrete wrapper for a specific command handler.
struct ConcreteHandlerWrapper<C, H>
where
    C: Command + Clone + 'static,
    H: CommandHandler<C> + 'static,
{
    handler: Arc<H>,
    _phantom: std::marker::PhantomData<C>,
}

impl<C, H> ConcreteHandlerWrapper<C, H>
where
    C: Command + Clone + 'static,
    H: CommandHandler<C> + 'static,
{
    fn new(handler: Arc<H>) -> Self {
        Self {
            handler,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<C, H> HandlerWrapper for ConcreteHandlerWrapper<C, H>
where
    C: Command + Clone + 'static,
    H: CommandHandler<C> + 'static,
    C::Error: Into<CommandError>,
{
    fn dispatch_any(
        &self,
        command: &dyn Any,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = Result<Box<dyn Any + Send + Sync>, CommandError>>
                + Send,
        >,
    > {
        let command = command.downcast_ref::<C>().unwrap().clone();
        let handler = self.handler.clone();

        Box::pin(async move {
            match handler.handle(command).await {
                Ok(output) => Ok(Box::new(output) as Box<dyn Any + Send + Sync>),
                Err(e) => Err(e.into()),
            }
        })
    }
}

/// Central dispatcher for commands.
///
/// The command bus maintains a registry of command handlers and routes
/// commands to the appropriate handler. Handlers are registered by command type
/// and can be retrieved for execution.
///
/// # Architecture
///
/// The command bus uses a type-safe handler registry based on `TypeId`:
/// - Each command type maps to exactly one handler
/// - Handlers are stored as trait objects for dynamic dispatch
/// - Handler lookup is O(1) using TypeId as key
/// - Dispatch is async for I/O-bound operations
///
/// # Thread Safety
///
/// The command bus is thread-safe and can be shared across threads using Arc.
/// Uses DashMap for lock-free concurrent access to handlers, enabling:
/// - Multiple concurrent command dispatches
/// - Safe handler registration from multiple threads
/// - No global locks or mutexes
///
/// # Examples
///
/// ```ignore
/// use std::sync::Arc;
/// use crate::application::CommandBus;
///
/// // Create bus
/// let bus = Arc::new(CommandBus::new());
///
/// // Share across threads
/// let bus_clone = bus.clone();
/// tokio::spawn(async move {
///     let result = bus_clone.dispatch(command).await;
/// });
/// ```
#[derive(Clone)]
pub struct CommandBus {
    handlers: Arc<DashMap<TypeId, Arc<dyn HandlerWrapper>>>,
}

impl CommandBus {
    /// Creates a new command bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    ///
    /// let bus = CommandBus::new();
    /// ```
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(DashMap::new()),
        }
    }

    /// Registers a command handler for a specific command type.
    ///
    /// Each command type can have exactly one handler registered. If a handler
    /// is already registered for the command type, it will be replaced with the new one.
    ///
    /// # Type Parameters
    ///
    /// * `C` - The command type this handler processes. Must implement `Command + Clone + 'static`
    /// * `H` - The handler type. Must implement `CommandHandler<C> + 'static`
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler to register, wrapped in Arc for thread safety
    ///
    /// # Panics
    ///
    /// This method does not panic. If a handler is already registered for the command type,
    /// it will be silently replaced.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use std::sync::Arc;
    /// use crate::application::CommandBus;
    /// use crate::application::commands::CreateProjectCommand;
    /// use crate::application::handlers::CreateProjectHandler;
    ///
    /// let bus = CommandBus::new();
    /// let repository = Arc::new(ProjectRepository::new());
    /// let handler = Arc::new(CreateProjectHandler::new(repository));
    /// bus.register::<CreateProjectCommand, _>(handler);
    ///
    /// // Handler is now registered and can be dispatched
    /// let command = CreateProjectCommand::new(...);
    /// let result = bus.dispatch(command).await?;
    /// ```
    ///
    /// # Handler Requirements
    ///
    /// The handler must:
    /// - Implement `CommandHandler<C>` for the command type
    /// - Be thread-safe (Send + Sync)
    /// - Have a `handle` method that processes the command
    /// - Return `Result<C::Output, C::Error>`
    pub fn register<C, H>(&self, handler: Arc<H>)
    where
        C: Command + Clone + 'static,
        H: CommandHandler<C> + 'static,
        C::Error: Into<CommandError>,
    {
        let wrapper = Arc::new(ConcreteHandlerWrapper::new(handler));
        self.handlers.insert(TypeId::of::<C>(), wrapper);
    }

    /// Dispatches a command to its registered handler asynchronously.
    ///
    /// This method performs the following steps:
    /// 1. Looks up the handler for the command type using TypeId
    /// 2. Calls the handler's `handle` method with the command
    /// 3. Returns the result or error from the handler
    ///
    /// # Type Parameters
    ///
    /// * `C` - The command type to dispatch. Must implement `Command + 'static`
    ///
    /// # Arguments
    ///
    /// * `command` - The command to dispatch. Must be a valid instance of type C.
    ///
    /// # Returns
    ///
    /// * `Ok(C::Output)` if the command was handled successfully
    /// * `Err(C::Error)` if the command failed (converted from CommandError)
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - No handler is registered for the command type (`HandlerNotFound`)
    /// - The handler validation fails
    /// - The handler execution fails
    /// - Result downcasting fails (internal error)
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    /// use crate::application::commands::CreateProjectCommand;
    ///
    /// let bus = CommandBus::new();
    /// let command = CreateProjectCommand::new(
    ///     "my-project".to_string(),
    ///     "layered".to_string(),
    ///     "rust".to_string(),
    ///     "backend".to_string(),
    ///     vec![],
    /// );
    ///
    /// match bus.dispatch(command).await {
    ///     Ok(project_id) => println!("Project created: {}", project_id),
    ///     Err(e) => eprintln!("Failed to create project: {}", e),
    /// }
    /// ```
    ///
    /// # Async Behavior
    ///
    /// This method is async and should be called from an async context:
    /// ```ignore
    /// #[tokio::main]
    /// async fn main() {
    ///     let result = bus.dispatch(command).await?;
    /// }
    /// ```
    pub async fn dispatch<C>(&self, command: C) -> Result<C::Output, C::Error>
    where
        C: Command + 'static,
        C::Error: From<CommandError>,
    {
        let type_id = TypeId::of::<C>();

        // Look up handler by TypeId
        let handler_entry = self.handlers.get(&type_id);

        if handler_entry.is_none() {
            return Err(CommandError::HandlerNotFound {
                command_type: std::any::type_name::<C>().to_string(),
            }
            .into());
        }

        let handler = handler_entry.unwrap().clone();

        // Dispatch to handler wrapper
        let result = handler.dispatch_any(&command as &dyn Any).await?;

        // Downcast the result back to the expected output type
        result
            .downcast::<C::Output>()
            .map(|boxed| *boxed)
            .map_err(|_| {
                CommandError::ExecutionError {
                    command_type: std::any::type_name::<C>().to_string(),
                    reason: "Failed to downcast result".to_string(),
                }
                .into()
            })
    }

    /// Validates that a handler is registered for the command type.
    ///
    /// This method checks if a handler exists for the given command type without
    /// actually dispatching a command. Useful for startup validation or health checks.
    ///
    /// # Type Parameters
    ///
    /// * `C` - The command type to validate. Must implement `Command + 'static`
    ///
    /// # Returns
    ///
    /// * `Ok(())` if a handler is registered for the command type
    /// * `Err(CommandError::HandlerNotFound)` if no handler is registered
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    /// use crate::application::commands::CreateProjectCommand;
    /// use crate::application::handlers::CreateProjectHandler;
    ///
    /// let bus = CommandBus::new();
    /// let handler = Arc::new(CreateProjectHandler::new(repository));
    /// bus.register::<CreateProjectCommand, _>(handler);
    ///
    /// // Validate handler is registered
    /// bus.validate_handler::<CreateProjectCommand>()?;
    /// println!("Handler is registered!");
    /// ```
    ///
    /// # Use Cases
    ///
    /// - Startup validation: Ensure all required handlers are registered
    /// - Health checks: Verify command bus is properly configured
    /// - Testing: Validate handler registration in tests
    pub fn validate_handler<C>(&self) -> Result<(), CommandError>
    where
        C: Command + 'static,
    {
        if self.handlers.contains_key(&TypeId::of::<C>()) {
            Ok(())
        } else {
            Err(CommandError::HandlerNotFound {
                command_type: std::any::type_name::<C>().to_string(),
            })
        }
    }

    /// Gets the number of registered handlers.
    ///
    /// # Returns
    ///
    /// The number of handlers currently registered in the bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    ///
    /// let bus = CommandBus::new();
    /// assert_eq!(bus.handler_count(), 0);
    /// ```
    pub fn handler_count(&self) -> usize {
        self.handlers.len()
    }

    /// Clears all registered handlers.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    ///
    /// let bus = CommandBus::new();
    /// bus.clear();
    /// assert_eq!(bus.handler_count(), 0);
    /// ```
    pub fn clear(&self) {
        self.handlers.clear();
    }
}

impl Default for CommandBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_bus_creation() {
        let bus = CommandBus::new();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_command_bus_default() {
        let bus = CommandBus::default();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_command_bus_clear() {
        let bus = CommandBus::new();
        bus.clear();
        assert_eq!(bus.handler_count(), 0);
    }
}
