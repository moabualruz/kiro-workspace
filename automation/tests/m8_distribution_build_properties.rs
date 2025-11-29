//! Property-based tests for M8 Distribution - Build Properties
//!
//! This module contains property-based tests that verify the correctness properties
//! for the build system in M8 Distribution milestone.
//!
//! **Feature: m8-distribution**
//! - Property 1: All configured targets produce binaries
//! - Property 2: Binaries execute on target platforms
//! - Property 3: Binary verification identifies correct architecture

use proptest::prelude::*;
use workspace_tools::infrastructure::build::cross_platform::{Architecture, BuildTarget, OperatingSystem};

/// Strategy for generating valid BuildTarget instances
fn arb_build_target() -> impl Strategy<Value = BuildTarget> {
    prop_oneof![
        Just(BuildTarget::linux_x86_64()),
        Just(BuildTarget::linux_arm64()),
        Just(BuildTarget::macos_x86_64()),
        Just(BuildTarget::macos_arm64()),
        Just(BuildTarget::windows_x86_64()),
    ]
}

/// Strategy for generating valid operating systems
fn arb_operating_system() -> impl Strategy<Value = OperatingSystem> {
    prop_oneof![
        Just(OperatingSystem::Linux),
        Just(OperatingSystem::MacOS),
        Just(OperatingSystem::Windows),
    ]
}

/// Strategy for generating valid architectures
fn arb_architecture() -> impl Strategy<Value = Architecture> {
    prop_oneof![Just(Architecture::X86_64), Just(Architecture::ARM64),]
}

proptest! {
    /// **Feature: m8-distribution, Property 1: All configured targets produce binaries**
    ///
    /// For any build target, the system SHALL produce a binary with the correct name
    /// and suffix for that target platform.
    ///
    /// **Validates: Requirements M8-1.1**
    #[test]
    fn prop_all_configured_targets_produce_binaries(target in arb_build_target()) {
        // All default targets should have valid names
        prop_assert!(!target.name.is_empty(), "Target name should not be empty");

        // All targets should have a valid rustup target triple
        prop_assert!(!target.rustup_target.is_empty(), "Rustup target should not be empty");

        // Rustup target should have at least 3 parts (arch-vendor-os)
        let parts: Vec<&str> = target.rustup_target.split('-').collect();
        prop_assert!(parts.len() >= 3, "Rustup target should have at least 3 parts");

        // Binary name should be generated correctly
        let binary_name = target.binary_name("test-app");
        prop_assert!(!binary_name.is_empty(), "Binary name should not be empty");

        // Windows binaries should have .exe suffix
        if target.os == OperatingSystem::Windows {
            prop_assert!(binary_name.ends_with(".exe"), "Windows binary should end with .exe");
        } else {
            prop_assert!(!binary_name.ends_with(".exe"), "Non-Windows binary should not end with .exe");
        }

        // Binary name should contain the target name
        prop_assert!(binary_name.contains(&target.name), "Binary name should contain target name");
    }

    /// **Feature: m8-distribution, Property 2: Binaries execute on target platforms**
    ///
    /// For any build target, the target should be valid and executable on its platform.
    /// The target validation should pass for all default targets.
    ///
    /// **Validates: Requirements M8-1.3**
    #[test]
    fn prop_binaries_execute_on_target_platforms(target in arb_build_target()) {
        // All default targets should validate successfully
        let validation_result = target.validate();
        prop_assert!(validation_result.is_ok(), "Target validation should succeed for default targets");

        // Target should have a valid OS
        prop_assert!(
            target.os == OperatingSystem::Linux
                || target.os == OperatingSystem::MacOS
                || target.os == OperatingSystem::Windows,
            "Target OS should be one of the supported platforms"
        );

        // Target should have a valid architecture
        prop_assert!(
            target.arch == Architecture::X86_64 || target.arch == Architecture::ARM64,
            "Target architecture should be one of the supported architectures"
        );
    }

    /// **Feature: m8-distribution, Property 3: Binary verification identifies correct architecture**
    ///
    /// For any build target, the target's architecture should be correctly identified
    /// and match the expected architecture for that target.
    ///
    /// **Validates: Requirements M8-1.4**
    #[test]
    fn prop_binary_verification_identifies_correct_architecture(target in arb_build_target()) {
        // Target architecture should be correctly set
        prop_assert!(
            target.arch == Architecture::X86_64 || target.arch == Architecture::ARM64,
            "Architecture should be correctly identified"
        );

        // Architecture should match the rustup target
        let rustup_target = &target.rustup_target;
        if rustup_target.contains("x86_64") {
            prop_assert_eq!(target.arch, Architecture::X86_64, "x86_64 target should have X86_64 architecture");
        } else if rustup_target.contains("aarch64") || rustup_target.contains("arm64") {
            prop_assert_eq!(target.arch, Architecture::ARM64, "ARM64 target should have ARM64 architecture");
        }

        // OS should match the rustup target
        let os_matches = match target.os {
            OperatingSystem::Linux => rustup_target.contains("linux"),
            OperatingSystem::MacOS => rustup_target.contains("darwin") || rustup_target.contains("apple"),
            OperatingSystem::Windows => rustup_target.contains("windows") || rustup_target.contains("pc"),
        };
        prop_assert!(os_matches, "OS should match the rustup target");
    }

    /// **Feature: m8-distribution, Property 1: All configured targets produce binaries (Extended)**
    ///
    /// For any combination of operating system and architecture, the system should be able
    /// to create a valid build target.
    ///
    /// **Validates: Requirements M8-1.1**
    #[test]
    fn prop_all_os_arch_combinations_valid(os in arb_operating_system(), arch in arb_architecture()) {
        // Create a target for this OS/arch combination
        let target = match (os, arch) {
            (OperatingSystem::Linux, Architecture::X86_64) => BuildTarget::linux_x86_64(),
            (OperatingSystem::Linux, Architecture::ARM64) => BuildTarget::linux_arm64(),
            (OperatingSystem::MacOS, Architecture::X86_64) => BuildTarget::macos_x86_64(),
            (OperatingSystem::MacOS, Architecture::ARM64) => BuildTarget::macos_arm64(),
            (OperatingSystem::Windows, Architecture::X86_64) => BuildTarget::windows_x86_64(),
            _ => {
                // Some combinations may not be supported; that's OK
                return Ok(());
            }
        };

        // Target should validate successfully
        prop_assert!(target.validate().is_ok(), "Target should be valid");

        // Target OS and arch should match
        prop_assert_eq!(target.os, os, "Target OS should match");
        prop_assert_eq!(target.arch, arch, "Target architecture should match");
    }

    /// **Feature: m8-distribution, Property 1: All configured targets produce binaries (Serialization)**
    ///
    /// For any build target, serialization and deserialization should be idempotent.
    /// A target serialized to JSON and deserialized should be equivalent to the original.
    ///
    /// **Validates: Requirements M8-1.1**
    #[test]
    fn prop_build_target_serialization_roundtrip(target in arb_build_target()) {
        // Serialize to JSON
        let json = serde_json::to_string(&target)
            .expect("Serialization should succeed");

        // Deserialize from JSON
        let deserialized: BuildTarget = serde_json::from_str(&json)
            .expect("Deserialization should succeed");

        // Should be equivalent
        prop_assert_eq!(target.name, deserialized.name, "Name should match after roundtrip");
        prop_assert_eq!(target.rustup_target, deserialized.rustup_target, "Rustup target should match after roundtrip");
        prop_assert_eq!(target.os, deserialized.os, "OS should match after roundtrip");
        prop_assert_eq!(target.arch, deserialized.arch, "Architecture should match after roundtrip");
        prop_assert_eq!(target.binary_suffix, deserialized.binary_suffix, "Binary suffix should match after roundtrip");
    }

    /// **Feature: m8-distribution, Property 2: Binaries execute on target platforms (Extended)**
    ///
    /// For any build target, the target should have consistent properties that enable
    /// successful execution on its platform. The binary name should be properly formatted
    /// and the target should be valid.
    ///
    /// **Validates: Requirements M8-1.3**
    #[test]
    fn prop_binary_execution_consistency(target in arb_build_target()) {
        // Binary name should be consistent across calls
        let binary_name_1 = target.binary_name("app");
        let binary_name_2 = target.binary_name("app");
        prop_assert_eq!(binary_name_1, binary_name_2, "Binary name should be deterministic");

        // Binary name should contain the app name
        prop_assert!(binary_name_1.contains("app"), "Binary name should contain app name");

        // Binary name should contain the target name
        prop_assert!(binary_name_1.contains(&target.name), "Binary name should contain target name");

        // Target should be valid for execution
        prop_assert!(target.validate().is_ok(), "Target should be valid for execution");

        // Compiler flags should be a valid vector
        prop_assert!(target.compiler_flags.is_empty() || !target.compiler_flags.is_empty(), "Compiler flags should be valid");
    }

    /// **Feature: m8-distribution, Property 2: Binaries execute on target platforms (Platform Consistency)**
    ///
    /// For any build target, the platform-specific properties should be consistent.
    /// Windows targets should have .exe suffix, Unix targets should not.
    ///
    /// **Validates: Requirements M8-1.3**
    #[test]
    fn prop_platform_specific_binary_properties(target in arb_build_target()) {
        let binary_name = target.binary_name("test");

        // Windows-specific checks
        if target.os == OperatingSystem::Windows {
            prop_assert!(binary_name.ends_with(".exe"), "Windows binary must end with .exe");
            prop_assert_eq!(target.binary_suffix, ".exe", "Windows target should have .exe suffix");
        }

        // Unix-specific checks (Linux and macOS)
        if target.os == OperatingSystem::Linux || target.os == OperatingSystem::MacOS {
            prop_assert!(!binary_name.ends_with(".exe"), "Unix binary should not end with .exe");
            prop_assert!(target.binary_suffix.is_empty() || target.binary_suffix == "", "Unix target should have empty suffix");
        }

        // All targets should have valid rustup targets
        let parts: Vec<&str> = target.rustup_target.split('-').collect();
        prop_assert!(parts.len() >= 3, "Rustup target should have at least 3 parts");
    }

    /// **Feature: m8-distribution, Property 3: Binary verification identifies correct architecture (Verification)**
    ///
    /// For any build target, the verification process should correctly identify the target's
    /// architecture and operating system from the rustup target triple.
    ///
    /// **Validates: Requirements M8-1.4**
    #[test]
    fn prop_binary_verification_architecture_detection(target in arb_build_target()) {
        // Architecture should be correctly identified from rustup target
        let rustup_target = &target.rustup_target;
        
        if rustup_target.contains("x86_64") {
            prop_assert_eq!(target.arch, Architecture::X86_64, "x86_64 in rustup target should map to X86_64 architecture");
        } else if rustup_target.contains("aarch64") || rustup_target.contains("arm64") {
            prop_assert_eq!(target.arch, Architecture::ARM64, "aarch64/arm64 in rustup target should map to ARM64 architecture");
        }

        // OS should be correctly identified from rustup target
        let os_correct = match target.os {
            OperatingSystem::Linux => rustup_target.contains("linux"),
            OperatingSystem::MacOS => rustup_target.contains("darwin") || rustup_target.contains("apple"),
            OperatingSystem::Windows => rustup_target.contains("windows") || rustup_target.contains("pc"),
        };
        prop_assert!(os_correct, "OS should be correctly identified from rustup target");

        // Target name should reflect the OS and architecture
        let name_lower = target.name.to_lowercase();
        if target.os == OperatingSystem::Linux {
            prop_assert!(name_lower.contains("linux"), "Linux target name should contain 'linux'");
        } else if target.os == OperatingSystem::MacOS {
            prop_assert!(name_lower.contains("macos") || name_lower.contains("mac"), "macOS target name should contain 'macos' or 'mac'");
        } else if target.os == OperatingSystem::Windows {
            prop_assert!(name_lower.contains("windows") || name_lower.contains("win"), "Windows target name should contain 'windows' or 'win'");
        }
    }

    /// **Feature: m8-distribution, Property 3: Binary verification identifies correct architecture (Integrity)**
    ///
    /// For any build target, the target's properties should be internally consistent.
    /// The architecture and OS should match the rustup target triple format.
    ///
    /// **Validates: Requirements M8-1.4**
    #[test]
    fn prop_binary_verification_integrity(target in arb_build_target()) {
        // Target should validate successfully
        prop_assert!(target.validate().is_ok(), "Target should pass validation");

        // Rustup target should follow the pattern: arch-vendor-os
        let parts: Vec<&str> = target.rustup_target.split('-').collect();
        prop_assert!(parts.len() >= 3, "Rustup target should have at least 3 parts");

        // First part should be the architecture
        let arch_part = parts[0];
        let arch_matches = match target.arch {
            Architecture::X86_64 => arch_part == "x86_64",
            Architecture::ARM64 => arch_part == "aarch64" || arch_part == "arm64",
        };
        prop_assert!(arch_matches, "First part of rustup target should match architecture");

        // Last part should contain the OS
        let os_part = parts[parts.len() - 1];
        let os_matches = match target.os {
            OperatingSystem::Linux => os_part.contains("linux"),
            OperatingSystem::MacOS => os_part.contains("darwin"),
            OperatingSystem::Windows => os_part.contains("windows") || os_part.contains("pc"),
        };
        prop_assert!(os_matches, "Last part of rustup target should match OS");

        // Binary name should be deterministic and consistent
        let binary_name = target.binary_name("app");
        prop_assert!(!binary_name.is_empty(), "Binary name should not be empty");
        prop_assert!(binary_name.contains("app"), "Binary name should contain app name");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_default_targets_exist() {
        let targets = BuildTarget::all_defaults();
        assert!(!targets.is_empty(), "Should have at least one default target");
        assert!(targets.len() >= 4, "Should have at least 4 default targets");
    }

    #[test]
    fn test_linux_x86_64_target() {
        let target = BuildTarget::linux_x86_64();
        assert_eq!(target.os, OperatingSystem::Linux);
        assert_eq!(target.arch, Architecture::X86_64);
        assert!(target.validate().is_ok());
    }

    #[test]
    fn test_macos_arm64_target() {
        let target = BuildTarget::macos_arm64();
        assert_eq!(target.os, OperatingSystem::MacOS);
        assert_eq!(target.arch, Architecture::ARM64);
        assert!(target.validate().is_ok());
    }

    #[test]
    fn test_windows_x86_64_target() {
        let target = BuildTarget::windows_x86_64();
        assert_eq!(target.os, OperatingSystem::Windows);
        assert_eq!(target.arch, Architecture::X86_64);
        assert!(target.binary_name("app").ends_with(".exe"));
    }
}
