//! Distribution pipeline orchestration
//!
//! Coordinates cross-platform binary builds, packaging, documentation generation,
//! and installation guide creation for release distribution.
//!
//! Implements Requirements M8-1, M8-2, M8-3, M8-4

pub mod orchestrator;
pub mod error;
pub mod integration;
pub mod validation;

pub use orchestrator::{DistributionPipeline, DistributionConfig, DistributionReport};
pub use error::{DistributionError, Result};
pub use integration::DistributionWorkflow;
pub use validation::{ValidationReport, ExitCriteriaValidator};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{
        DistributionPipeline, DistributionConfig, DistributionReport, DistributionError,
        DistributionWorkflow, ValidationReport, ExitCriteriaValidator, Result,
    };
}
