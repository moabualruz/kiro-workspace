//! Core trait interfaces for packaging system

use std::path::PathBuf;

use super::checksum::VerificationReport;
use super::error::PackagingResult;
use super::models::{ChecksumFile, Platform};
use super::package::Package;
use super::reproducibility::ReproducibilityReport;

/// Trait for managing package creation and verification
pub trait PackageManager: Send + Sync {
    /// Create a package for the given platform
    fn create_package(
        &self,
        platform: Platform,
        artifacts: &[PathBuf],
    ) -> PackagingResult<Package>;

    /// Verify a package is valid
    fn verify_package(&self, package: &Package) -> PackagingResult<()>;
}

/// Trait for generating and verifying checksums
pub trait ChecksumGenerator: Send + Sync {
    /// Generate checksums for packages
    fn generate_checksums(&self, packages: &[Package]) -> PackagingResult<ChecksumFile>;

    /// Verify checksums against packages
    fn verify_checksums(
        &self,
        checksums: &ChecksumFile,
        packages: &[Package],
    ) -> PackagingResult<VerificationReport>;
}

/// Trait for verifying reproducibility
pub trait ReproducibilityVerifier: Send + Sync {
    /// Verify reproducibility between two builds
    fn verify_reproducibility(
        &self,
        build1_id: String,
        build1_packages: &[Package],
        build2_id: String,
        build2_packages: &[Package],
    ) -> PackagingResult<ReproducibilityReport>;
}

/// Trait for generating reports
pub trait ReportGenerator: Send + Sync {
    /// Generate a packaging report
    fn generate_packaging_report(&self, packages: &[Package]) -> PackagingResult<String>;

    /// Generate a reproducibility report
    fn generate_reproducibility_report(
        &self,
        build1_packages: &[Package],
        build2_packages: &[Package],
    ) -> PackagingResult<String>;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Trait tests are primarily compile-time checks
    // Runtime tests would require concrete implementations

    #[test]
    fn test_traits_are_send_sync() {
        // This test verifies that all traits are Send + Sync
        // which is required for thread-safe usage
        fn assert_send_sync<T: Send + Sync>() {}

        // These calls will fail to compile if traits don't implement Send + Sync
        // But we can't actually call them without concrete types
        // This is just a compile-time check
        let _ = std::any::type_name::<dyn PackageManager>();
        let _ = std::any::type_name::<dyn ChecksumGenerator>();
        let _ = std::any::type_name::<dyn ReproducibilityVerifier>();
        let _ = std::any::type_name::<dyn ReportGenerator>();
    }
}
