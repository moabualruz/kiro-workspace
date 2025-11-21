//! Storage Failure Recovery with Retry Logic and Fallback Options

use crate::document_management::{DocumentError, DocumentResult};
use std::time::Duration;

/// Retry strategy configuration
#[derive(Debug, Clone)]
pub struct RetryStrategy {
    /// Maximum number of retry attempts
    pub max_attempts: u32,
    /// Initial backoff duration in milliseconds
    pub initial_backoff_ms: u64,
    /// Maximum backoff duration in milliseconds
    pub max_backoff_ms: u64,
    /// Backoff multiplier for exponential backoff
    pub backoff_multiplier: f64,
}

impl RetryStrategy {
    /// Create new retry strategy with defaults
    pub fn new() -> Self {
        RetryStrategy {
            max_attempts: 3,
            initial_backoff_ms: 100,
            max_backoff_ms: 10000,
            backoff_multiplier: 2.0,
        }
    }

    /// Set maximum attempts
    pub fn with_max_attempts(mut self, attempts: u32) -> Self {
        self.max_attempts = attempts;
        self
    }

    /// Set initial backoff
    pub fn with_initial_backoff(mut self, ms: u64) -> Self {
        self.initial_backoff_ms = ms;
        self
    }

    /// Set maximum backoff
    pub fn with_max_backoff(mut self, ms: u64) -> Self {
        self.max_backoff_ms = ms;
        self
    }

    /// Calculate backoff duration for attempt
    pub fn calculate_backoff(&self, attempt: u32) -> Duration {
        let backoff_ms = (self.initial_backoff_ms as f64
            * self.backoff_multiplier.powi(attempt as i32)) as u64;
        let backoff_ms = backoff_ms.min(self.max_backoff_ms);
        Duration::from_millis(backoff_ms)
    }
}

impl Default for RetryStrategy {
    fn default() -> Self {
        Self::new()
    }
}

/// Storage failure information
#[derive(Debug, Clone)]
pub struct StorageFailure {
    /// Failure ID
    pub failure_id: String,
    /// Document ID
    pub document_id: String,
    /// Failure reason
    pub reason: String,
    /// Failure timestamp
    pub timestamp: std::time::Instant,
    /// Number of retry attempts
    pub retry_attempts: u32,
    /// Last error message
    pub last_error: String,
}

impl StorageFailure {
    /// Create new storage failure
    pub fn new(document_id: impl Into<String>, reason: impl Into<String>) -> Self {
        StorageFailure {
            failure_id: uuid::Uuid::new_v4().to_string(),
            document_id: document_id.into(),
            reason: reason.into(),
            timestamp: std::time::Instant::now(),
            retry_attempts: 0,
            last_error: String::new(),
        }
    }

    /// Increment retry attempts
    pub fn increment_attempts(&mut self) {
        self.retry_attempts += 1;
    }

    /// Set last error
    pub fn set_last_error(&mut self, error: impl Into<String>) {
        self.last_error = error.into();
    }
}

/// Fallback storage option
#[derive(Debug, Clone)]
pub enum FallbackStorage {
    /// Memory-based fallback
    Memory,
    /// Temporary file-based fallback
    Temporary,
    /// Cloud-based fallback
    Cloud(String),
}

impl FallbackStorage {
    /// Get fallback storage name
    pub fn name(&self) -> &str {
        match self {
            FallbackStorage::Memory => "memory",
            FallbackStorage::Temporary => "temporary",
            FallbackStorage::Cloud(name) => name,
        }
    }
}

/// Storage failure recovery handler
pub struct FailureRecoveryHandler {
    /// Retry strategy
    retry_strategy: RetryStrategy,
    /// Active failures (failure_id -> failure)
    failures: std::sync::Arc<tokio::sync::Mutex<std::collections::HashMap<String, StorageFailure>>>,
    /// Fallback storages
    fallback_storages: Vec<FallbackStorage>,
}

impl FailureRecoveryHandler {
    /// Create new failure recovery handler
    pub fn new() -> Self {
        FailureRecoveryHandler {
            retry_strategy: RetryStrategy::new(),
            failures: std::sync::Arc::new(tokio::sync::Mutex::new(
                std::collections::HashMap::new(),
            )),
            fallback_storages: vec![FallbackStorage::Memory, FallbackStorage::Temporary],
        }
    }

    /// Set retry strategy
    pub fn with_retry_strategy(mut self, strategy: RetryStrategy) -> Self {
        self.retry_strategy = strategy;
        self
    }

    /// Add fallback storage
    pub fn add_fallback_storage(mut self, storage: FallbackStorage) -> Self {
        self.fallback_storages.push(storage);
        self
    }

    /// Record storage failure
    pub async fn record_failure(
        &self,
        document_id: impl Into<String>,
        reason: impl Into<String>,
    ) -> DocumentResult<StorageFailure> {
        let failure = StorageFailure::new(document_id, reason);
        let failure_id = failure.failure_id.clone();

        let mut failures = self.failures.lock().await;
        failures.insert(failure_id, failure.clone());

        Ok(failure)
    }

    /// Get failure information
    pub async fn get_failure(&self, failure_id: &str) -> DocumentResult<StorageFailure> {
        let failures = self.failures.lock().await;
        failures
            .get(failure_id)
            .cloned()
            .ok_or_else(|| DocumentError::validation_error(format!("Failure not found: {}", failure_id)))
    }

    /// Update failure with retry attempt
    pub async fn record_retry_attempt(
        &self,
        failure_id: &str,
        error: impl Into<String>,
    ) -> DocumentResult<()> {
        let mut failures = self.failures.lock().await;
        let failure = failures
            .get_mut(failure_id)
            .ok_or_else(|| DocumentError::validation_error(format!("Failure not found: {}", failure_id)))?;

        failure.increment_attempts();
        failure.set_last_error(error);

        Ok(())
    }

    /// Check if should retry
    pub fn should_retry(&self, failure: &StorageFailure) -> bool {
        failure.retry_attempts < self.retry_strategy.max_attempts
    }

    /// Get next retry backoff
    pub fn get_next_backoff(&self, failure: &StorageFailure) -> Duration {
        self.retry_strategy.calculate_backoff(failure.retry_attempts)
    }

    /// Get available fallback storages
    pub fn get_fallback_storages(&self) -> &[FallbackStorage] {
        &self.fallback_storages
    }

    /// Mark failure as recovered
    pub async fn mark_recovered(&self, failure_id: &str) -> DocumentResult<()> {
        let mut failures = self.failures.lock().await;
        failures.remove(failure_id);
        Ok(())
    }

    /// Get all active failures
    pub async fn get_active_failures(&self) -> Vec<StorageFailure> {
        let failures = self.failures.lock().await;
        failures.values().cloned().collect()
    }

    /// Clean up old failures
    pub async fn cleanup_old_failures(&self, max_age_seconds: u64) {
        let mut failures = self.failures.lock().await;
        let cutoff = std::time::Instant::now() - Duration::from_secs(max_age_seconds);
        failures.retain(|_, failure| failure.timestamp > cutoff);
    }
}

impl Default for FailureRecoveryHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Retry executor for operations
pub struct RetryExecutor {
    retry_strategy: RetryStrategy,
}

impl RetryExecutor {
    /// Create new retry executor
    pub fn new(retry_strategy: RetryStrategy) -> Self {
        RetryExecutor { retry_strategy }
    }

    /// Execute operation with retries
    pub async fn execute_with_retry<F, Fut, T>(&self, operation: F) -> DocumentResult<T>
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = DocumentResult<T>>,
    {
        let mut attempt = 0;

        loop {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    attempt += 1;

                    if attempt >= self.retry_strategy.max_attempts {
                        return Err(e);
                    }

                    let backoff = self.retry_strategy.calculate_backoff(attempt - 1);
                    tokio::time::sleep(backoff).await;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_strategy() {
        let strategy = RetryStrategy::new();
        assert_eq!(strategy.max_attempts, 3);

        let backoff1 = strategy.calculate_backoff(0);
        let backoff2 = strategy.calculate_backoff(1);

        assert!(backoff2 > backoff1);
    }

    #[test]
    fn test_storage_failure() {
        let mut failure = StorageFailure::new("doc-1", "Connection timeout");
        assert_eq!(failure.retry_attempts, 0);

        failure.increment_attempts();
        assert_eq!(failure.retry_attempts, 1);

        failure.set_last_error("Still failing");
        assert_eq!(failure.last_error, "Still failing");
    }

    #[tokio::test]
    async fn test_failure_recovery_handler() {
        let handler = FailureRecoveryHandler::new();

        let failure = handler
            .record_failure("doc-1", "Connection error")
            .await
            .unwrap();

        assert!(handler.should_retry(&failure));

        handler
            .record_retry_attempt(&failure.failure_id, "Still failing")
            .await
            .unwrap();

        let updated_failure = handler.get_failure(&failure.failure_id).await.unwrap();
        assert_eq!(updated_failure.retry_attempts, 1);
    }

    #[tokio::test]
    async fn test_fallback_storages() {
        let handler = FailureRecoveryHandler::new()
            .add_fallback_storage(FallbackStorage::Cloud("s3".to_string()));

        let storages = handler.get_fallback_storages();
        assert!(storages.len() >= 2);
    }

    #[tokio::test]
    async fn test_retry_executor() {
        let strategy = RetryStrategy::new().with_max_attempts(3);
        let executor = RetryExecutor::new(strategy);

        let mut attempts = 0;
        let result = executor
            .execute_with_retry(|| async {
                attempts += 1;
                if attempts < 3 {
                    Err(DocumentError::storage_error("Temporary failure"))
                } else {
                    Ok("success")
                }
            })
            .await;

        assert!(result.is_ok());
        assert_eq!(attempts, 3);
    }
}
