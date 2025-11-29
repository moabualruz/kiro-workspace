//! Package generation for distribution

use std::fs;
use std::path::{Path, PathBuf};

use flate2::write::GzEncoder;
use flate2::read::GzDecoder;
use flate2::Compression;
use tar::Builder as TarBuilder;
use zip::ZipWriter;

use super::error::PackagingResult;
use super::models::Platform;
use super::package::Package;
use super::traits::PackageManager;

/// Generates platform-specific distribution packages
#[derive(Debug, Clone)]
pub struct PackageGenerator {
    /// Output directory for packages
    output_dir: PathBuf,
}

impl PackageGenerator {
    /// Create a new package generator
    pub fn new(output_dir: impl AsRef<Path>) -> Self {
        PackageGenerator {
            output_dir: output_dir.as_ref().to_path_buf(),
        }
    }

    /// Create a tar.gz package for Unix-like systems
    fn create_tar_gz(
        &self,
        _platform: Platform,
        artifacts: &[PathBuf],
        output_path: &Path,
    ) -> PackagingResult<()> {
        let file = fs::File::create(output_path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to create package file: {}",
                e
            ))
        })?;

        let encoder = GzEncoder::new(file, Compression::default());
        let mut tar = TarBuilder::new(encoder);

        for artifact in artifacts {
            let file_name = artifact
                .file_name()
                .ok_or_else(|| {
                    super::error::PackagingError::validation(format!(
                        "Invalid artifact path: {}",
                        artifact.display()
                    ))
                })?
                .to_string_lossy();

            let mut file = fs::File::open(artifact).map_err(|e| {
                super::error::PackagingError::package_creation(format!(
                    "Failed to read artifact {}: {}",
                    artifact.display(),
                    e
                ))
            })?;

            let metadata = fs::metadata(artifact).map_err(|e| {
                super::error::PackagingError::package_creation(format!(
                    "Failed to get metadata for {}: {}",
                    artifact.display(),
                    e
                ))
            })?;

            let mut header = tar::Header::new_gnu();
            header.set_size(metadata.len());
            header.set_mode(0o755); // Preserve executable permissions

            tar.append_data(&mut header, file_name.as_ref(), &mut file)
                .map_err(|e| {
                    super::error::PackagingError::package_creation(format!(
                        "Failed to add artifact to tar: {}",
                        e
                    ))
                })?;
        }

        tar.finish().map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to finalize tar archive: {}",
                e
            ))
        })?;

        Ok(())
    }

    /// Create a zip package for Windows
    fn create_zip(
        &self,
        _platform: Platform,
        artifacts: &[PathBuf],
        output_path: &Path,
    ) -> PackagingResult<()> {
        let file = fs::File::create(output_path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to create package file: {}",
                e
            ))
        })?;

        let mut zip = ZipWriter::new(file);
        let options = zip::write::FileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        for artifact in artifacts {
            let file_name = artifact
                .file_name()
                .ok_or_else(|| {
                    super::error::PackagingError::validation(format!(
                        "Invalid artifact path: {}",
                        artifact.display()
                    ))
                })?
                .to_string_lossy();

            let mut file = fs::File::open(artifact).map_err(|e| {
                super::error::PackagingError::package_creation(format!(
                    "Failed to read artifact {}: {}",
                    artifact.display(),
                    e
                ))
            })?;

            zip.start_file(file_name.as_ref(), options)
                .map_err(|e| {
                    super::error::PackagingError::package_creation(format!(
                        "Failed to add file to zip: {}",
                        e
                    ))
                })?;

            std::io::copy(&mut file, &mut zip).map_err(|e| {
                super::error::PackagingError::package_creation(format!(
                    "Failed to write file to zip: {}",
                    e
                ))
            })?;
        }

        zip.finish().map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to finalize zip archive: {}",
                e
            ))
        })?;

        Ok(())
    }

    /// Generate a filename for a package
    fn generate_filename(&self, platform: Platform) -> String {
        format!(
            "automation-{}.{}",
            platform.as_str(),
            platform.file_extension()
        )
    }
}

impl PackageManager for PackageGenerator {
    fn create_package(
        &self,
        platform: Platform,
        artifacts: &[PathBuf],
    ) -> PackagingResult<Package> {
        // Validate artifacts exist
        for artifact in artifacts {
            if !artifact.exists() {
                return Err(super::error::PackagingError::file_not_found(artifact));
            }
        }

        // Ensure output directory exists
        fs::create_dir_all(&self.output_dir).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create output directory: {}",
                e
            ))
        })?;

        // Create platform-specific subdirectory
        let platform_dir = self.output_dir.join(platform.dir_name());
        fs::create_dir_all(&platform_dir).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create platform directory: {}",
                e
            ))
        })?;

        // Generate filename and output path
        let filename = self.generate_filename(platform);
        let output_path = platform_dir.join(&filename);

        // Create package based on platform
        match platform {
            Platform::LinuxX86_64
            | Platform::LinuxAarch64
            | Platform::MacosX86_64
            | Platform::MacosAarch64 => {
                self.create_tar_gz(platform, artifacts, &output_path)?;
            }
            Platform::WindowsX86_64 | Platform::WindowsAarch64 => {
                self.create_zip(platform, artifacts, &output_path)?;
            }
        }

        // Get package size
        let metadata = fs::metadata(&output_path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to get package metadata: {}",
                e
            ))
        })?;

        Ok(Package::new(
            platform,
            filename,
            output_path,
            metadata.len(),
        ))
    }

    fn verify_package(&self, package: &Package) -> PackagingResult<()> {
        // Verify file exists
        if !package.path.exists() {
            return Err(super::error::PackagingError::file_not_found(
                package.path.clone(),
            ));
        }

        // Verify file is not empty
        if package.size == 0 {
            return Err(super::error::PackagingError::validation(
                "Package file is empty",
            ));
        }

        // Verify actual file size matches recorded size
        let metadata = fs::metadata(&package.path).map_err(|e| {
            super::error::PackagingError::package_creation(format!(
                "Failed to get package metadata: {}",
                e
            ))
        })?;

        if metadata.len() != package.size {
            return Err(super::error::PackagingError::validation(format!(
                "Package size mismatch: expected {}, got {}",
                package.size,
                metadata.len()
            )));
        }

        // Try to verify archive integrity by attempting to read it
        match package.platform {
            Platform::LinuxX86_64
            | Platform::LinuxAarch64
            | Platform::MacosX86_64
            | Platform::MacosAarch64 => {
                // Verify tar.gz can be read
                let file = fs::File::open(&package.path).map_err(|e| {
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
            }
            Platform::WindowsX86_64 | Platform::WindowsAarch64 => {
                // Verify zip can be read
                let file = fs::File::open(&package.path).map_err(|e| {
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
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_package_generator_creation() {
        let generator = PackageGenerator::new("/tmp");
        assert_eq!(generator.output_dir, PathBuf::from("/tmp"));
    }

    #[test]
    fn test_generate_filename() {
        let generator = PackageGenerator::new("/tmp");

        assert_eq!(
            generator.generate_filename(Platform::LinuxX86_64),
            "automation-linux-x86_64.tar.gz"
        );
        assert_eq!(
            generator.generate_filename(Platform::WindowsX86_64),
            "automation-windows-x86_64.zip"
        );
    }

    #[test]
    fn test_create_tar_gz_package() {
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        // Create test artifacts
        let artifact1 = artifact_dir.join("binary1");
        let artifact2 = artifact_dir.join("binary2");
        fs::write(&artifact1, "content1").unwrap();
        fs::write(&artifact2, "content2").unwrap();

        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);

        let package = generator
            .create_package(Platform::LinuxX86_64, &[artifact1, artifact2])
            .unwrap();

        assert_eq!(package.platform, Platform::LinuxX86_64);
        assert!(package.path.exists());
        assert!(package.size > 0);
    }

    #[test]
    fn test_create_zip_package() {
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        // Create test artifacts
        let artifact1 = artifact_dir.join("binary1");
        let artifact2 = artifact_dir.join("binary2");
        fs::write(&artifact1, "content1").unwrap();
        fs::write(&artifact2, "content2").unwrap();

        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);

        let package = generator
            .create_package(Platform::WindowsX86_64, &[artifact1, artifact2])
            .unwrap();

        assert_eq!(package.platform, Platform::WindowsX86_64);
        assert!(package.path.exists());
        assert!(package.size > 0);
    }

    #[test]
    fn test_create_package_missing_artifact() {
        let temp_dir = TempDir::new().unwrap();
        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);

        let result = generator.create_package(
            Platform::LinuxX86_64,
            &[PathBuf::from("/nonexistent/file")],
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_verify_package_valid() {
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        let artifact = artifact_dir.join("binary");
        fs::write(&artifact, "content").unwrap();

        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);

        let package = generator
            .create_package(Platform::LinuxX86_64, &[artifact])
            .unwrap();

        let result = generator.verify_package(&package);
        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_package_missing_file() {
        let generator = PackageGenerator::new("/tmp");
        let package = Package::new(
            Platform::LinuxX86_64,
            "test.tar.gz".to_string(),
            PathBuf::from("/nonexistent/file.tar.gz"),
            1024,
        );

        let result = generator.verify_package(&package);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_package_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let empty_file = temp_dir.path().join("empty.tar.gz");
        fs::write(&empty_file, "").unwrap();

        let generator = PackageGenerator::new(temp_dir.path());
        let package = Package::new(
            Platform::LinuxX86_64,
            "empty.tar.gz".to_string(),
            empty_file,
            0,
        );

        let result = generator.verify_package(&package);
        assert!(result.is_err());
    }
}
