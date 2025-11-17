// Telemetry and analytics system for workspace operations
// Provides metrics collection, aggregation, and reporting

pub mod collector;
pub mod metrics;
pub mod aggregator;
pub mod reporter;
pub mod privacy;
pub mod error;

pub use collector::MetricsCollector;
pub use metrics::{Metric, MetricType, MetricValue};
pub use aggregator::MetricsAggregator;
pub use reporter::AnalyticsReporter;
pub use privacy::PrivacyProtector;
pub use error::{TelemetryError, TelemetryResult};

pub mod prelude {
    pub use crate::telemetry::{
        MetricsCollector, Metric, MetricType, MetricValue,
        MetricsAggregator, AnalyticsReporter, PrivacyProtector,
        TelemetryError, TelemetryResult,
    };
}
