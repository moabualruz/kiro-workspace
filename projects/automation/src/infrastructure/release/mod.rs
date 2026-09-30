//! Release artifact preparation and management
//!
//! Provides components for creating release tags, generating release notes,
//! building platform-specific binaries, and verifying artifacts.
//!
//! Implements Requirements F32-1, F32-2, F32-3, F32-4
//!
//! # Overview
//!
//! The release module provides an automated pipeline for preparing releases:
//!
//! 1. **Tag Creation** ([`TagCreator`]): Creates semantic version tags (vX.Y.Z)
//! 2. **Release Notes** ([`NotesGenerator`]): Generates notes from commit history
//! 3. **Binary Building** ([`BinaryBuilder`]): Builds multi-platform binaries
//! 4. **Verification** ([`ArtifactVerifier`]): Verifies artifacts meet quality requirements
//! 5. **Orchestration** ([`ReleaseManager`]): Coordinates all operations
//!
//! # Quick Start
//!
//! ```no_run
//! use std::path::PathBuf;
//! use workspace_tools::infrastructure::release::ReleaseManager;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let manager = ReleaseManager::new(PathBuf::from("."))?;
//! manager.validate_preconditions()?;
//! let info = manager.run_full_pipeline()?;
//! println!("Release {} completed", info.version);
//! # Ok(())
//! # }
//! ```
//!
//! # Components
//!
//! - [`ReleaseManager`]: Main orchestrator for the release process
//! - [`TagCreator`]: Handles Git tag creation and verification
//! - [`NotesGenerator`]: Generates release notes from commit history
//! - [`BinaryBuilder`]: Builds platform-specific binaries
//! - [`ArtifactVerifier`]: Verifies artifacts meet quality requirements
//!
//! # Error Handling
//!
//! All operations return [`Result<T>`] which is an alias for `std::result::Result<T, ReleaseError>`.
//! See [`ReleaseError`] for detailed error types.
//!
//! # Examples
//!
//! ## Complete Release Pipeline
//!
//! ```no_run
//! use std::path::PathBuf;
//! use workspace_tools::infrastructure::release::ReleaseManager;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let manager = ReleaseManager::new(PathBuf::from("."))?;
//! let info = manager.run_full_pipeline()?;
//! println!("Release {} completed successfully", info.version);
//! # Ok(())
//! # }
//! ```
//!
//! ## Individual Operations
//!
//! ```no_run
//! use std::path::PathBuf;
//! use workspace_tools::infrastructure::release::ReleaseManager;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let manager = ReleaseManager::new(PathBuf::from("."))?;
//!
//! // Create tag
//! let tag = manager.create_release_tag()?;
//! println!("Created tag: {}", tag);
//!
//! // Generate notes
//! let notes = manager.generate_release_notes()?;
//! println!("Generated {} features", notes.categories.features.len());
//!
//! // Build binaries
//! let binaries = manager.prepare_binaries()?;
//! println!("Built {} binaries", binaries.len());
//!
//! // Verify artifacts
//! let report = manager.verify_artifacts()?;
//! println!("Verification: {}", if report.passed { "PASSED" } else { "FAILED" });
//! # Ok(())
//! # }
//! ```

pub mod artifact_verifier;
pub mod binary_builder;
pub mod error;
pub mod notes_generator;
pub mod release_manager;
pub mod tag_creator;

pub use artifact_verifier::{ArtifactVerifier, CheckStatus, VerificationCheck, VerificationReport};
pub use binary_builder::{Binary, BinaryBuilder, BuildTarget, ChecksumFile};
pub use error::{ReleaseError, Result};
pub use notes_generator::{Change, CommitCategories, NotesGenerator, ReleaseNotes};
pub use release_manager::{ReleaseInfo, ReleaseManager, ReleaseReport};
pub use tag_creator::TagCreator;

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{
        ArtifactVerifier, Binary, BinaryBuilder, BuildTarget, Change, CheckStatus, ChecksumFile,
        CommitCategories, NotesGenerator, ReleaseError, ReleaseInfo, ReleaseManager, ReleaseNotes,
        ReleaseReport, Result, TagCreator, VerificationCheck, VerificationReport,
    };
}
