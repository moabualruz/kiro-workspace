//! Version value object - Represents a semantic version.
//!
//! Version is an immutable value object that represents a semantic version
//! in the format MAJOR.MINOR.PATCH.

use std::fmt;

/// Version value object representing a semantic version.
///
/// Version is immutable and compared by value. It ensures that versions
/// follow semantic versioning conventions.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    /// Create a new version
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Version {
            major,
            minor,
            patch,
        }
    }

    /// Parse a version from a string
    ///
    /// # Errors
    ///
    /// Returns an error if the version string is not in the format MAJOR.MINOR.PATCH.
    pub fn parse(value: &str) -> Result<Self, String> {
        let parts: Vec<&str> = value.split('.').collect();
        if parts.len() != 3 {
            return Err("Version must be in format MAJOR.MINOR.PATCH".to_string());
        }

        let major = parts[0]
            .parse::<u32>()
            .map_err(|_| "Invalid major version".to_string())?;
        let minor = parts[1]
            .parse::<u32>()
            .map_err(|_| "Invalid minor version".to_string())?;
        let patch = parts[2]
            .parse::<u32>()
            .map_err(|_| "Invalid patch version".to_string())?;

        Ok(Version {
            major,
            minor,
            patch,
        })
    }

    /// Get the major version
    pub fn major(&self) -> u32 {
        self.major
    }

    /// Get the minor version
    pub fn minor(&self) -> u32 {
        self.minor
    }

    /// Get the patch version
    pub fn patch(&self) -> u32 {
        self.patch
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl AsRef<str> for Version {
    fn as_ref(&self) -> &str {
        // This is a bit of a hack, but we need to return a &str
        // In practice, you'd want to cache this or use a different approach
        Box::leak(self.to_string().into_boxed_str())
    }
}
