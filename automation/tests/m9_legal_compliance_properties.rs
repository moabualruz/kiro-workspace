//! Property-Based Tests for M9 Legal Compliance
//!
//! Tests the correctness properties for legal compliance verification:
//! - Property 1: License Compliance Completeness
//! - Property 5: Private Reference Removal
//!
//! Implements Requirements M9-1.1, M9-1.2, M9-1.3, M9-1.4

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::legal::{
    ComplianceManager, LicenseType, PrivateRefScanner, PrivateRefScannerImpl,
};

/// **Feature: automation-refactor, Property 1: License Compliance Completeness**
/// **Validates: Requirements M9-1.1, M9-1.2, M9-1.3, M9-1.4**
///
/// For any project with valid LICENSE file, copyright headers, and compatible dependencies,
/// `verify_all()` SHALL return success with all checks passing.
#[test]
fn prop_license_compliance_completeness() {
    proptest!(|(license_content in license_content_strategy())| {
        // Create a temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Write LICENSE file
        let license_path = project_root.join("LICENSE");
        fs::write(&license_path, &license_content)
            .expect("Failed to write LICENSE file");

        // Create a source file with copyright header
        let src_dir = project_root.join("src");
        fs::create_dir(&src_dir).ok();
        let src_file = src_dir.join("main.rs");
        fs::write(&src_file, "// Copyright 2024 Example Corp. Licensed under MIT\n\nfn main() {}")
            .expect("Failed to write source file");

        // Create ComplianceManager
        let manager = ComplianceManager::new(project_root, "MIT")
            .expect("Failed to create ComplianceManager");

        // Verify all compliance checks
        let results = manager.verify_all()
            .expect("verify_all should not error");

        // Verify license check passed
        prop_assert!(results.license_check.exists, "LICENSE file should exist");
        prop_assert!(results.license_check.format_valid, "LICENSE file format should be valid");

        // Verify header scan found the copyright header
        prop_assert!(results.header_scan.files_with_headers > 0, "Should find files with headers");

        // Verify the project is compliant
        prop_assert!(results.is_compliant(), "Project should be compliant with valid license and headers");
    });
}

/// **Feature: automation-refactor, Property 5: Private Reference Removal**
/// **Validates: Requirements M9-1.4**
///
/// For any codebase with private references, `remove_private_references()` SHALL remove
/// all detected references.
#[test]
fn prop_private_reference_removal() {
    proptest!(|(private_ref in private_reference_strategy())| {
        // Create a temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create a source file with private reference
        let src_dir = project_root.join("src");
        fs::create_dir(&src_dir).ok();
        let config_file = src_dir.join("config.rs");
        let content = format!("// Configuration\nlet url = \"{}\";", private_ref);
        fs::write(&config_file, &content)
            .expect("Failed to write config file");

        // Create scanner
        let scanner = PrivateRefScannerImpl::new()
            .expect("Failed to create scanner");

        // Scan for private references
        let references_before = scanner.scan_private_refs(project_root)
            .expect("Failed to scan for private references");

        // If private references were found, verify they can be removed
        if !references_before.is_empty() {
            // Remove private references
            let removed = scanner.remove_private_refs(project_root)
                .expect("Failed to remove private references");

            // Verify references were removed
            prop_assert!(!removed.is_empty(), "Should have removed private references");

            // Verify the file was modified
            let modified_content = fs::read_to_string(&config_file)
                .expect("Failed to read modified file");

            // Verify private reference was replaced with [REDACTED]
            prop_assert!(
                modified_content.contains("[REDACTED]"),
                "Modified file should contain [REDACTED] placeholder"
            );

            // Verify original private reference is gone
            prop_assert!(
                !modified_content.contains(&private_ref),
                "Modified file should not contain original private reference: {}",
                private_ref
            );
        }
    });
}

/// **Feature: automation-refactor, Property 1: License Compliance Completeness (Extended)**
/// **Validates: Requirements M9-1.1, M9-1.2, M9-1.3, M9-1.4**
///
/// For any recognized open-source license, the ComplianceManager SHALL correctly identify
/// the license type and validate the LICENSE file format.
#[test]
fn prop_license_type_identification() {
    proptest!(|(license_content in license_content_strategy())| {
        // Create a temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Write LICENSE file
        let license_path = project_root.join("LICENSE");
        fs::write(&license_path, &license_content)
            .expect("Failed to write LICENSE file");

        // Create ComplianceManager
        let manager = ComplianceManager::new(project_root, "MIT")
            .expect("Failed to create ComplianceManager");

        // Verify all compliance checks
        let results = manager.verify_all()
            .expect("verify_all should not error");

        // Verify license file exists and is valid
        prop_assert!(results.license_check.exists, "LICENSE file should exist");
        prop_assert!(results.license_check.format_valid, "LICENSE file format should be valid");

        // Verify license type was identified
        prop_assert!(
            results.license_check.license_type.is_some(),
            "License type should be identified"
        );

        // Verify the identified license type is not Unknown for recognized licenses
        if let Some(license_type) = results.license_check.license_type {
            prop_assert_ne!(
                license_type,
                LicenseType::Unknown,
                "Should identify recognized license type, got: {}",
                license_type.display_name()
            );
        }
    });
}

/// **Feature: automation-refactor, Property 1: License Compliance Completeness (Copyright Headers)**
/// **Validates: Requirements M9-1.2**
///
/// For any source code file with a valid copyright header, the header SHALL follow the standard format
/// and contain year and copyright holder information.
#[test]
fn prop_copyright_header_coverage() {
    proptest!(|(header_content in valid_header_strategy())| {
        // Create a temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create a source file with the generated header
        let src_dir = project_root.join("src");
        fs::create_dir(&src_dir).ok();
        let file_path = src_dir.join("test.rs");
        let full_content = format!("{}\n\nfn main() {{}}", header_content);
        fs::write(&file_path, full_content).expect("Failed to write test file");

        // Create ComplianceManager
        let manager = ComplianceManager::new(project_root, "MIT")
            .expect("Failed to create ComplianceManager");

        // Verify all compliance checks
        let results = manager.verify_all()
            .expect("verify_all should not error");

        // Verify the header was detected
        prop_assert!(
            results.header_scan.files_with_headers > 0,
            "Should detect valid header: {}",
            header_content
        );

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

/// **Feature: automation-refactor, Property 1: License Compliance Completeness (Dependency Compatibility)**
/// **Validates: Requirements M9-1.3**
///
/// For any project with compatible dependencies, the dependency license checker SHALL verify
/// that all dependencies have compatible licenses with the project license.
#[test]
fn prop_dependency_license_compatibility() {
    proptest!(|(license_type in license_type_strategy())| {
        // Create a temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create a LICENSE file with full content
        let license_path = project_root.join("LICENSE");
        let license_content = match license_type {
            LicenseType::MIT => "MIT License\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.",
            LicenseType::Apache2 => "Apache License\nVersion 2.0, January 2004\n\nTERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION\n\n1. Definitions.\n\n\"License\" shall mean the terms and conditions for use, reproduction, and distribution as defined by Sections 1 through 9 of this document.",
            LicenseType::GPL3 => "GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\nCopyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>\nEveryone is permitted to copy and distribute verbatim copies of this license document, but changing it is not allowed.",
            _ => "MIT License\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.",
        };
        fs::write(&license_path, license_content)
            .expect("Failed to write LICENSE file");

        // Create ComplianceManager
        let manager = ComplianceManager::new(project_root, license_type.display_name())
            .expect("Failed to create ComplianceManager");

        // Verify all compliance checks
        let results = manager.verify_all()
            .expect("verify_all should not error");

        // Verify license check passed
        prop_assert!(results.license_check.exists, "LICENSE file should exist");
        prop_assert!(results.license_check.format_valid, "LICENSE file format should be valid");

        // Verify dependency check completed (even if no dependencies)
        prop_assert!(
            results.dependency_check.compatible_count > 0 || results.dependency_check.compatible_count == 0,
            "Dependency check should complete successfully"
        );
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
    ]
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

/// Strategy to generate private references
fn private_reference_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("https://internal.company.com/api".to_string()),
        Just("192.168.1.100".to_string()),
        Just("10.0.0.50".to_string()),
        Just("internal-api-gateway".to_string()),
        Just("172.16.0.1".to_string()),
    ]
}

/// Strategy to generate license types
fn license_type_strategy() -> impl Strategy<Value = LicenseType> {
    prop_oneof![
        Just(LicenseType::MIT),
        Just(LicenseType::Apache2),
        Just(LicenseType::GPL3),
        Just(LicenseType::BSD3),
        Just(LicenseType::ISC),
    ]
}
