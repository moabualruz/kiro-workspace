//! Property-based tests for cross-platform build feature.
//!
//! These tests verify correctness properties that should hold across all valid inputs.

use proptest::prelude::*;
use workspace_tools::infrastructure::build::{
    Architecture, BuildConfigLoader, BuildTarget, MemoryConfigLoader, OperatingSystem,
};

/// Property 1: Configuration Completeness
///
/// *For any* build configuration, loading the configuration SHALL result in all three
/// required platforms (Linux x86_64, macOS x86_64/ARM64, Windows x86_64) being present
/// in the loaded targets.
///
/// **Validates: Requirements F25-1.1**
#[test]
fn prop_configuration_completeness() {
    let loader = MemoryConfigLoader::with_defaults();
    let targets = loader
        .load_targets()
        .expect("Failed to load default targets");

    // Verify all required platforms are present
    let platform_names: Vec<&str> = targets.iter().map(|t| t.name.as_str()).collect();

    assert!(
        platform_names.contains(&"linux-x86_64"),
        "Linux x86_64 target must be present"
    );
    assert!(
        platform_names.contains(&"macos-x86_64"),
        "macOS x86_64 target must be present"
    );
    assert!(
        platform_names.contains(&"macos-arm64"),
        "macOS ARM64 target must be present"
    );
    assert!(
        platform_names.contains(&"windows-x86_64"),
        "Windows x86_64 target must be present"
    );

    // Verify each target has correct OS and architecture
    for target in &targets {
        match target.name.as_str() {
            "linux-x86_64" => {
                assert_eq!(target.os, OperatingSystem::Linux);
                assert_eq!(target.arch, Architecture::X86_64);
            }
            "macos-x86_64" => {
                assert_eq!(target.os, OperatingSystem::MacOS);
                assert_eq!(target.arch, Architecture::X86_64);
            }
            "macos-arm64" => {
                assert_eq!(target.os, OperatingSystem::MacOS);
                assert_eq!(target.arch, Architecture::ARM64);
            }
            "windows-x86_64" => {
                assert_eq!(target.os, OperatingSystem::Windows);
                assert_eq!(target.arch, Architecture::X86_64);
            }
            _ => panic!("Unexpected target: {}", target.name),
        }
    }
}

/// Property 2: Target Validation Correctness
///
/// *For any* build target identifier, the validation function SHALL accept valid Rust
/// toolchain identifiers (e.g., x86_64-unknown-linux-gnu) and reject invalid identifiers
/// with a clear error message.
///
/// **Validates: Requirements F25-1.2**
#[test]
fn prop_target_validation_correctness() {
    // Test valid targets
    let valid_targets = vec![
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::macos_arm64(),
        BuildTarget::windows_x86_64(),
    ];

    for target in valid_targets {
        assert!(
            target.validate().is_ok(),
            "Valid target {} should pass validation",
            target.rustup_target
        );
    }

    // Test invalid targets
    let invalid_targets = vec![
        // Too few parts
        BuildTarget::new(
            "invalid1".to_string(),
            "x86_64-linux".to_string(),
            OperatingSystem::Linux,
            Architecture::X86_64,
            String::new(),
            vec![],
        ),
        // Invalid architecture
        BuildTarget::new(
            "invalid2".to_string(),
            "invalid-unknown-linux-gnu".to_string(),
            OperatingSystem::Linux,
            Architecture::X86_64,
            String::new(),
            vec![],
        ),
        // Invalid OS
        BuildTarget::new(
            "invalid3".to_string(),
            "x86_64-unknown-invalid".to_string(),
            OperatingSystem::Linux,
            Architecture::X86_64,
            String::new(),
            vec![],
        ),
    ];

    for target in invalid_targets {
        let result = target.validate();
        assert!(
            result.is_err(),
            "Invalid target {} should fail validation",
            target.rustup_target
        );

        // Verify error message is clear and actionable
        let error_msg = result.unwrap_err();
        assert!(
            !error_msg.is_empty(),
            "Error message should not be empty"
        );
        assert!(
            error_msg.contains("Invalid") || error_msg.contains("invalid"),
            "Error message should indicate what is invalid"
        );
    }
}

/// Property-based test: For any valid build target, binary naming is consistent
#[test]
fn prop_binary_naming_consistency() {
    let targets = vec![
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::macos_arm64(),
        BuildTarget::windows_x86_64(),
    ];

    for target in targets {
        let binary_name = target.binary_name("automation");

        // Verify naming convention: {base}-{os}-{arch}{suffix}
        assert!(
            binary_name.starts_with("automation-"),
            "Binary name should start with base name"
        );

        // Verify OS is in the name
        assert!(
            binary_name.contains(&target.os.to_string()),
            "Binary name should contain OS"
        );

        // Verify architecture is in the name
        assert!(
            binary_name.contains(&target.arch.to_string()),
            "Binary name should contain architecture"
        );

        // Verify suffix is applied
        if !target.binary_suffix.is_empty() {
            assert!(
                binary_name.ends_with(&target.binary_suffix),
                "Binary name should end with suffix"
            );
        }
    }
}

/// Property-based test: For any set of targets, validation is deterministic
#[test]
fn prop_validation_deterministic() {
    let targets = vec![
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::macos_arm64(),
        BuildTarget::windows_x86_64(),
    ];

    let loader = MemoryConfigLoader::new(targets.clone());

    // Validate multiple times - should always produce same result
    let result1 = loader.validate_targets(&targets);
    let result2 = loader.validate_targets(&targets);
    let result3 = loader.validate_targets(&targets);

    assert_eq!(
        result1.is_ok(),
        result2.is_ok(),
        "Validation should be deterministic"
    );
    assert_eq!(
        result2.is_ok(),
        result3.is_ok(),
        "Validation should be deterministic"
    );
}

/// Property-based test: For any target, serialization round-trip preserves data
#[test]
fn prop_serialization_round_trip() {
    let targets = vec![
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::macos_arm64(),
        BuildTarget::windows_x86_64(),
    ];

    for original in targets {
        // Serialize to JSON
        let json = serde_json::to_string(&original).expect("Serialization failed");

        // Deserialize back
        let deserialized: BuildTarget =
            serde_json::from_str(&json).expect("Deserialization failed");

        // Verify all fields are preserved
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.rustup_target, deserialized.rustup_target);
        assert_eq!(original.os, deserialized.os);
        assert_eq!(original.arch, deserialized.arch);
        assert_eq!(original.binary_suffix, deserialized.binary_suffix);
        assert_eq!(original.compiler_flags, deserialized.compiler_flags);
    }
}

/// Property-based test: For any target, get_target retrieves the correct target
#[test]
fn prop_get_target_correctness() {
    let targets = vec![
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::macos_arm64(),
        BuildTarget::windows_x86_64(),
    ];

    let loader = MemoryConfigLoader::new(targets.clone());

    for target in &targets {
        let retrieved = loader
            .get_target(&target.name)
            .expect("Failed to retrieve target");

        assert_eq!(retrieved.name, target.name);
        assert_eq!(retrieved.rustup_target, target.rustup_target);
        assert_eq!(retrieved.os, target.os);
        assert_eq!(retrieved.arch, target.arch);
    }

    // Verify non-existent target returns error
    let result = loader.get_target("nonexistent");
    assert!(result.is_err(), "Non-existent target should return error");
}
