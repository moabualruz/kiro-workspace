//! Cross-platform build support for compiling to multiple target platforms.
//!
//! This module provides types and utilities for configuring and managing
//! cross-platform builds targeting Linux, macOS, and Windows.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

/// Supported operating systems for cross-platform builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OperatingSystem {
    /// Linux operating system
    Linux,
    /// macOS operating system
    MacOS,
    /// Windows operating system
    Windows,
}

impl fmt::Display for OperatingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OperatingSystem::Linux => write!(f, "linux"),
            OperatingSystem::MacOS => write!(f, "macos"),
            OperatingSystem::Windows => write!(f, "windows"),
        }
    }
}

/// Supported CPU architectures for cross-platform builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Architecture {
    /// x86_64 (64-bit Intel/AMD)
    X86_64,
    /// ARM64 (Apple Silicon, ARM64v8)
    ARM64,
}

impl fmt::Display for Architecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Architecture::X86_64 => write!(f, "x86_64"),
            Architecture::ARM64 => write!(f, "arm64"),
        }
    }
}

/// A build target representing a specific platform and architecture combination.
///
/// Each build target corresponds to a Rust toolchain target triple that can be
/// installed via rustup (e.g., x86_64-unknown-linux-gnu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildTarget {
    /// Human-readable name for the target (e.g., "linux-x86_64")
    pub name: String,

    /// Rust toolchain target triple (e.g., "x86_64-unknown-linux-gnu")
    pub rustup_target: String,

    /// Operating system for this target
    pub os: OperatingSystem,

    /// CPU architecture for this target
    pub arch: Architecture,

    /// Binary file suffix (e.g., ".exe" for Windows, "" for Unix)
    pub binary_suffix: String,

    /// Platform-specific compiler flags
    pub compiler_flags: Vec<String>,
}

impl BuildTarget {
    /// Creates a new build target.
    pub fn new(
        name: String,
        rustup_target: String,
        os: OperatingSystem,
        arch: Architecture,
        binary_suffix: String,
        compiler_flags: Vec<String>,
    ) -> Self {
        Self {
            name,
            rustup_target,
            os,
            arch,
            binary_suffix,
            compiler_flags,
        }
    }

    /// Creates a Linux x86_64 build target.
    pub fn linux_x86_64() -> Self {
        Self {
            name: "linux-x86_64".to_string(),
            rustup_target: "x86_64-unknown-linux-gnu".to_string(),
            os: OperatingSystem::Linux,
            arch: Architecture::X86_64,
            binary_suffix: String::new(),
            compiler_flags: vec![],
        }
    }

    /// Creates a macOS x86_64 build target.
    pub fn macos_x86_64() -> Self {
        Self {
            name: "macos-x86_64".to_string(),
            rustup_target: "x86_64-apple-darwin".to_string(),
            os: OperatingSystem::MacOS,
            arch: Architecture::X86_64,
            binary_suffix: String::new(),
            compiler_flags: vec![],
        }
    }

    /// Creates a macOS ARM64 build target.
    pub fn macos_arm64() -> Self {
        Self {
            name: "macos-arm64".to_string(),
            rustup_target: "aarch64-apple-darwin".to_string(),
            os: OperatingSystem::MacOS,
            arch: Architecture::ARM64,
            binary_suffix: String::new(),
            compiler_flags: vec![],
        }
    }

    /// Creates a Windows x86_64 build target.
    pub fn windows_x86_64() -> Self {
        Self {
            name: "windows-x86_64".to_string(),
            rustup_target: "x86_64-pc-windows-msvc".to_string(),
            os: OperatingSystem::Windows,
            arch: Architecture::X86_64,
            binary_suffix: ".exe".to_string(),
            compiler_flags: vec![],
        }
    }

    /// Returns the default set of all supported build targets.
    pub fn all_defaults() -> Vec<Self> {
        vec![
            Self::linux_x86_64(),
            Self::macos_x86_64(),
            Self::macos_arm64(),
            Self::windows_x86_64(),
        ]
    }

    /// Validates that the rustup_target is a valid Rust toolchain identifier.
    ///
    /// # Returns
    ///
    /// `Ok(())` if the target is valid, `Err` with a descriptive message otherwise.
    pub fn validate(&self) -> Result<(), String> {
        // Valid Rust toolchain targets follow the pattern: {arch}-{vendor}-{os}[-{env}]
        // Examples: x86_64-unknown-linux-gnu, x86_64-apple-darwin, aarch64-apple-darwin, x86_64-pc-windows-msvc

        let parts: Vec<&str> = self.rustup_target.split('-').collect();

        if parts.len() < 3 {
            return Err(format!(
                "Invalid rustup target '{}': must have at least 3 parts separated by '-' (arch-vendor-os)",
                self.rustup_target
            ));
        }

        // Validate architecture part
        let arch_str = parts[0];
        match arch_str {
            "x86_64" | "aarch64" | "i686" | "arm" => {},
            _ => {
                return Err(format!(
                    "Invalid architecture '{}' in rustup target '{}': expected x86_64, aarch64, i686, or arm",
                    arch_str, self.rustup_target
                ));
            },
        }

        // Validate OS part (third component)
        let os_str = parts[2];
        match os_str {
            "linux" | "darwin" | "windows" | "apple" => {},
            _ => {
                return Err(format!(
                    "Invalid OS '{}' in rustup target '{}': expected linux, darwin, windows, or apple",
                    os_str, self.rustup_target
                ));
            },
        }

        Ok(())
    }

    /// Generates a binary name for this target with the given base name.
    ///
    /// # Arguments
    ///
    /// * `base_name` - The base name of the binary (e.g., "automation")
    ///
    /// # Returns
    ///
    /// A binary name following the convention: `{base_name}-{platform}-{arch}{suffix}`
    pub fn binary_name(&self, base_name: &str) -> String {
        format!(
            "{}-{}-{}{}",
            base_name, self.os, self.arch, self.binary_suffix
        )
    }
}

impl fmt::Display for BuildTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.rustup_target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operating_system_display() {
        assert_eq!(OperatingSystem::Linux.to_string(), "linux");
        assert_eq!(OperatingSystem::MacOS.to_string(), "macos");
        assert_eq!(OperatingSystem::Windows.to_string(), "windows");
    }

    #[test]
    fn test_architecture_display() {
        assert_eq!(Architecture::X86_64.to_string(), "x86_64");
        assert_eq!(Architecture::ARM64.to_string(), "arm64");
    }

    #[test]
    fn test_build_target_creation() {
        let target = BuildTarget::linux_x86_64();
        assert_eq!(target.name, "linux-x86_64");
        assert_eq!(target.rustup_target, "x86_64-unknown-linux-gnu");
        assert_eq!(target.os, OperatingSystem::Linux);
        assert_eq!(target.arch, Architecture::X86_64);
        assert_eq!(target.binary_suffix, "");
    }

    #[test]
    fn test_build_target_validation_valid() {
        let target = BuildTarget::linux_x86_64();
        assert!(target.validate().is_ok());

        let target = BuildTarget::macos_x86_64();
        assert!(target.validate().is_ok());

        let target = BuildTarget::macos_arm64();
        assert!(target.validate().is_ok());

        let target = BuildTarget::windows_x86_64();
        assert!(target.validate().is_ok());
    }

    #[test]
    fn test_build_target_validation_invalid_too_few_parts() {
        let target = BuildTarget::new(
            "invalid".to_string(),
            "x86_64-linux".to_string(),
            OperatingSystem::Linux,
            Architecture::X86_64,
            String::new(),
            vec![],
        );
        assert!(target.validate().is_err());
    }

    #[test]
    fn test_build_target_validation_invalid_architecture() {
        let target = BuildTarget::new(
            "invalid".to_string(),
            "invalid-unknown-linux-gnu".to_string(),
            OperatingSystem::Linux,
            Architecture::X86_64,
            String::new(),
            vec![],
        );
        assert!(target.validate().is_err());
    }

    #[test]
    fn test_build_target_validation_invalid_os() {
        let target = BuildTarget::new(
            "invalid".to_string(),
            "x86_64-unknown-invalid".to_string(),
            OperatingSystem::Linux,
            Architecture::X86_64,
            String::new(),
            vec![],
        );
        assert!(target.validate().is_err());
    }

    #[test]
    fn test_binary_name_generation() {
        let target = BuildTarget::linux_x86_64();
        assert_eq!(target.binary_name("automation"), "automation-linux-x86_64");

        let target = BuildTarget::windows_x86_64();
        assert_eq!(
            target.binary_name("automation"),
            "automation-windows-x86_64.exe"
        );

        let target = BuildTarget::macos_arm64();
        assert_eq!(target.binary_name("automation"), "automation-macos-arm64");
    }

    #[test]
    fn test_all_defaults() {
        let targets = BuildTarget::all_defaults();
        assert_eq!(targets.len(), 4);

        let names: Vec<&str> = targets.iter().map(|t| t.name.as_str()).collect();
        assert!(names.contains(&"linux-x86_64"));
        assert!(names.contains(&"macos-x86_64"));
        assert!(names.contains(&"macos-arm64"));
        assert!(names.contains(&"windows-x86_64"));
    }

    #[test]
    fn test_serialization_deserialization() {
        let target = BuildTarget::linux_x86_64();
        let json = serde_json::to_string(&target).expect("serialization failed");
        let deserialized: BuildTarget =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(target.name, deserialized.name);
        assert_eq!(target.rustup_target, deserialized.rustup_target);
        assert_eq!(target.os, deserialized.os);
        assert_eq!(target.arch, deserialized.arch);
    }
}
