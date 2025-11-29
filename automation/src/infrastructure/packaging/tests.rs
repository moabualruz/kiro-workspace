//! Unit tests for packaging module structure

#[cfg(test)]
mod module_structure_tests {
    use crate::infrastructure::packaging::prelude::*;

    #[test]
    fn test_module_imports() {
        // Test that all public types can be imported from prelude
        let _dir_manager: DirectoryManager;
        let _error: PackagingError;
        let _result: PackagingResult<()>;
        let _platform: Platform;
        let _package: Package;
        let _checksum_entry: ChecksumEntry;
        let _checksum_file: ChecksumFile;
        let _report: ReproducibilityReport;
    }

    #[test]
    fn test_error_type_construction() {
        let err = PackagingError::directory("test");
        assert!(matches!(err, PackagingError::DirectoryError(_)));

        let err = PackagingError::package_creation("test");
        assert!(matches!(err, PackagingError::PackageCreationError(_)));

        let err = PackagingError::checksum("test");
        assert!(matches!(err, PackagingError::ChecksumError(_)));

        let err = PackagingError::reproducibility("test");
        assert!(matches!(err, PackagingError::ReproducibilityError(_)));

        let err = PackagingError::validation("test");
        assert!(matches!(err, PackagingError::ValidationError(_)));

        let err = PackagingError::serialization("test");
        assert!(matches!(err, PackagingError::SerializationError(_)));

        let err = PackagingError::invalid_platform("test");
        assert!(matches!(err, PackagingError::InvalidPlatform(_)));

        let err = PackagingError::missing_field("test");
        assert!(matches!(err, PackagingError::MissingField(_)));

        let err = PackagingError::invalid_configuration("test");
        assert!(matches!(err, PackagingError::InvalidConfiguration(_)));
    }

    #[test]
    fn test_data_model_serialization() {
        use serde_json;

        // Test Platform serialization
        let platform = Platform::LinuxX86_64;
        let json = serde_json::to_string(&platform).unwrap();
        let deserialized: Platform = serde_json::from_str(&json).unwrap();
        assert_eq!(platform, deserialized);

        // Test ChecksumEntry serialization
        let entry = ChecksumEntry::new("abc123".to_string(), "file.tar.gz".to_string());
        let json = serde_json::to_string(&entry).unwrap();
        let deserialized: ChecksumEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(entry, deserialized);

        // Test ChecksumFile serialization
        let entries = vec![
            ChecksumEntry::new("hash1".to_string(), "file1.tar.gz".to_string()),
            ChecksumEntry::new("hash2".to_string(), "file2.tar.gz".to_string()),
        ];
        let checksum_file = ChecksumFile::new(entries);
        let json = serde_json::to_string(&checksum_file).unwrap();
        let deserialized: ChecksumFile = serde_json::from_str(&json).unwrap();
        assert_eq!(checksum_file.entries.len(), deserialized.entries.len());
    }

    #[test]
    fn test_package_creation() {
        use std::path::PathBuf;

        let pkg = Package::new(
            Platform::LinuxX86_64,
            "automation-x86_64-linux.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-x86_64-linux.tar.gz"),
            1024,
        );

        assert_eq!(pkg.platform, Platform::LinuxX86_64);
        assert_eq!(pkg.filename, "automation-x86_64-linux.tar.gz");
        assert_eq!(pkg.size, 1024);
        assert_eq!(pkg.checksum, None);
    }

    #[test]
    fn test_package_with_checksum() {
        use std::path::PathBuf;

        let pkg = Package::new(
            Platform::LinuxX86_64,
            "automation-x86_64-linux.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-x86_64-linux.tar.gz"),
            1024,
        )
        .with_checksum("abc123".to_string());

        assert_eq!(pkg.checksum, Some("abc123".to_string()));
    }

    #[test]
    fn test_checksum_entry_parsing() {
        let line = "abc123  file.tar.gz";
        let entry = ChecksumEntry::from_checksum_line(line).unwrap();

        assert_eq!(entry.hash, "abc123");
        assert_eq!(entry.filename, "file.tar.gz");
        assert_eq!(entry.algorithm, "SHA256");
    }

    #[test]
    fn test_checksum_file_parsing() {
        let content = "hash1  file1.tar.gz\nhash2  file2.tar.gz\n";
        let checksum_file = ChecksumFile::from_string(content).unwrap();

        assert_eq!(checksum_file.entries.len(), 2);
        assert_eq!(checksum_file.entries[0].hash, "hash1");
        assert_eq!(checksum_file.entries[1].hash, "hash2");
    }

    #[test]
    fn test_platform_enum_variants() {
        let platforms = Platform::all();
        assert_eq!(platforms.len(), 6);

        assert!(platforms.contains(&Platform::LinuxX86_64));
        assert!(platforms.contains(&Platform::LinuxAarch64));
        assert!(platforms.contains(&Platform::MacosX86_64));
        assert!(platforms.contains(&Platform::MacosAarch64));
        assert!(platforms.contains(&Platform::WindowsX86_64));
        assert!(platforms.contains(&Platform::WindowsAarch64));
    }

    #[test]
    fn test_directory_manager_creation() {
        let manager = DirectoryManager::new("/tmp/dist");
        assert_eq!(manager.root_path().to_str().unwrap(), "/tmp/dist");
    }

    #[test]
    fn test_reproducibility_report_creation() {
        let results = vec![];
        let report = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        assert_eq!(report.build1_id, "build1");
        assert_eq!(report.build2_id, "build2");
        assert!(report.overall_reproducible);
    }
}
