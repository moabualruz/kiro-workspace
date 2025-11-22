// Telemetry and analytics system for workspace operations
// Provides metrics collection, aggregation, and reporting

pub mod aggregator;
pub mod collector;
pub mod error;
pub mod metrics;
pub mod privacy;
pub mod reporter;

pub use aggregator::MetricsAggregator;
pub use collector::MetricsCollector;
pub use error::{TelemetryError, TelemetryResult};
pub use metrics::{Metric, MetricType, MetricValue};
pub use privacy::PrivacyProtector;
pub use reporter::AnalyticsReporter;

pub mod prelude {
    pub use crate::infrastructure::telemetry::{
        AnalyticsReporter, Metric, MetricType, MetricValue, MetricsAggregator, MetricsCollector,
        PrivacyProtector, TelemetryError, TelemetryResult,
    };
}

