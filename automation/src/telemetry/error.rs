// Telemetry error types

use thiserror::Error;

#[derive(Error, Debug)]
pub enum TelemetryError {
    #[error("Metrics collection error: {0}")]
    CollectionError(String),

    #[error("Metrics aggregation error: {0}")]
    AggregationError(String),

    #[error("Analytics reporting error: {0}")]
    ReportingError(String),

    #[error("Privacy protection error: {0}")]
    PrivacyError(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Invalid metric: {0}")]
    InvalidMetric(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type TelemetryResult<T> = Result<T, TelemetryError>;
