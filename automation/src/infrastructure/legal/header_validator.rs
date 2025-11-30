use crate::infrastructure::legal::error::{LegalError, LegalResult};
use crate::infrastructure::legal::file_scanner::FileScanner;
use crate::infrastructure::legal::traits::HeaderValidator;
use crate::infrastructure::legal::types::HeaderScanResult;
use regex::Regex;
use std::path::{Path, PathBuf};

/// Implementation of copyright header validation
pub struct HeaderValidatorImpl {
    /// Regex pattern for detecting copyright headers
    header_pattern: Regex,
}

impl HeaderValidatorImpl {
    /// Create a new header validator instance
    pub fn new() -> LegalResult<Self> {
        // Pattern to match copyright headers in various formats
        // Matches: // Copyright [YEAR] [HOLDER]. Licensed under [LICENSE]
        // Also matches: # Copyright [YEAR] [HOLDER]. Licensed under [LICENSE]
        // And: /* Copyright [YEAR] [HOLDER]. Licensed under [LICENSE] */
        let header_pattern = Regex::new(
            r"(?i)(?://|#|<!--|\*)\s*Copyright\s+\d{4}\s+[^.]+\.\s*Licensed\s+under\s+[^\n*/]*",
        )
        .map_err(|e| LegalError::PatternError {
            reason: format!("Failed to compile header pattern: {}", e),
        })?;

        Ok(HeaderValidatorImpl { header_pattern })
    }
}

impl Default for HeaderValidatorImpl {
    fn default() -> Self {
        Self::new().expect("Failed to create default HeaderValidatorImpl")
    }
}

impl HeaderValidator for HeaderValidatorImpl {
    fn scan_headers(&self, project_root: &Path) -> LegalResult<HeaderScanResult> {
        // Scan all source files
        let source_files = FileScanner::scan_source_files(project_root)?;

        let mut files_with_headers = 0;
        let mut files_without_headers = Vec::new();
        let mut malformed_headers = Vec::new();

        for file_path in source_files {
            match self.check_file_header(&file_path) {
                Ok(has_valid_header) => {
                    if has_valid_header {
                        files_with_headers += 1;
                    } else {
                        files_without_headers.push(file_path);
                    }
                },
                Err(e) => {
                    // If we can read the file but it has a malformed header, record it
                    if let Ok(content) = FileScanner::read_text_file(&file_path) {
                        // Check if there's any copyright-like header that's malformed
                        if self.has_malformed_header(&content) {
                            malformed_headers.push((file_path, e.to_string()));
                        } else {
                            files_without_headers.push(file_path);
                        }
                    } else {
                        // If we can't read the file, skip it
                        files_without_headers.push(file_path);
                    }
                },
            }
        }

        Ok(HeaderScanResult {
            total_files: files_with_headers + files_without_headers.len() + malformed_headers.len(),
            files_with_headers,
            files_without_headers,
            malformed_headers,
        })
    }
}

impl HeaderValidatorImpl {
    /// Check if a file has a valid copyright header
    fn check_file_header(&self, file_path: &Path) -> LegalResult<bool> {
        // Read file content
        let content = FileScanner::read_text_file(file_path)?;

        // Check first 10 lines for copyright header
        let first_lines: String = content.lines().take(10).collect::<Vec<_>>().join("\n");

        // Check if header pattern matches
        Ok(self.header_pattern.is_match(&first_lines))
    }

    /// Check if a file has a malformed copyright header
    fn has_malformed_header(&self, content: &str) -> bool {
        let first_lines: String = content.lines().take(10).collect::<Vec<_>>().join("\n");

        // Check for copyright keyword in first 10 lines
        first_lines.to_lowercase().contains("copyright")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_valid_rust_header() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test.rs");

        let content = "// Copyright 2024 Example Corp. Licensed under MIT\n\nfn main() {}";
        fs::write(&file_path, content).expect("Failed to write test file");

        let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
        let has_header = validator
            .check_file_header(&file_path)
            .expect("Failed to check header");

        assert!(has_header, "Should detect valid Rust header");
    }

    #[test]
    fn test_valid_python_header() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test.py");

        let content = "# Copyright 2024 Example Corp. Licensed under MIT\n\ndef main():\n    pass";
        fs::write(&file_path, content).expect("Failed to write test file");

        let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
        let has_header = validator
            .check_file_header(&file_path)
            .expect("Failed to check header");

        assert!(has_header, "Should detect valid Python header");
    }

    #[test]
    fn test_valid_multiline_header() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test.rs");

        let content = "/* Copyright 2024 Example Corp. Licensed under MIT */\n\nfn main() {}";
        fs::write(&file_path, content).expect("Failed to write test file");

        let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
        let has_header = validator
            .check_file_header(&file_path)
            .expect("Failed to check header");

        assert!(has_header, "Should detect valid multiline header");
    }

    #[test]
    fn test_missing_header() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test.rs");

        let content = "fn main() {}\n\npub fn hello() {}";
        fs::write(&file_path, content).expect("Failed to write test file");

        let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
        let has_header = validator
            .check_file_header(&file_path)
            .expect("Failed to check header");

        assert!(!has_header, "Should not detect header when missing");
    }

    #[test]
    fn test_case_insensitive_header() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test.rs");

        let content = "// COPYRIGHT 2024 Example Corp. LICENSED UNDER MIT\n\nfn main() {}";
        fs::write(&file_path, content).expect("Failed to write test file");

        let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
        let has_header = validator
            .check_file_header(&file_path)
            .expect("Failed to check header");

        assert!(has_header, "Should detect header case-insensitively");
    }

    #[test]
    fn test_header_in_first_10_lines() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test.rs");

        let content = "// Some comment\n// Another comment\n// Copyright 2024 Example Corp. Licensed under MIT\n\nfn main() {}";
        fs::write(&file_path, content).expect("Failed to write test file");

        let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
        let has_header = validator
            .check_file_header(&file_path)
            .expect("Failed to check header");

        assert!(has_header, "Should detect header within first 10 lines");
    }

    #[test]
    fn test_scan_headers_multiple_files() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create files with headers
        let file1 = project_root.join("file1.rs");
        fs::write(
            &file1,
            "// Copyright 2024 Example Corp. Licensed under MIT\n\nfn main() {}",
        )
        .ok();

        let file2 = project_root.join("file2.rs");
        fs::write(
            &file2,
            "// Copyright 2024 Example Corp. Licensed under MIT\n\nfn helper() {}",
        )
        .ok();

        // Create file without header
        let file3 = project_root.join("file3.rs");
        fs::write(&file3, "fn other() {}").ok();

        let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
        let result = validator
            .scan_headers(project_root)
            .expect("Failed to scan headers");

        assert_eq!(result.total_files, 3, "Should find 3 files");
        assert_eq!(
            result.files_with_headers, 2,
            "Should find 2 files with headers"
        );
        assert_eq!(
            result.files_without_headers.len(),
            1,
            "Should find 1 file without header"
        );
    }

    #[test]
    fn test_coverage_percentage() {
        let result = HeaderScanResult {
            total_files: 10,
            files_with_headers: 7,
            files_without_headers: vec![],
            malformed_headers: vec![],
        };

        assert_eq!(result.coverage_percentage(), 70.0, "Coverage should be 70%");
    }

    #[test]
    fn test_coverage_percentage_zero() {
        let result = HeaderScanResult {
            total_files: 0,
            files_with_headers: 0,
            files_without_headers: vec![],
            malformed_headers: vec![],
        };

        assert_eq!(
            result.coverage_percentage(),
            0.0,
            "Coverage should be 0% for empty project"
        );
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use std::fs;
    use tempfile::TempDir;

    /// **Feature: f29-legal, Property 2: Header Coverage Consistency**
    /// **Validates: Requirements F29-2.2, F29-2.3**
    ///
    /// For any source code file with a valid copyright header, the header SHALL follow the standard format
    /// and contain year and copyright holder information.
    #[test]
    fn prop_header_coverage_consistency() {
        proptest!(|(header_content in valid_header_strategy())| {
            // Create a temporary project directory
            let temp_dir = TempDir::new().expect("Failed to create temp directory");
            let project_root = temp_dir.path();

            // Create a source file with the generated header
            let file_path = project_root.join("test.rs");
            let full_content = format!("{}\n\nfn main() {{}}", header_content);
            fs::write(&file_path, full_content).expect("Failed to write test file");

            // Check the header
            let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
            let has_header = validator.check_file_header(&file_path)
                .expect("check_file_header should not error");

            // Verify the header was detected
            prop_assert!(has_header, "Should detect valid header: {}", header_content);

            // Verify the header contains year and copyright holder
            let content = fs::read_to_string(&file_path).expect("Failed to read file");
            let first_lines: String = content.lines().take(10).collect::<Vec<_>>().join("\n");
            prop_assert!(
                first_lines.to_lowercase().contains("copyright"),
                "Header should contain 'copyright' keyword"
            );
            prop_assert!(
                first_lines.contains("202") || first_lines.contains("201") || first_lines.contains("203"),
                "Header should contain a year"
            );
        });
    }

    /// Strategy to generate valid copyright headers
    fn valid_header_strategy() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("// Copyright 2024 Example Corp. Licensed under MIT".to_string()),
            Just("// Copyright 2023 John Doe. Licensed under Apache-2.0".to_string()),
            Just("# Copyright 2024 Example Corp. Licensed under GPL-3.0".to_string()),
            Just("/* Copyright 2024 Example Corp. Licensed under BSD-3-Clause */".to_string()),
            Just("<!-- Copyright 2024 Example Corp. Licensed under MIT -->".to_string()),
            Just("// COPYRIGHT 2024 EXAMPLE CORP. LICENSED UNDER MIT".to_string()),
            Just("// Copyright 2024 Example Corp. Licensed under ISC".to_string()),
            Just("// Copyright 2024 Example Corp. Licensed under MPL-2.0".to_string()),
        ]
    }
}
