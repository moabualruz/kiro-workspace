//! External service adapter trait and implementations
//!
//! Provides abstractions for external service integrations.

/// Adapter error type
#[derive(Debug, Clone)]
pub enum AdapterError {
    /// Connection failed
    ConnectionFailed(String),
    /// Request failed
    RequestFailed(String),
    /// Response parsing failed
    ResponseParsingFailed(String),
    /// Timeout
    Timeout(String),
    /// Rate limited
    RateLimited(String),
    /// Other error
    Other(String),
}

impl std::fmt::Display for AdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AdapterError::ConnectionFailed(msg) => write!(f, "Connection failed: {}", msg),
            AdapterError::RequestFailed(msg) => write!(f, "Request failed: {}", msg),
            AdapterError::ResponseParsingFailed(msg) => {
                write!(f, "Response parsing failed: {}", msg)
            },
            AdapterError::Timeout(msg) => write!(f, "Timeout: {}", msg),
            AdapterError::RateLimited(msg) => write!(f, "Rate limited: {}", msg),
            AdapterError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for AdapterError {}

/// Result type for adapter operations
pub type AdapterResult<T> = Result<T, AdapterError>;

/// External service adapter trait
///
/// Defines the interface for external service integrations.
pub trait ExternalServiceAdapter: Send + Sync {
    /// Get the adapter name
    fn name(&self) -> &str;

    /// Check if the adapter is available
    fn is_available(&self) -> AdapterResult<bool>;

    /// Call an external service endpoint
    fn call(&self, endpoint: &str, payload: &str) -> AdapterResult<String>;

    /// Get retry policy
    fn get_retry_policy(&self) -> RetryPolicy {
        RetryPolicy::default()
    }
}

/// Retry policy for adapter calls
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    /// Maximum number of retries
    pub max_retries: usize,
    /// Initial backoff in milliseconds
    pub initial_backoff_ms: u64,
    /// Maximum backoff in milliseconds
    pub max_backoff_ms: u64,
    /// Backoff multiplier
    pub backoff_multiplier: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_backoff_ms: 100,
            max_backoff_ms: 10000,
            backoff_multiplier: 2.0,
        }
    }
}

/// In-memory adapter (for testing)
///
/// This is a reference implementation for testing purposes.
pub struct InMemoryAdapter {
    name: String,
    available: bool,
}

impl InMemoryAdapter {
    /// Create a new in-memory adapter
    pub fn new(name: String, available: bool) -> Self {
        Self { name, available }
    }
}

impl ExternalServiceAdapter for InMemoryAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_available(&self) -> AdapterResult<bool> {
        Ok(self.available)
    }

    fn call(&self, _endpoint: &str, payload: &str) -> AdapterResult<String> {
        if !self.available {
            return Err(AdapterError::ConnectionFailed(
                "Adapter not available".to_string(),
            ));
        }
        Ok(format!("Response to: {}", payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_memory_adapter() -> AdapterResult<()> {
        let adapter = InMemoryAdapter::new("test-adapter".to_string(), true);

        assert_eq!(adapter.name(), "test-adapter");
        assert!(adapter.is_available()?);

        let response = adapter.call("endpoint", "test-payload")?;
        assert_eq!(response, "Response to: test-payload");

        Ok(())
    }

    #[test]
    fn test_adapter_unavailable() {
        let adapter = InMemoryAdapter::new("test-adapter".to_string(), false);

        assert!(!adapter.is_available().unwrap());
        let result = adapter.call("endpoint", "test-payload");
        assert!(result.is_err());
    }

    #[test]
    fn test_retry_policy_default() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.max_retries, 3);
        assert_eq!(policy.initial_backoff_ms, 100);
    }
}
