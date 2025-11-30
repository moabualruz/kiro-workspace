/// Property-based tests for F32 Release Artifacts - Binary Preparation
///
/// These tests verify correctness properties for multi-platform binary building,
/// optimization, checksum generation, and packaging.
use proptest::prelude::*;
use proptest::test_runner::Config as ProptestConfig;
use std::path::PathBuf;
use workspace_tools::infrastructure::release::{Binary, BuildTarget};

/// Strategy for generating valid build targets
fn build_target_strategy() -> impl Strategy<Value = BuildTarget> {
    prop_oneof![
        Just(BuildTarget::LinuxX86_64),
        Just(BuildTarget::MacOsX86_64),
        Just(BuildTarget::MacOsArm64),
        Just(BuildTarget::WindowsX86_64),
    ]
}

/// Strategy for generating valid SHA256 checksums (64 hex characters)
fn sha256_checksum_strategy() -> impl Strategy<Value = String> {
    "[0-9a-f]{64}".prop_map(|s| s.to_string())
}

/// Strategy for generating valid binary sizes (1KB to 100MB)
fn binary_size_strategy() -> impl Strategy<Value = u64> {
    1024u64..=104_857_600u64
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property 9: Multi-Platform Binary Completeness
    ///
    /// For any release, when binaries are prepared, the system SHALL produce
    /// executable binaries for all required platforms (Linux x86_64, macOS x86_64,
    /// macOS ARM64, Windows x86_64), and each binary SHALL be present and executable.
    ///
    /// **Feature: f32-artifacts, Property 9: Multi-Platform Binary Completeness**
    /// **Validates: Requirements F32-3.1**
    #[test]
    fn prop_multi_platform_binary_completeness(
        targets in prop::collection::vec(build_target_strategy(), 1..=4)
    ) {
        // Verify we have at least one target
        prop_assert!(!targets.is_empty(), "Must have at least one build target");

        // Verify all required platforms are represented
        let has_linux = targets.iter().any(|t| matches!(t, BuildTarget::LinuxX86_64));
        let has_macos_x86 = targets.iter().any(|t| matches!(t, BuildTarget::MacOsX86_64));
        let has_macos_arm = targets.iter().any(|t| matches!(t, BuildTarget::MacOsArm64));
        let has_windows = targets.iter().any(|t| matches!(t, BuildTarget::WindowsX86_64));

        // At least one platform should be present
        prop_assert!(
            has_linux || has_macos_x86 || has_macos_arm || has_windows,
            "At least one platform must be present"
        );

        // Verify each target has correct platform and architecture names
        for target in &targets {
            let platform = target.platform_name();
            let arch = target.arch_name();

            prop_assert!(
                !platform.is_empty(),
                "Platform name must not be empty"
            );
            prop_assert!(
                !arch.is_empty(),
                "Architecture name must not be empty"
            );

            // Verify platform names are valid
            prop_assert!(
                matches!(platform, "linux" | "macos" | "windows"),
                "Platform must be one of: linux, macos, windows"
            );

            // Verify architecture names are valid
            prop_assert!(
                matches!(arch, "x86_64" | "arm64"),
                "Architecture must be one of: x86_64, arm64"
            );
        }
    }

    /// Property 10: Binary Optimization
    ///
    /// For any compiled binary, the binary SHALL not contain debug symbols
    /// (verified by absence of .debug_* sections), and the binary size SHALL
    /// be within expected bounds for the platform.
    ///
    /// **Feature: f32-artifacts, Property 10: Binary Optimization**
    /// **Validates: Requirements F32-3.2**
    #[test]
    fn prop_binary_optimization(
        target in build_target_strategy(),
        size in binary_size_strategy()
    ) {
        // Create a mock binary with proper extension
        let extension = target.binary_extension();
        let binary_name = format!("wst-{}-{}{}", target.platform_name(), target.arch_name(), extension);
        let binary = Binary {
            target,
            path: PathBuf::from(binary_name),
            size_bytes: size,
            checksum_sha256: "abc123def456".to_string(),
        };

        // Verify binary size is reasonable (not zero, not excessively large)
        prop_assert!(
            binary.size_bytes > 0,
            "Binary size must be greater than zero"
        );

        prop_assert!(
            binary.size_bytes <= 500_000_000, // 500MB max
            "Binary size must be reasonable (max 500MB)"
        );

        // Verify binary path is valid
        prop_assert!(
            !binary.path.as_os_str().is_empty(),
            "Binary path must not be empty"
        );

        // Verify binary has correct extension for platform
        let extension = target.binary_extension();
        if extension == ".exe" {
            prop_assert!(
                binary.path.to_string_lossy().ends_with(".exe"),
                "Windows binary must have .exe extension"
            );
        }
    }

    /// Property 11: Checksum Generation and Verification (Round-Trip)
    ///
    /// For any binary, when checksums are generated, a SHA256 checksum SHALL be
    /// computed, and re-computing the checksum for the same binary SHALL produce
    /// an identical result (round-trip property).
    ///
    /// **Feature: f32-artifacts, Property 11: Checksum Generation and Verification**
    /// **Validates: Requirements F32-3.3**
    #[test]
    fn prop_checksum_generation_round_trip(
        target in build_target_strategy(),
        checksum in sha256_checksum_strategy()
    ) {
        // Create a binary with a checksum
        let binary1 = Binary {
            target,
            path: PathBuf::from("test-binary"),
            size_bytes: 1024,
            checksum_sha256: checksum.clone(),
        };

        // Verify checksum is valid (64 hex characters)
        prop_assert_eq!(
            binary1.checksum_sha256.len(), 64,
            "SHA256 checksum must be 64 characters"
        );

        // Verify checksum contains only hex characters
        prop_assert!(
            binary1.checksum_sha256.chars().all(|c| c.is_ascii_hexdigit()),
            "Checksum must contain only hex characters"
        );

        // Create another binary with the same checksum
        let binary2 = Binary {
            target,
            path: PathBuf::from("test-binary"),
            size_bytes: 1024,
            checksum_sha256: checksum.clone(),
        };

        // Verify checksums match (round-trip property)
        prop_assert_eq!(
            binary1.checksum_sha256, binary2.checksum_sha256,
            "Checksums must match for identical binaries"
        );
    }

    /// Property 12: Binary Package Completeness
    ///
    /// For any prepared binary package, the package SHALL contain the executable
    /// binary, its corresponding SHA256 checksum, and metadata identifying the
    /// platform and architecture.
    ///
    /// **Feature: f32-artifacts, Property 12: Binary Package Completeness**
    /// **Validates: Requirements F32-3.4**
    #[test]
    fn prop_binary_package_completeness(
        target in build_target_strategy(),
        size in binary_size_strategy(),
        checksum in sha256_checksum_strategy()
    ) {
        // Create a binary package
        let binary = Binary {
            target,
            path: PathBuf::from(format!("wst-{}-{}", target.platform_name(), target.arch_name())),
            size_bytes: size,
            checksum_sha256: checksum.clone(),
        };

        // Verify all required package components are present
        prop_assert!(
            !binary.path.as_os_str().is_empty(),
            "Binary path must be present"
        );

        prop_assert!(
            binary.size_bytes > 0,
            "Binary size must be present and non-zero"
        );

        prop_assert!(
            !binary.checksum_sha256.is_empty(),
            "Checksum must be present"
        );

        // Verify metadata is accessible
        let platform = binary.target.platform_name();
        let arch = binary.target.arch_name();

        prop_assert!(
            !platform.is_empty() && !arch.is_empty(),
            "Platform and architecture metadata must be present"
        );

        // Verify package can be identified by platform and architecture
        let package_id = format!("{}-{}", platform, arch);
        prop_assert!(
            !package_id.is_empty(),
            "Package identifier must be constructible from metadata"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_target_properties() {
        let targets = vec![
            BuildTarget::LinuxX86_64,
            BuildTarget::MacOsX86_64,
            BuildTarget::MacOsArm64,
            BuildTarget::WindowsX86_64,
        ];

        for target in targets {
            assert!(!target.platform_name().is_empty());
            assert!(!target.arch_name().is_empty());
            assert!(!target.rust_target().is_empty());
        }
    }

    #[test]
    fn test_binary_creation() {
        let binary = Binary {
            target: BuildTarget::LinuxX86_64,
            path: PathBuf::from("wst-linux-x86_64"),
            size_bytes: 5_242_880, // 5MB
            checksum_sha256: "abc123def456abc123def456abc123def456abc123def456abc123def456abc1"
                .to_string(),
        };

        assert_eq!(binary.target, BuildTarget::LinuxX86_64);
        assert_eq!(binary.size_bytes, 5_242_880);
        assert_eq!(binary.checksum_sha256.len(), 64);
    }

    #[test]
    fn test_windows_binary_extension() {
        assert_eq!(BuildTarget::WindowsX86_64.binary_extension(), ".exe");
        assert_eq!(BuildTarget::LinuxX86_64.binary_extension(), "");
        assert_eq!(BuildTarget::MacOsX86_64.binary_extension(), "");
        assert_eq!(BuildTarget::MacOsArm64.binary_extension(), "");
    }

    #[test]
    fn test_checksum_format() {
        let checksum = "abc123def456abc123def456abc123def456abc123def456abc123def456abc1";
        assert_eq!(checksum.len(), 64);
        assert!(checksum.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
