//! Distribution pipeline orchestration
//!
//! Coordinates cross-platform binary builds, packaging, documentation generation,
//! and installation guide creation for release distribution.
//!
//! Implements Requirements M8-1, M8-2, M8-3, M8-4

pub mod error;
pub mod integration;
pub mod orchestrator;
pub mod validation;

pub use error::{DistributionError, Result};
pub use integration::DistributionWorkflow;
pub use orchestrator::{DistributionConfig, DistributionPipeline, DistributionReport};
pub use validation::{ExitCriteriaValidator, ValidationReport};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{
        DistributionConfig, DistributionError, DistributionPipeline, DistributionReport,
        DistributionWorkflow, ExitCriteriaValidator, Result, ValidationReport,
    };
}
