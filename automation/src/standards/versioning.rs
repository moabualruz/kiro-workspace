use anyhow::{anyhow, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Semantic version for standards files
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl std::fmt::Display for SemanticVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl SemanticVersion {
    /// Parse a semantic version string
    pub fn parse(version_str: &str) -> Result<Self> {
        let re = Regex::new(r"^(\d+)\.(\d+)\.(\d+)$")?;
        let caps = re
            .captures(version_str)
            .ok_or_else(|| anyhow!("Invalid semantic version format: {}", version_str))?;

        Ok(Self {
            major: caps[1].parse()?,
            minor: caps[2].parse()?,
            patch: caps[3].parse()?,
        })
    }



    /// Check if this version is compatible with a requirement
    pub fn is_compatible_with(&self, requirement: &str) -> Result<bool> {
        // Parse requirement like ">= 1.0.0", "^1.0.0", "~1.2.0"
        if requirement.starts_with(">=") {
            let required = SemanticVersion::parse(requirement.trim_start_matches(">= "))?;
            Ok(self >= &required)
        } else if requirement.starts_with("^") {
            // Caret: compatible with version, allows minor and patch updates
            let required = SemanticVersion::parse(requirement.trim_start_matches("^ "))?;
            Ok(self.major == required.major && self >= &required)
        } else if requirement.starts_with("~") {
            // Tilde: allows patch updates only
            let required = SemanticVersion::parse(requirement.trim_start_matches("~ "))?;
            Ok(self.major == required.major && self.minor == required.minor && self >= &required)
        } else if requirement.starts_with("=") {
            let required = SemanticVersion::parse(requirement.trim_start_matches("= "))?;
            Ok(self == &required)
        } else {
            // Exact match by default
            let required = SemanticVersion::parse(requirement)?;
            Ok(self == &required)
        }
    }
}

impl PartialOrd for SemanticVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SemanticVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.major.cmp(&other.major) {
            Ordering::Equal => match self.minor.cmp(&other.minor) {
                Ordering::Equal => self.patch.cmp(&other.patch),
                other => other,
            },
            other => other,
        }
    }
}

/// Standards file metadata with versioning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardsFileMetadata {
    pub version: SemanticVersion,
    pub compatible_with: String,
    pub last_updated: String,
    pub file_path: String,
}

impl StandardsFileMetadata {
    /// Parse metadata from YAML frontmatter
    pub fn parse_from_frontmatter(content: &str) -> Result<Option<Self>> {
        // Check if content starts with ---
        if !content.starts_with("---") {
            return Ok(None);
        }

        // Find the closing ---
        let lines: Vec<&str> = content.lines().collect();
        let mut end_idx = 0;
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.trim() == "---" {
                end_idx = i;
                break;
            }
        }

        if end_idx == 0 {
            return Ok(None);
        }

        // Extract frontmatter
        let frontmatter = lines[1..end_idx].join("\n");

        // Parse YAML-like format
        let mut version = None;
        let mut compatible_with = None;
        let mut last_updated = None;

        for line in frontmatter.lines() {
            if let Some(value) = line.strip_prefix("version:") {
                version = Some(SemanticVersion::parse(value.trim().trim_matches('"'))?);
            } else if let Some(value) = line.strip_prefix("compatible_with:") {
                compatible_with = Some(value.trim().trim_matches('"').to_string());
            } else if let Some(value) = line.strip_prefix("last_updated:") {
                last_updated = Some(value.trim().trim_matches('"').to_string());
            }
        }

        Ok(Some(StandardsFileMetadata {
            version: version.ok_or_else(|| anyhow!("Missing version in frontmatter"))?,
            compatible_with: compatible_with.unwrap_or_else(|| ">= 1.0.0".to_string()),
            last_updated: last_updated.unwrap_or_else(|| "unknown".to_string()),
            file_path: "unknown".to_string(),
        }))
    }
}

/// Conflict between standards
#[derive(Debug, Clone)]
pub struct StandardsConflict {
    pub component: String,
    pub source1: String,
    pub rule1: String,
    pub source2: String,
    pub rule2: String,
    pub severity: ConflictSeverity,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConflictSeverity {
    Warning,
    Error,
}

/// Conflict detector for standards
pub struct ConflictDetector;

impl ConflictDetector {
    /// Detect conflicts between two standards
    pub fn detect_conflict(
        component: &str,
        source1: &str,
        rule1: &str,
        source2: &str,
        rule2: &str,
    ) -> Option<StandardsConflict> {
        // Check if rules are contradictory
        if Self::are_contradictory(rule1, rule2) {
            return Some(StandardsConflict {
                component: component.to_string(),
                source1: source1.to_string(),
                rule1: rule1.to_string(),
                source2: source2.to_string(),
                rule2: rule2.to_string(),
                severity: ConflictSeverity::Error,
            });
        }

        None
    }

    /// Check if two rules are contradictory
    fn are_contradictory(rule1: &str, rule2: &str) -> bool {
        // Simple contradiction detection
        let rule1_lower = rule1.to_lowercase();
        let rule2_lower = rule2.to_lowercase();

        // Check for explicit contradictions
        if (rule1_lower.contains("kebab-case") && rule2_lower.contains("snake_case"))
            || (rule1_lower.contains("snake_case") && rule2_lower.contains("kebab-case"))
        {
            return true;
        }

        if (rule1_lower.contains("camelcase") && rule2_lower.contains("pascalcase"))
            || (rule1_lower.contains("pascalcase") && rule2_lower.contains("camelcase"))
        {
            return true;
        }

        false
    }
}

/// Conflict resolution strategy
#[derive(Debug, Clone)]
pub enum ConflictResolutionStrategy {
    /// Use the most specific rule (language-framework > language > general)
    Precedence,
    /// Use the newer version
    NewerVersion,
    /// Merge compatible rules
    Merge,
    /// Require user choice
    UserChoice,
}

/// Conflict resolver
pub struct ConflictResolver;

impl ConflictResolver {
    /// Resolve a conflict using precedence strategy
    pub fn resolve_by_precedence(source1: &str, source2: &str) -> String {
        // Precedence order: language-framework > language > general
        let specificity1 = Self::calculate_specificity(source1);
        let specificity2 = Self::calculate_specificity(source2);

        if specificity1 > specificity2 {
            source1.to_string()
        } else {
            source2.to_string()
        }
    }

    /// Calculate specificity of a source
    fn calculate_specificity(source: &str) -> u32 {
        if source.contains("project-structures") && source.contains("-") {
            // language-framework specific
            3
        } else if source.contains("project-structures") || source.contains("style-guides") {
            // language specific
            2
        } else {
            // general
            1
        }
    }

    /// Resolve a conflict using version strategy
    pub fn resolve_by_version(
        version1: &SemanticVersion,
        version2: &SemanticVersion,
    ) -> SemanticVersion {
        if version1 > version2 {
            version1.clone()
        } else {
            version2.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semantic_version_parse() {
        let version = SemanticVersion::parse("1.2.3").unwrap();
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 2);
        assert_eq!(version.patch, 3);
    }

    #[test]
    fn test_semantic_version_comparison() {
        let v1 = SemanticVersion::parse("1.2.3").unwrap();
        let v2 = SemanticVersion::parse("1.2.4").unwrap();
        assert!(v1 < v2);
    }

    #[test]
    fn test_semantic_version_compatibility() {
        let version = SemanticVersion::parse("1.2.3").unwrap();
        assert!(version.is_compatible_with(">= 1.0.0").unwrap());
        assert!(!version.is_compatible_with(">= 2.0.0").unwrap());
    }

    #[test]
    fn test_conflict_detection() {
        let conflict = ConflictDetector::detect_conflict(
            "naming",
            "typescript.md",
            "kebab-case",
            "typescript-nestjs.md",
            "snake_case",
        );
        assert!(conflict.is_some());
    }

    #[test]
    fn test_conflict_resolution_precedence() {
        let winner = ConflictResolver::resolve_by_precedence(
            "best-practices/project-structures/typescript-nestjs.md",
            "style-guides/typescript.md",
        );
        assert_eq!(
            winner,
            "best-practices/project-structures/typescript-nestjs.md"
        );
    }
}
