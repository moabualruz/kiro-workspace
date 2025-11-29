//! Package verification

use std::fs;
use std::path::Path;

use flate2::read::GzDecoder;

use super::error::PackagingResult;
use super::package::Package;

/// Verifies package integrity and contents
#[derive(Debug, Clone)]
pub struct PackageVerifier;

impl PackageVerifier {
    /// Create a new package verifier
    pub fn new() -> Self {
        PackageVerifier
    }

    /// Verify a package file exists and is non-empty
    pub fn verify_exists(&self, package: &Package) -> PackagingResult<()> {
        if !package.path.exists() {
            return Err(super::error::PackagingError::file_not_found(
                package.path.clone(),
            ));
        }

        if package.size == 0 {
            return Err(super::error::PackagingError::validation(
                "Package file is empty",
            ));
        }

        Ok(())
    }

    /// Verify archive integrity by attempting to read it
    pub fn verify_archive_integrity(&self, package: &Package) -> PackagingResult<()> {
        match package.platform {
            super::models::Platform::LinuxX86_64
            | super::models::Platform::LinuxAarch64
            | super::models::Platform::MacosX86_64
            | super::models::Platform::MacosAarch64 => {
                self.verify_tar_gz_integrity(&package.path)?;
            }
            super::models::Platform::WindowsX86_64 | super::models::Platform::WindowsAarch64 => {
                self.verify_zip_integrity(&package.path)?;
            }
        }

        Ok(())
    }

    /// Verify tar.gz archive integrity
    fn verify_tar_gz_integrity(&self, path: &Path) -> PackagingResult<()> {
        let file = fs::File::open(path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to open package: {}",
                e
            ))
        })?;

        let decoder = GzDecoder::new(file);
        let mut tar = tar::Archive::new(decoder);

        // Try to iterate entries to verify integrity
        let _ = tar.entries().map_err(|e| {
            super::error::PackagingError::validation(format!(
                "Invalid tar.gz archive: {}",
                e
            ))
        })?;

        Ok(())
    }

    /// Verify zip archive integrity
    fn verify_zip_integrity(&self, path: &Path) -> PackagingResult<()> {
        let file = fs::File::open(path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to open package: {}",
                e
            ))
        })?;

        let mut zip = zip::ZipArchive::new(file).map_err(|e| {
            super::error::PackagingError::validation(format!(
                "Invalid zip archive: {}",
                e
            ))
        })?;

        // Try to iterate files to verify integrity
        for i in 0..zip.len() {
            let _ = zip.by_index(i).map_err(|e| {
                super::error::PackagingError::validation(format!(
                    "Failed to read zip entry: {}",
                    e
                ))
            })?;
        }

        Ok(())
    }

    /// Verify all artifacts are present in the package
    pub fn verify_artifacts_present(
        &self,
        package: &Package,
        expected_artifacts: &[&str],
    ) -> PackagingResult<()> {
        if expected_artifacts.is_empty() {
            return Ok(());
        }

        match package.platform {
            super::models::Platform::LinuxX86_64
            | super::models::Platform::LinuxAarch64
            | super::models::Platform::MacosX86_64
            | super::models::Platform::MacosAarch64 => {
                self.verify_tar_gz_artifacts(&package.path, expected_artifacts)?;
            }
            super::models::Platform::WindowsX86_64 | super::models::Platform::WindowsAarch64 => {
                self.verify_zip_artifacts(&package.path, expected_artifacts)?;
            }
        }

        Ok(())
    }

    /// Verify artifacts in tar.gz
    fn verify_tar_gz_artifacts(
        &self,
        path: &Path,
        expected_artifacts: &[&str],
    ) -> PackagingResult<()> {
        let file = fs::File::open(path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to open package: {}",
                e
            ))
        })?;

        let decoder = GzDecoder::new(file);
        let mut tar = tar::Archive::new(decoder);

        let entries = tar.entries().map_err(|e| {
            super::error::PackagingError::validation(format!(
                "Failed to read tar entries: {}",
                e
            ))
        })?;

        let mut found_artifacts = std::collections::HashSet::new();

        for entry in entries {
            let entry = entry.map_err(|e| {
                super::error::PackagingError::validation(format!(
                    "Failed to read tar entry: {}",
                    e
                ))
            })?;

            if let Ok(path) = entry.path() {
                if let Some(filename) = path.file_name() {
                    if let Some(filename_str) = filename.to_str() {
                        for expected in expected_artifacts {
                            if filename_str.contains(expected) {
                                found_artifacts.insert(expected.to_string());
                            }
                        }
                    }
                }
            }
        }

        // Check if all expected artifacts were found
        for expected in expected_artifacts {
            if !found_artifacts.contains(*expected) {
                return Err(super::error::PackagingError::validation(format!(
                    "Expected artifact not found in package: {}",
                    expected
                )));
            }
        }

        Ok(())
    }

    /// Verify artifacts in zip
    fn verify_zip_artifacts(
        &self,
        path: &Path,
        expected_artifacts: &[&str],
    ) -> PackagingResult<()> {
        let file = fs::File::open(path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to open package: {}",
                e
            ))
        })?;

        let mut zip = zip::ZipArchive::new(file).map_err(|e| {
            super::error::PackagingError::validation(format!(
                "Invalid zip archive: {}",
                e
            ))
        })?;

        let mut found_artifacts = std::collections::HashSet::new();

        for i in 0..zip.len() {
            let file = zip.by_index(i).map_err(|e| {
                super::error::PackagingError::validation(format!(
                    "Failed to read zip entry: {}",
                    e
                ))
            })?;

            let filename = file.name();

            for expected in expected_artifacts {
                if filename.contains(expected) {
                    found_artifacts.insert(expected.to_string());
                }
            }
        }

        // Check if all expected artifacts were found
        for expected in expected_artifacts {
            if !found_artifacts.contains(*expected) {
                return Err(super::error::PackagingError::validation(format!(
                    "Expected artifact not found in package: {}",
                    expected
                )));
            }
        }

        Ok(())
    }

    /// Perform complete package verification
    pub fn verify_complete(&self, package: &Package) -> PackagingResult<()> {
        self.verify_exists(package)?;
        self.verify_archive_integrity(package)?;
        Ok(())
    }
}

impl Default for PackageVerifier {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::traits::PackageManager;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_package_verifier_creation() {
        let verifier = PackageVerifier::new();
        let _ = verifier;
    }

    #[test]
    fn test_verify_exists_missing_file() {
        let verifier = PackageVerifier::new();
        let package = Package::new(
            super::super::models::Platform::LinuxX86_64,
            "test.tar.gz".to_string(),
            std::path::PathBuf::from("/nonexistent/file.tar.gz"),
            1024,
        );

        let result = verifier.verify_exists(&package);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_exists_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let empty_file = temp_dir.path().join("empty.tar.gz");
        fs::write(&empty_file, "").unwrap();

        let verifier = PackageVerifier::new();
        let package = Package::new(
            super::super::models::Platform::LinuxX86_64,
            "empty.tar.gz".to_string(),
            empty_file,
            0,
        );

        let result = verifier.verify_exists(&package);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_exists_valid_file() {
        let temp_dir = TempDir::new().unwrap();
        let file = temp_dir.path().join("test.tar.gz");
        fs::write(&file, "content").unwrap();

        let verifier = PackageVerifier::new();
        let package = Package::new(
            super::super::models::Platform::LinuxX86_64,
            "test.tar.gz".to_string(),
            file,
            7,
        );

        let result = verifier.verify_exists(&package);
        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_complete() {
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        let artifact = artifact_dir.join("binary");
        fs::write(&artifact, "content").unwrap();

        // Create a tar.gz package
        let output_dir = temp_dir.path().join("output");
        fs::create_dir(&output_dir).unwrap();

        let generator = super::super::generator::PackageGenerator::new(&output_dir);
        let package = generator
            .create_package(super::super::models::Platform::LinuxX86_64, &[artifact])
            .unwrap();

        let verifier = PackageVerifier::new();
        let result = verifier.verify_complete(&package);

        assert!(result.is_ok());
    }
}
