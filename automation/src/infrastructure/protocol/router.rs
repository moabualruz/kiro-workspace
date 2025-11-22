//! Message routing for AI-Automation Protocol

use crate::infrastructure::protocol::error::{ProtocolError, ProtocolResult};
use crate::infrastructure::protocol::handlers::{
    AnalysisHandler, ClarificationHandler, PhaseHandler, RefinementHandler, ValidationHandler,
};
use crate::infrastructure::protocol::types::Message;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Trait for message routing
pub trait MessageRouter {
    /// Routes a message to the appropriate handler
    fn route(&self, message: &Message) -> ProtocolResult<Message>;

    /// Registers a handler for a phase
    fn register_handler(&self, phase: &str, handler: Arc<dyn PhaseHandler>);

    /// Gets a handler for a phase
    fn get_handler(&self, phase: &str) -> ProtocolResult<Arc<dyn PhaseHandler>>;
}

/// Phase-aware message router
pub struct PhaseAwareRouter {
    handlers: Arc<RwLock<HashMap<String, Arc<dyn PhaseHandler>>>>,
}

impl PhaseAwareRouter {
    /// Creates a new router
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Creates a new router with default handlers
    pub fn with_default_handlers() -> Self {
        let router = Self::new();

        // Register default handlers
        router.register_handler("analysis", Arc::new(AnalysisHandler::new()));
        router.register_handler("clarification", Arc::new(ClarificationHandler::new()));
        router.register_handler("refinement", Arc::new(RefinementHandler::new()));
        router.register_handler("validation", Arc::new(ValidationHandler::new()));

        router
    }
}

impl Default for PhaseAwareRouter {
    fn default() -> Self {
        Self::with_default_handlers()
    }
}

impl MessageRouter for PhaseAwareRouter {
    fn route(&self, message: &Message) -> ProtocolResult<Message> {
        let handler = self.get_handler(message.phase())?;
        handler.handle(message)
    }

    fn register_handler(&self, phase: &str, handler: Arc<dyn PhaseHandler>) {
        let mut handlers = self.handlers.write().unwrap();
        handlers.insert(phase.to_string(), handler);
    }

    fn get_handler(&self, phase: &str) -> ProtocolResult<Arc<dyn PhaseHandler>> {
        let handlers = self.handlers.read().unwrap();
        handlers.get(phase).cloned().ok_or_else(|| {
            ProtocolError::RoutingError(format!("No handler registered for phase: {}", phase))
        })
    }
}

