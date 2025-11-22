#[cfg(test)]
mod tests {
    use super::*;

    // Test helper methods - only available in tests
    impl DatasetBuilderError {
        fn is_recoverable(&self) -> bool {
            matches!(
                self,
                DatasetBuilderError::FileReadError { .. }
                    | DatasetBuilderError::DirectoryAccessError { .. }
                    | DatasetBuilderError::Utf8Error { .. }
            )
        }

        fn is_critical(&self) -> bool {
            !self.is_recoverable()
        }

        fn severity(&self) -> &'static str {
            match self {
                DatasetBuilderError::WriteError { .. }
                | DatasetBuilderError::ConfigError(_)
                | DatasetBuilderError::ConfigParseError { .. }
                | DatasetBuilderError::ConfigNotFound(_)
                | DatasetBuilderError::IoError(_)
                | DatasetBuilderError::SerializationError(_)
                | DatasetBuilderError::ScanError(_)
                | DatasetBuilderError::SecurityError(_) => "critical",

                DatasetBuilderError::FileReadError { .. }
                | DatasetBuilderError::DirectoryAccessError { .. } => "warning",

                DatasetBuilderError::Utf8Error { .. } => "info",
            }
        }
    }

    #[test]
    fn test_error_display() {
        let error = DatasetBuilderError::FileReadError {
            path: PathBuf::from("test.txt"),
            error: "Permission denied".to_string(),
        };
        assert!(error.to_string().contains("test.txt"));
        assert!(error.to_string().contains("Permission denied"));
    }

    #[test]
    fn test_error_is_recoverable() {
        let file_error = DatasetBuilderError::FileReadError {
            path: PathBuf::from("test.txt"),
            error: "Error".to_string(),
        };
        assert!(file_error.is_recoverable());

        let dir_error = DatasetBuilderError::DirectoryAccessError {
            path: PathBuf::from("dir"),
            error: "Error".to_string(),
        };
        assert!(dir_error.is_recoverable());

        let utf8_error = DatasetBuilderError::Utf8Error {
            path: PathBuf::from("test.txt"),
        };
        assert!(utf8_error.is_recoverable());
    }

    #[test]
    fn test_error_is_critical() {
        let write_error = DatasetBuilderError::WriteError {
            path: PathBuf::from("output.jsonl"),
            error: "Disk full".to_string(),
        };
        assert!(write_error.is_critical());

        let config_error = DatasetBuilderError::ConfigError("Invalid".to_string());
        assert!(config_error.is_critical());
    }

    #[test]
    fn test_error_severity() {
        let file_error = DatasetBuilderError::FileReadError {
            path: PathBuf::from("test.txt"),
            error: "Error".to_string(),
        };
        assert_eq!(file_error.severity(), "warning");

        let write_error = DatasetBuilderError::WriteError {
            path: PathBuf::from("output.jsonl"),
            error: "Error".to_string(),
        };
        assert_eq!(write_error.severity(), "critical");

        let utf8_error = DatasetBuilderError::Utf8Error {
            path: PathBuf::from("test.txt"),
        };
        assert_eq!(utf8_error.severity(), "info");
    }

    #[test]
    fn test_config_errors() {
        let parse_error = DatasetBuilderError::ConfigParseError {
            path: PathBuf::from("config.yaml"),
            error: "Invalid YAML".to_string(),
        };
        assert!(parse_error.to_string().contains("config.yaml"));
        assert!(parse_error.to_string().contains("Invalid YAML"));

        let not_found = DatasetBuilderError::ConfigNotFound(PathBuf::from("missing.yaml"));
        assert!(not_found.to_string().contains("missing.yaml"));
    }

    #[test]
    fn test_security_error() {
        let security_error =
            DatasetBuilderError::SecurityError("Path traversal attempt detected".to_string());
        assert!(security_error.to_string().contains("Security violation"));
        assert!(security_error.to_string().contains("Path traversal"));
        assert_eq!(security_error.severity(), "critical");
        assert!(security_error.is_critical());
    }
}

