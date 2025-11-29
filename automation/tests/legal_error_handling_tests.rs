use automation::infrastructure::legal::*;
use std::path::{Path, PathBuf};

#[test]
fn test_license_error_file_not_found() {
    let error = LegalError::LicenseFileNotFound {
        path: PathBuf::from("LICENSE"),
    };

    let message = error.to_string();
    assert!(message.contains("LICENSE"));
    assert!(message.contains("not found"));
}

#[test]
fn test_license_error_invalid_format() {
    let error = LegalError::InvalidLicenseFormat {
        reason: "Binary file detected".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("Invalid license file format"));
    assert!(message.contains("Binary file detected"));
}

#[test]
fn test_license_error_unrecognized_license() {
    let error = LegalError::UnrecognizedLicense {
        license: "CustomLicense".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("Unrecognized license type"));
    assert!(message.contains("CustomLicense"));
}

#[test]
fn test_encoding_error() {
    let error = LegalError::EncodingError {
        path: PathBuf::from("src/main.rs"),
        reason: "Invalid UTF-8 sequence".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("File encoding error"));
    assert!(message.contains("src/main.rs"));
    assert!(message.contains("Invalid UTF-8 sequence"));
}

#[test]
fn test_manifest_parse_error() {
    let error = LegalError::ManifestParseError {
        path: PathBuf::from("Cargo.toml"),
        reason: "Invalid TOML syntax".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("Failed to parse dependency manifest"));
    assert!(message.contains("Cargo.toml"));
    assert!(message.contains("Invalid TOML syntax"));
}

#[test]
fn test_compatibility_error() {
    let error = LegalError::CompatibilityError {
        reason: "GPL dependency in MIT project".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("License compatibility error"));
    assert!(message.contains("GPL dependency in MIT project"));
}

#[test]
fn test_pattern_error() {
    let error = LegalError::PatternError {
        reason: "Invalid regex pattern".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("Pattern compilation error"));
    assert!(message.contains("Invalid regex pattern"));
}

#[test]
fn test_file_modification_error() {
    let error = LegalError::FileModificationError {
        path: PathBuf::from("src/config.rs"),
        reason: "Permission denied".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("File modification error"));
    assert!(message.contains("src/config.rs"));
    assert!(message.contains("Permission denied"));
}

#[test]
fn test_report_error() {
    let error = LegalError::ReportError {
        reason: "Failed to format report".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("Report generation error"));
    assert!(message.contains("Failed to format report"));
}

#[test]
fn test_permission_denied_error() {
    let error = LegalError::PermissionDenied {
        path: PathBuf::from("src/private.rs"),
    };

    let message = error.to_string();
    assert!(message.contains("Permission denied"));
    assert!(message.contains("src/private.rs"));
}

#[test]
fn test_timeout_error() {
    let error = LegalError::Timeout {
        operation: "scanning large project".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("Timeout"));
    assert!(message.contains("scanning large project"));
}

#[test]
fn test_file_read_error() {
    let error = LegalError::FileReadError(
        PathBuf::from("LICENSE"),
        "File not found".to_string(),
    );

    let message = error.to_string();
    assert!(message.contains("File read error"));
    assert!(message.contains("LICENSE"));
    assert!(message.contains("File not found"));
}

#[test]
fn test_file_write_error() {
    let error = LegalError::FileWriteError(
        PathBuf::from("src/main.rs"),
        "Disk full".to_string(),
    );

    let message = error.to_string();
    assert!(message.contains("File write error"));
    assert!(message.contains("src/main.rs"));
    assert!(message.contains("Disk full"));
}

#[test]
fn test_unknown_error() {
    let error = LegalError::Unknown("Something went wrong".to_string());

    let message = error.to_string();
    assert!(message.contains("Unknown error"));
    assert!(message.contains("Something went wrong"));
}

#[test]
fn test_io_error_conversion() {
    let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
    let legal_error: LegalError = io_error.into();

    let message = legal_error.to_string();
    assert!(message.contains("IO error"));
}

#[test]
fn test_error_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<LegalError>();
}

#[test]
fn test_error_debug_format() {
    let error = LegalError::LicenseFileNotFound {
        path: PathBuf::from("LICENSE"),
    };

    let debug_string = format!("{:?}", error);
    assert!(debug_string.contains("LicenseFileNotFound"));
}

#[test]
fn test_multiple_errors_have_distinct_messages() {
    let error1 = LegalError::LicenseFileNotFound {
        path: PathBuf::from("LICENSE"),
    };

    let error2 = LegalError::InvalidLicenseFormat {
        reason: "Binary file".to_string(),
    };

    let error3 = LegalError::UnrecognizedLicense {
        license: "Custom".to_string(),
    };

    let msg1 = error1.to_string();
    let msg2 = error2.to_string();
    let msg3 = error3.to_string();

    assert_ne!(msg1, msg2);
    assert_ne!(msg2, msg3);
    assert_ne!(msg1, msg3);
}

#[test]
fn test_error_with_special_characters() {
    let error = LegalError::ManifestParseError {
        path: PathBuf::from("path/with/special-chars_123.toml"),
        reason: "Error: unexpected token '{'".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("path/with/special-chars_123.toml"));
    assert!(message.contains("Error: unexpected token"));
}

#[test]
fn test_error_with_long_paths() {
    let long_path = PathBuf::from("very/long/path/to/some/deeply/nested/file/structure/LICENSE");
    let error = LegalError::LicenseFileNotFound { path: long_path };

    let message = error.to_string();
    assert!(message.contains("very/long/path"));
}

#[test]
fn test_error_with_unicode_characters() {
    let error = LegalError::InvalidLicenseFormat {
        reason: "Invalid characters: 你好世界".to_string(),
    };

    let message = error.to_string();
    assert!(message.contains("你好世界"));
}

#[test]
fn test_legal_result_type_is_result() {
    fn returns_legal_result() -> LegalResult<String> {
        Ok("Success".to_string())
    }

    let result = returns_legal_result();
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "Success");
}

#[test]
fn test_legal_result_error_propagation() {
    fn returns_error() -> LegalResult<String> {
        Err(LegalError::Unknown("Test error".to_string()))
    }

    let result = returns_error();
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Test error"));
}

#[test]
fn test_error_context_preservation() {
    let original_path = PathBuf::from("src/main.rs");
    let error = LegalError::FileReadError(
        original_path.clone(),
        "Permission denied".to_string(),
    );

    let message = error.to_string();
    assert!(message.contains(&original_path.to_string_lossy().to_string()));
}
