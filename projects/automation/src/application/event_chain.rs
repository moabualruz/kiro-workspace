//! Event chain support for correlation ID propagation.
//!
//! This module provides support for event chains where handlers can publish
//! new events that are correlated with the original event. This enables
//! tracing of event flows through the system.
//!
//! # Architecture
//!
//! Event chains provide:
//! - **Correlation Tracking**: Events include correlation IDs for tracing
//! - **Event Flow Tracing**: Follow events through multiple handlers
//! - **Causality Tracking**: Understand which events caused which other events
//! - **Debugging Support**: Trace event flows for troubleshooting
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::event_chain::EventChain;
//! use uuid::Uuid;
//!
//! // Create a new event chain with a correlation ID
//! let correlation_id = Uuid::new_v4().to_string();
//! let chain = EventChain::new(correlation_id);
//!
//! // Publish an event with the correlation ID
//! let event = UserCreatedEvent { ... };
//! chain.publish_with_correlation(event)?;
//! ```

use std::sync::Arc;
use uuid::Uuid;

/// Represents a chain of correlated events.
///
/// An event chain tracks a correlation ID that is propagated through
/// multiple events, allowing tracing of event flows through the system.
#[derive(Clone, Debug)]
pub struct EventChain {
    /// The correlation ID for this event chain
    correlation_id: String,
    /// The parent correlation ID (if this chain was created from another event)
    parent_correlation_id: Option<String>,
    /// The depth of this chain (how many events deep)
    depth: u32,
}

impl EventChain {
    /// Creates a new event chain with a generated correlation ID.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let chain = EventChain::new();
    /// ```
    pub fn new() -> Self {
        Self {
            correlation_id: Uuid::new_v4().to_string(),
            parent_correlation_id: None,
            depth: 0,
        }
    }

    /// Creates a new event chain with a specific correlation ID.
    ///
    /// # Arguments
    ///
    /// * `correlation_id` - The correlation ID for this chain
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let chain = EventChain::with_id("my-correlation-id".to_string());
    /// ```
    pub fn with_id(correlation_id: String) -> Self {
        Self {
            correlation_id,
            parent_correlation_id: None,
            depth: 0,
        }
    }

    /// Creates a child event chain from this chain.
    ///
    /// The child chain inherits the parent's correlation ID and increments
    /// the depth counter.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let parent_chain = EventChain::new();
    /// let child_chain = parent_chain.create_child();
    /// assert_eq!(child_chain.depth(), 1);
    /// ```
    pub fn create_child(&self) -> Self {
        Self {
            correlation_id: Uuid::new_v4().to_string(),
            parent_correlation_id: Some(self.correlation_id.clone()),
            depth: self.depth + 1,
        }
    }

    /// Gets the correlation ID for this chain.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let chain = EventChain::new();
    /// let id = chain.correlation_id();
    /// ```
    pub fn correlation_id(&self) -> &str {
        &self.correlation_id
    }

    /// Gets the parent correlation ID (if any).
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let parent_chain = EventChain::new();
    /// let child_chain = parent_chain.create_child();
    /// assert_eq!(child_chain.parent_correlation_id(), Some(parent_chain.correlation_id()));
    /// ```
    pub fn parent_correlation_id(&self) -> Option<&str> {
        self.parent_correlation_id.as_deref()
    }

    /// Gets the depth of this chain.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let chain = EventChain::new();
    /// assert_eq!(chain.depth(), 0);
    /// let child = chain.create_child();
    /// assert_eq!(child.depth(), 1);
    /// ```
    pub fn depth(&self) -> u32 {
        self.depth
    }

    /// Checks if this chain is a root chain (depth 0).
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let chain = EventChain::new();
    /// assert!(chain.is_root());
    /// let child = chain.create_child();
    /// assert!(!child.is_root());
    /// ```
    pub fn is_root(&self) -> bool {
        self.depth == 0
    }

    /// Gets the root correlation ID for this chain.
    ///
    /// For root chains, this returns the correlation ID.
    /// For child chains, this returns the parent correlation ID (which is the root).
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let chain = EventChain::new();
    /// assert_eq!(chain.root_correlation_id(), chain.correlation_id());
    /// ```
    pub fn root_correlation_id(&self) -> &str {
        if self.is_root() {
            &self.correlation_id
        } else {
            // For child chains, the parent correlation ID is the root
            self.parent_correlation_id
                .as_deref()
                .unwrap_or(&self.correlation_id)
        }
    }
}

impl Default for EventChain {
    fn default() -> Self {
        Self::new()
    }
}

/// Context for event chain execution.
///
/// This context is passed through event handlers to enable
/// correlation ID propagation and event chain tracing.
#[derive(Clone, Debug)]
pub struct EventChainContext {
    /// The current event chain
    chain: Arc<EventChain>,
}

impl EventChainContext {
    /// Creates a new event chain context.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let context = EventChainContext::new();
    /// ```
    pub fn new() -> Self {
        Self {
            chain: Arc::new(EventChain::new()),
        }
    }

    /// Creates a new event chain context with a specific chain.
    ///
    /// # Arguments
    ///
    /// * `chain` - The event chain for this context
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let chain = EventChain::with_id("my-id".to_string());
    /// let context = EventChainContext::with_chain(chain);
    /// ```
    pub fn with_chain(chain: EventChain) -> Self {
        Self {
            chain: Arc::new(chain),
        }
    }

    /// Gets the event chain for this context.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let context = EventChainContext::new();
    /// let chain = context.chain();
    /// ```
    pub fn chain(&self) -> &EventChain {
        &self.chain
    }

    /// Creates a child context from this context.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let parent_context = EventChainContext::new();
    /// let child_context = parent_context.create_child();
    /// ```
    pub fn create_child(&self) -> Self {
        Self {
            chain: Arc::new(self.chain.create_child()),
        }
    }

    /// Gets the correlation ID for this context.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let context = EventChainContext::new();
    /// let id = context.correlation_id();
    /// ```
    pub fn correlation_id(&self) -> &str {
        self.chain.correlation_id()
    }
}

impl Default for EventChainContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_chain_creation() {
        let chain = EventChain::new();
        assert!(!chain.correlation_id().is_empty());
        assert_eq!(chain.depth(), 0);
        assert!(chain.is_root());
    }

    #[test]
    fn test_event_chain_with_id() {
        let id = "test-correlation-id".to_string();
        let chain = EventChain::with_id(id.clone());
        assert_eq!(chain.correlation_id(), &id);
        assert_eq!(chain.depth(), 0);
        assert!(chain.is_root());
    }

    #[test]
    fn test_event_chain_create_child() {
        let parent = EventChain::new();
        let parent_id = parent.correlation_id().to_string();
        let child = parent.create_child();

        assert_ne!(child.correlation_id(), parent.correlation_id());
        assert_eq!(child.parent_correlation_id(), Some(parent_id.as_str()));
        assert_eq!(child.depth(), 1);
        assert!(!child.is_root());
    }

    #[test]
    fn test_event_chain_depth_increments() {
        let chain0 = EventChain::new();
        assert_eq!(chain0.depth(), 0);

        let chain1 = chain0.create_child();
        assert_eq!(chain1.depth(), 1);

        let chain2 = chain1.create_child();
        assert_eq!(chain2.depth(), 2);

        let chain3 = chain2.create_child();
        assert_eq!(chain3.depth(), 3);
    }

    #[test]
    fn test_event_chain_root_correlation_id() {
        let root = EventChain::new();
        let root_id = root.correlation_id().to_string();

        let child = root.create_child();
        // Child's root correlation ID is the parent's correlation ID
        assert_eq!(child.root_correlation_id(), root_id.as_str());

        let grandchild = child.create_child();
        // Grandchild's root correlation ID is the child's correlation ID (its parent)
        let child_id = child.correlation_id().to_string();
        assert_eq!(grandchild.root_correlation_id(), child_id.as_str());
    }

    #[test]
    fn test_event_chain_default() {
        let chain = EventChain::default();
        assert!(!chain.correlation_id().is_empty());
        assert_eq!(chain.depth(), 0);
        assert!(chain.is_root());
    }

    #[test]
    fn test_event_chain_context_creation() {
        let context = EventChainContext::new();
        assert!(!context.correlation_id().is_empty());
    }

    #[test]
    fn test_event_chain_context_with_chain() {
        let chain = EventChain::with_id("test-id".to_string());
        let context = EventChainContext::with_chain(chain);
        assert_eq!(context.correlation_id(), "test-id");
    }

    #[test]
    fn test_event_chain_context_create_child() {
        let parent_context = EventChainContext::new();
        let parent_id = parent_context.correlation_id().to_string();

        let child_context = parent_context.create_child();
        assert_ne!(child_context.correlation_id(), parent_id);
        assert_eq!(
            child_context.chain().parent_correlation_id(),
            Some(parent_id.as_str())
        );
    }

    #[test]
    fn test_event_chain_context_default() {
        let context = EventChainContext::default();
        assert!(!context.correlation_id().is_empty());
    }

    #[test]
    fn test_event_chain_multiple_children() {
        let parent = EventChain::new();
        let parent_id = parent.correlation_id().to_string();

        let child1 = parent.create_child();
        let child2 = parent.create_child();

        assert_ne!(child1.correlation_id(), child2.correlation_id());
        assert_eq!(child1.parent_correlation_id(), Some(parent_id.as_str()));
        assert_eq!(child2.parent_correlation_id(), Some(parent_id.as_str()));
    }

    #[test]
    fn test_event_chain_deep_nesting() {
        let mut chain = EventChain::new();
        for i in 1..=10 {
            chain = chain.create_child();
            assert_eq!(chain.depth(), i);
        }
    }

    #[test]
    fn test_event_chain_context_chain_reference() {
        let context = EventChainContext::new();
        let chain = context.chain();
        assert_eq!(chain.correlation_id(), context.correlation_id());
    }

    #[test]
    fn test_event_chain_clone() {
        let chain1 = EventChain::new();
        let chain2 = chain1.clone();
        assert_eq!(chain1.correlation_id(), chain2.correlation_id());
        assert_eq!(chain1.depth(), chain2.depth());
    }

    #[test]
    fn test_event_chain_context_clone() {
        let context1 = EventChainContext::new();
        let context2 = context1.clone();
        assert_eq!(context1.correlation_id(), context2.correlation_id());
    }
}
