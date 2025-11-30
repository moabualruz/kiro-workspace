//! Property-based tests for F25 Build Environment Configuration
//!
//! **Feature: f25-cross-platform, Property 6: Build Environment Configuration**
//! **Validates: Requirements F25-2.3**

use proptest::prelude::*;
use workspace_tools::build::{
    Architecture, BuildEnvironmentConfigurator, BuildTarget, DefaultBuildEnvironmentConfigurator,
    OperatingSystem,
};

/// Strategy for generating valid BuildTarget instances
fn build_target_strategy() -> impl Strategy<Value = BuildTarget> {
    prop_oneof![
        Just(BuildTarget::linux_x86_64()),
        Just(BuildTarget::macos_x86_64()),
        Just(BuildTarget::macos_arm64()),
        Just(BuildTarget::windows_x86_64()),
    ]
}

/// Property 6: Build Environment Configuration
///
/// *For any* set of available toolchains, the build environment SHALL be configured
/// with appropriate compiler flags and linker settings specific to each target platform.
///
/// This property verifies that:
/// 1. Configuration succeeds for all valid targets
/// 2. Configured environment has required environment variables
/// 3. Environment variables match the target platform
/// 4. Configuration is deterministic (same input produces same output)
#[test]
fn prop_build_environment_configuration_succeeds_for_all_targets() {
    let configurator = DefaultBuildEnvironmentConfigurator::new();

    // Test all default targets
    let targets = BuildTarget::all_defaults();

    for target in targets {
        let env = configurator
            .configure(&target)
            .expect("Configuration should succeed for valid targets");

        // Verify environment has required variables
        assert!(
            env.env_vars.contains_key("CARGO_CFG_TARGET_OS"),
            "Environment should have CARGO_CFG_TARGET_OS for target {}",
            target.name
        );
        assert!(
            env.env_vars.contains_key("CARGO_CFG_TARGET_ARCH"),
            "Environment should have CARGO_CFG_TARGET_ARCH for target {}",
            target.name
        );

        // Verify environment variables match target
        let os_value = env.env_vars.get("CARGO_CFG_TARGET_OS").unwrap();
        match target.os {
            OperatingSystem::Linux => assert_eq!(os_value, "linux"),
            OperatingSystem::MacOS => assert_eq!(os_value, "macos"),
            OperatingSystem::Windows => assert_eq!(os_value, "windows"),
        }

        let arch_value = env.env_vars.get("CARGO_CFG_TARGET_ARCH").unwrap();
        match target.arch {
            Architecture::X86_64 => assert_eq!(arch_value, "x86_64"),
            Architecture::ARM64 => assert_eq!(arch_value, "aarch64"),
        }
    }
}

proptest! {
    /// Property test: Configuration is deterministic
    ///
    /// For any valid build target, configuring it twice should produce
    /// identical environments (same variables, same flags, same settings).
    #[test]
    fn prop_configuration_is_deterministic(target in build_target_strategy()) {
        let configurator = DefaultBuildEnvironmentConfigurator::new();

        let env1 = configurator.configure(&target).expect("First configuration should succeed");
        let env2 = configurator.configure(&target).expect("Second configuration should succeed");

        // Verify environments are identical
        assert_eq!(env1.env_vars, env2.env_vars, "Environment variables should be identical");
        assert_eq!(env1.compiler_flags, env2.compiler_flags, "Compiler flags should be identical");
        assert_eq!(
            env1.linker_settings.linker, env2.linker_settings.linker,
            "Linker should be identical"
        );
        assert_eq!(
            env1.linker_settings.linker_flags, env2.linker_settings.linker_flags,
            "Linker flags should be identical"
        );
    }

    /// Property test: Configuration validation passes for configured environments
    ///
    /// For any valid build target, the configured environment should pass validation.
    #[test]
    fn prop_configured_environment_passes_validation(target in build_target_strategy()) {
        let configurator = DefaultBuildEnvironmentConfigurator::new();

        let env = configurator.configure(&target).expect("Configuration should succeed");

        // Validation should pass for configured environment
        assert!(
            configurator.validate(&env).is_ok(),
            "Configured environment should pass validation for target {}",
            target.name
        );
    }

    /// Property test: All targets can be configured
    ///
    /// For any valid build target, configuration should succeed without errors.
    #[test]
    fn prop_all_targets_can_be_configured(target in build_target_strategy()) {
        let configurator = DefaultBuildEnvironmentConfigurator::new();

        let result = configurator.configure(&target);

        assert!(
            result.is_ok(),
            "Configuration should succeed for valid target: {}",
            target.name
        );
    }

    /// Property test: Configured environment has target reference
    ///
    /// For any valid build target, the configured environment should contain
    /// a reference to the original target.
    #[test]
    fn prop_configured_environment_contains_target_reference(target in build_target_strategy()) {
        let configurator = DefaultBuildEnvironmentConfigurator::new();

        let env = configurator.configure(&target).expect("Configuration should succeed");

        assert_eq!(env.target.name, target.name, "Environment should reference the target");
        assert_eq!(
            env.target.rustup_target, target.rustup_target,
            "Environment should reference the correct rustup target"
        );
    }
}

#[test]
fn test_linux_x86_64_configuration() {
    let configurator = DefaultBuildEnvironmentConfigurator::new();
    let target = BuildTarget::linux_x86_64();

    let env = configurator
        .configure(&target)
        .expect("Configuration should succeed");

    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_OS"),
        Some(&"linux".to_string())
    );
    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_ARCH"),
        Some(&"x86_64".to_string())
    );
}

#[test]
fn test_macos_x86_64_configuration() {
    let configurator = DefaultBuildEnvironmentConfigurator::new();
    let target = BuildTarget::macos_x86_64();

    let env = configurator
        .configure(&target)
        .expect("Configuration should succeed");

    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_OS"),
        Some(&"macos".to_string())
    );
    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_ARCH"),
        Some(&"x86_64".to_string())
    );
    // macOS should have compiler flags for version compatibility
    assert!(!env.compiler_flags.is_empty());
}

#[test]
fn test_macos_arm64_configuration() {
    let configurator = DefaultBuildEnvironmentConfigurator::new();
    let target = BuildTarget::macos_arm64();

    let env = configurator
        .configure(&target)
        .expect("Configuration should succeed");

    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_OS"),
        Some(&"macos".to_string())
    );
    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_ARCH"),
        Some(&"aarch64".to_string())
    );
}

#[test]
fn test_windows_x86_64_configuration() {
    let configurator = DefaultBuildEnvironmentConfigurator::new();
    let target = BuildTarget::windows_x86_64();

    let env = configurator
        .configure(&target)
        .expect("Configuration should succeed");

    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_OS"),
        Some(&"windows".to_string())
    );
    assert_eq!(
        env.env_vars.get("CARGO_CFG_TARGET_ENV"),
        Some(&"msvc".to_string())
    );
}
