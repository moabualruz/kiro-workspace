use crate::infrastructure::legal::error::{LegalError, LegalResult};
use crate::infrastructure::legal::file_scanner::FileScanner;
use crate::infrastructure::legal::traits::LicenseChecker;
use crate::infrastructure::legal::types::{LicenseCheckResult, LicenseType};
use std::path::Path;

/// Implementation of LICENSE file verification
pub struct LicenseCheckerImpl;

impl LicenseChecker for LicenseCheckerImpl {
    fn check_license_file(&self, project_root: &Path) -> LegalResult<LicenseCheckResult> {
        let license_path = project_root.join("LICENSE");

        // Check if LICENSE file exists
        if !license_path.exists() {
            return Ok(LicenseCheckResult {
                exists: false,
                license_type: None,
                format_valid: false,
                message: "LICENSE file not found at project root".to_string(),
            });
        }

        // Check if it's a file (not a directory)
        if !license_path.is_file() {
            return Ok(LicenseCheckResult {
                exists: false,
                license_type: None,
                format_valid: false,
                message: "LICENSE exists but is not a file".to_string(),
            });
        }

        // Validate format and read content
        match Self::validate_and_read_license(&license_path) {
            Ok(content) => {
                // Identify license type
                let license_type = Self::identify_license_type(&content);

                let message = match license_type {
                    LicenseType::Unknown => {
                        "LICENSE file found but license type could not be identified".to_string()
                    },
                    _ => format!("LICENSE file found: {}", license_type.display_name()),
                };

                Ok(LicenseCheckResult {
                    exists: true,
                    license_type: Some(license_type),
                    format_valid: true,
                    message,
                })
            },
            Err(e) => {
                // Format validation failed
                Ok(LicenseCheckResult {
                    exists: true,
                    license_type: None,
                    format_valid: false,
                    message: format!("LICENSE file format invalid: {}", e),
                })
            },
        }
    }
}

impl LicenseCheckerImpl {
    /// Validate LICENSE file format and read its content
    fn validate_and_read_license(path: &Path) -> LegalResult<String> {
        // Check if file is readable text
        if !FileScanner::is_text_file(path) {
            return Err(LegalError::InvalidLicenseFormat {
                reason: "LICENSE file appears to be binary or not readable as text".to_string(),
            });
        }

        // Read file content
        let content = FileScanner::read_text_file(path)?;

        // Validate it's not empty
        if content.trim().is_empty() {
            return Err(LegalError::InvalidLicenseFormat {
                reason: "LICENSE file is empty".to_string(),
            });
        }

        Ok(content)
    }

    /// Identify the license type from file content
    fn identify_license_type(content: &str) -> LicenseType {
        let content_lower = content.to_lowercase();

        // Check for license keywords in order of specificity
        // More specific patterns first to avoid false positives

        // MIT License
        if content_lower.contains("mit license")
            || content_lower.contains("permission is hereby granted")
        {
            return LicenseType::MIT;
        }

        // Apache 2.0
        if content_lower.contains("apache license") && content_lower.contains("version 2.0") {
            return LicenseType::Apache2;
        }
        if content_lower.contains("apache software foundation") {
            return LicenseType::Apache2;
        }

        // GPL v3
        if content_lower.contains("gnu general public license")
            && content_lower.contains("version 3")
        {
            return LicenseType::GPL3;
        }
        if content_lower.contains("gpl v3") || content_lower.contains("gplv3") {
            return LicenseType::GPL3;
        }

        // GPL v2
        if content_lower.contains("gnu general public license")
            && content_lower.contains("version 2")
        {
            return LicenseType::GPL2;
        }
        if content_lower.contains("gpl v2") || content_lower.contains("gplv2") {
            return LicenseType::GPL2;
        }

        // AGPL v3
        if content_lower.contains("gnu affero general public license")
            && content_lower.contains("version 3")
        {
            return LicenseType::AGPL3;
        }
        if content_lower.contains("agpl v3") || content_lower.contains("agplv3") {
            return LicenseType::AGPL3;
        }

        // LGPL v3
        if content_lower.contains("gnu lesser general public license")
            && content_lower.contains("version 3")
        {
            return LicenseType::LGPL3;
        }
        if content_lower.contains("lgpl v3") || content_lower.contains("lgplv3") {
            return LicenseType::LGPL3;
        }

        // LGPL v2
        if content_lower.contains("gnu lesser general public license")
            && content_lower.contains("version 2")
        {
            return LicenseType::LGPL2;
        }
        if content_lower.contains("lgpl v2") || content_lower.contains("lgplv2") {
            return LicenseType::LGPL2;
        }

        // BSD 3-Clause
        if content_lower.contains("bsd") && content_lower.contains("3-clause") {
            return LicenseType::BSD3;
        }
        if content_lower.contains("neither the name") && content_lower.contains("endorsement") {
            return LicenseType::BSD3;
        }

        // BSD 2-Clause
        if content_lower.contains("bsd") && content_lower.contains("2-clause") {
            return LicenseType::BSD2;
        }

        // ISC License
        if content_lower.contains("isc license") {
            return LicenseType::ISC;
        }

        // MPL 2.0
        if content_lower.contains("mozilla public license") && content_lower.contains("2.0") {
            return LicenseType::MPL2;
        }
        if content_lower.contains("mpl 2.0") || content_lower.contains("mpl-2.0") {
            return LicenseType::MPL2;
        }

        // Generic GPL (no version specified)
        if content_lower.contains("gnu general public license") {
            return LicenseType::GPL3; // Default to v3
        }

        // Generic BSD (no version specified)
        if content_lower.contains("bsd license") {
            return LicenseType::BSD3; // Default to 3-clause
        }

        LicenseType::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identify_mit_license() {
        let mit_content = "MIT License\n\nPermission is hereby granted, free of charge...";
        assert_eq!(
            LicenseCheckerImpl::identify_license_type(mit_content),
            LicenseType::MIT
        );
    }

    #[test]
    fn test_identify_apache2_license() {
        let apache_content = "Apache License\nVersion 2.0, January 2004";
        assert_eq!(
            LicenseCheckerImpl::identify_license_type(apache_content),
            LicenseType::Apache2
        );
    }

    #[test]
    fn test_identify_gpl3_license() {
        let gpl3_content = "GNU General Public License\nVersion 3, 29 June 2007";
        assert_eq!(
            LicenseCheckerImpl::identify_license_type(gpl3_content),
            LicenseType::GPL3
        );
    }

    #[test]
    fn test_identify_gpl2_license() {
        let gpl2_content = "GNU General Public License\nVersion 2, June 1991";
        assert_eq!(
            LicenseCheckerImpl::identify_license_type(gpl2_content),
            LicenseType::GPL2
        );
    }

    #[test]
    fn test_identify_bsd3_license() {
        let bsd3_content = "BSD 3-Clause License\nNeither the name of the copyright holder nor the names of its contributors...";
        assert_eq!(
            LicenseCheckerImpl::identify_license_type(bsd3_content),
            LicenseType::BSD3
        );
    }

    #[test]
    fn test_identify_unknown_license() {
        let unknown_content = "This is some random license text";
        assert_eq!(
            LicenseCheckerImpl::identify_license_type(unknown_content),
            LicenseType::Unknown
        );
    }

    #[test]
    fn test_case_insensitive_detection() {
        let mit_upper = "MIT LICENSE\n\nPERMISSION IS HEREBY GRANTED...";
        assert_eq!(
            LicenseCheckerImpl::identify_license_type(mit_upper),
            LicenseType::MIT
        );
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use std::fs;
    use tempfile::TempDir;

    /// **Feature: f29-legal, Property 1: License File Existence and Validity**
    /// **Validates: Requirements F29-1.1, F29-1.2**
    ///
    /// For any recognized open-source license content, when a LICENSE file exists at the project root,
    /// the system SHALL successfully parse it and identify the correct license type.
    #[test]
    fn prop_license_file_existence_and_validity() {
        proptest!(|(license_content in license_content_strategy())| {
            // Create a temporary project directory
            let temp_dir = TempDir::new().expect("Failed to create temp directory");
            let project_root = temp_dir.path();

            // Write LICENSE file
            let license_path = project_root.join("LICENSE");
            fs::write(&license_path, &license_content)
                .expect("Failed to write LICENSE file");

            // Check the license file
            let checker = LicenseCheckerImpl;
            let result = checker.check_license_file(project_root)
                .expect("check_license_file should not error");

            // Verify the result
            prop_assert!(result.exists, "LICENSE file should exist");
            prop_assert!(result.format_valid, "LICENSE file format should be valid");
            prop_assert!(result.license_type.is_some(), "License type should be identified");

            // Verify the identified license type is not Unknown for recognized licenses
            if let Some(license_type) = result.license_type {
                prop_assert_ne!(
                    license_type,
                    LicenseType::Unknown,
                    "Should identify recognized license type, got: {}",
                    license_type.display_name()
                );
            }
        });
    }

    /// Strategy to generate recognized open-source license content
    fn license_content_strategy() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("MIT License\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.".to_string()),
            Just("Apache License\nVersion 2.0, January 2004\n\nTERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION".to_string()),
            Just("GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\nCopyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>".to_string()),
            Just("GNU GENERAL PUBLIC LICENSE\nVersion 2, June 1991\n\nCopyright (C) 1989, 1991 Free Software Foundation, Inc.".to_string()),
            Just("BSD 3-Clause License\n\nRedistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:\n\n1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.\n2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.\n3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.".to_string()),
            Just("BSD 2-Clause License\n\nRedistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:\n\n1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.\n2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.".to_string()),
            Just("ISC License\n\nCopyright (c) 2024\n\nPermission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted, provided that the above copyright notice and this permission notice appear in all copies.".to_string()),
            Just("Mozilla Public License\nVersion 2.0\n\n1. Definitions\n1.1. \"Contributor\"\nmeans each individual or legal entity that creates, contributes to the creation of, or owns Covered Software.".to_string()),
            Just("GNU AFFERO GENERAL PUBLIC LICENSE\nVersion 3, 19 November 2007\n\nCopyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>".to_string()),
            Just("GNU LESSER GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\nCopyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>".to_string()),
            Just("GNU LESSER GENERAL PUBLIC LICENSE\nVersion 2.1, February 1999\n\nCopyright (C) 1991, 1999 Free Software Foundation, Inc.".to_string()),
        ]
    }
}
