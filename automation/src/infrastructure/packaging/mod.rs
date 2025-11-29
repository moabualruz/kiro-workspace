//! Distribution packaging system
//!
//! This module provides functionality for creating platform-specific distribution packages,
//! generating integrity checksums, and verifying build reproducibility.
//!
//! # Architecture
//!
//! The packaging system is organized into the following submodules:
//! - `directory`: Distribution directory management and initialization
//! - `package`: Package types and generation
//! - `checksum`: Checksum generation and verification
//! - `reproducibility`: Reproducibility verification
//! - `error`: Error types for packaging operations
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::packaging::prelude::*;
//!
//! // Initialize distribution directory
//! let dir_manager = DirectoryManager::new("dist")?;
//! dir_manager.initialize()?;
//!
//! // Generate packages
//! let package_manager = PackageGenerator::new();
//! let packages = package_manager.create_packages(&artifacts)?;
//!
//! // Generate checksums
//! let checksum_gen = ChecksumGenerator::new();
//! let checksums = checksum_gen.generate_checksums(&packages)?;
//! ```

pub mod artifact;
pub mod checksum;
pub mod directory;
pub mod error;
pub mod generator;
pub mod metadata;
pub mod models;
pub mod package;
pub mod reproducibility;
pub mod tests;
pub mod traits;
pub mod verification;

// Re-export commonly used types
pub use artifact::ArtifactCollector;
pub use directory::DirectoryManager;
pub use error::{PackagingError, PackagingResult};
pub use generator::PackageGenerator;
pub use metadata::{MetadataManager, PackageMetadata};
pub use models::{ChecksumEntry, ChecksumFile, Platform};
pub use package::Package;
pub use reproducibility::ReproducibilityReport;
pub use traits::{
    ChecksumGenerator, PackageManager, ReportGenerator, ReproducibilityVerifier,
};
pub use verification::PackageVerifier;

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{
        artifact::ArtifactCollector,
        directory::DirectoryManager,
        error::{PackagingError, PackagingResult},
        generator::PackageGenerator,
        metadata::{MetadataManager, PackageMetadata},
        models::{ChecksumEntry, ChecksumFile, Platform},
        package::Package,
        reproducibility::ReproducibilityReport,
        traits::{ChecksumGenerator, PackageManager, ReportGenerator, ReproducibilityVerifier},
        verification::PackageVerifier,
    };
}
