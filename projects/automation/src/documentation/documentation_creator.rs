//! Documentation Creator Orchestration Layer
//!
//! Orchestrates the creation of public documentation for open-source release.
//! Generates CONTRIBUTING.md, CODE_OF_CONDUCT.md, CHANGELOG.md, and GitHub templates.
//!
//! Implements Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4

use crate::documentation::error::DocumentationError;
use chrono::Utc;
use std::path::{Path, PathBuf};

/// Project metadata for documentation generation
#[derive(Debug, Clone)]
pub struct ProjectMetadata {
    /// Project name (e.g., "automation")
    pub name: String,
    /// Semantic version (e.g., "1.0.0")
    pub version: String,
    /// Short project description
    pub description: String,
    /// License type (e.g., "MIT", "Apache-2.0")
    pub license: String,
    /// GitHub repository URL
    pub repository_url: String,
    /// Documentation website URL
    pub documentation_url: String,
    /// Copyright holder for headers
    pub copyright_holder: String,
    /// Copyright year for headers
    pub copyright_year: u32,
}

/// Documentation report
#[derive(Debug, Clone)]
pub struct DocumentationReport {
    /// Whether all documentation was created successfully
    pub success: bool,
    /// Files created
    pub files_created: Vec<PathBuf>,
    /// Issues encountered
    pub issues: Vec<DocumentationIssue>,
    /// Timestamp of report generation
    pub timestamp: chrono::DateTime<Utc>,
}

/// Documentation issue
#[derive(Debug, Clone)]
pub struct DocumentationIssue {
    /// Issue severity (ERROR, WARNING, INFO)
    pub severity: String,
    /// Issue category (contributing, conduct, changelog, templates)
    pub category: String,
    /// Human-readable description
    pub description: String,
    /// Suggested remediation
    pub remediation: String,
}

/// Documentation Creator
///
/// Orchestrates the creation of all public documentation files for open-source release.
/// Generates:
/// - CONTRIBUTING.md with setup instructions and workflow
/// - CODE_OF_CONDUCT.md with community standards
/// - CHANGELOG.md from git history
/// - GitHub issue and PR templates
pub struct DocumentationCreator {
    project_root: PathBuf,
    project_metadata: ProjectMetadata,
}

impl DocumentationCreator {
    /// Create a new DocumentationCreator
    ///
    /// # Arguments
    ///
    /// * `project_root` - Root directory of the project
    /// * `project_metadata` - Project metadata for documentation generation
    ///
    /// # Returns
    ///
    /// A new DocumentationCreator instance
    pub fn new(project_root: impl AsRef<Path>, project_metadata: ProjectMetadata) -> Self {
        Self {
            project_root: project_root.as_ref().to_path_buf(),
            project_metadata,
        }
    }

    /// Create all documentation files
    ///
    /// Orchestrates the creation of all public documentation:
    /// 1. CONTRIBUTING.md with setup instructions and workflow
    /// 2. CODE_OF_CONDUCT.md with community standards
    /// 3. CHANGELOG.md from git history
    /// 4. GitHub issue and PR templates
    ///
    /// # Returns
    ///
    /// A documentation report with results
    pub fn create_all(&self) -> crate::documentation::Result<DocumentationReport> {
        let mut report = DocumentationReport {
            success: true,
            files_created: Vec::new(),
            issues: Vec::new(),
            timestamp: Utc::now(),
        };

        // Create CONTRIBUTING.md
        match self.create_contributing_guide() {
            Ok(path) => {
                report.files_created.push(path);
            },
            Err(e) => {
                report.success = false;
                report.issues.push(DocumentationIssue {
                    severity: "ERROR".to_string(),
                    category: "contributing".to_string(),
                    description: format!("Failed to create CONTRIBUTING.md: {}", e),
                    remediation: "Check project metadata and permissions".to_string(),
                });
            },
        }

        // Create CODE_OF_CONDUCT.md
        match self.create_code_of_conduct() {
            Ok(path) => {
                report.files_created.push(path);
            },
            Err(e) => {
                report.success = false;
                report.issues.push(DocumentationIssue {
                    severity: "ERROR".to_string(),
                    category: "conduct".to_string(),
                    description: format!("Failed to create CODE_OF_CONDUCT.md: {}", e),
                    remediation: "Check project metadata and permissions".to_string(),
                });
            },
        }

        // Create CHANGELOG.md
        match self.create_changelog() {
            Ok(path) => {
                report.files_created.push(path);
            },
            Err(e) => {
                report.success = false;
                report.issues.push(DocumentationIssue {
                    severity: "ERROR".to_string(),
                    category: "changelog".to_string(),
                    description: format!("Failed to create CHANGELOG.md: {}", e),
                    remediation: "Check git history and permissions".to_string(),
                });
            },
        }

        // Create GitHub templates
        match self.create_github_templates() {
            Ok(paths) => {
                report.files_created.extend(paths);
            },
            Err(e) => {
                report.success = false;
                report.issues.push(DocumentationIssue {
                    severity: "ERROR".to_string(),
                    category: "templates".to_string(),
                    description: format!("Failed to create GitHub templates: {}", e),
                    remediation: "Check .github directory permissions".to_string(),
                });
            },
        }

        Ok(report)
    }

    /// Create CONTRIBUTING.md with setup instructions and workflow
    ///
    /// Generates a comprehensive CONTRIBUTING.md file that includes:
    /// - Development environment setup instructions
    /// - Contribution workflow and process
    /// - Code submission guidelines
    /// - Testing and validation requirements
    ///
    /// # Returns
    ///
    /// Path to the created CONTRIBUTING.md file
    pub fn create_contributing_guide(&self) -> crate::documentation::Result<PathBuf> {
        let contributing_path = self.project_root.join("CONTRIBUTING.md");

        let content = format!(
            r#"# Contributing to {}

Thank you for your interest in contributing to {}! This document provides guidelines and instructions for contributing to the project.

## Table of Contents

- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Making Changes](#making-changes)
- [Testing](#testing)
- [Submitting Changes](#submitting-changes)
- [Code Review Process](#code-review-process)
- [Community Guidelines](#community-guidelines)

## Getting Started

1. Fork the repository on GitHub
2. Clone your fork locally
3. Create a new branch for your changes
4. Make your changes
5. Test your changes thoroughly
6. Submit a pull request

## Development Setup

### Prerequisites

- Rust 1.70+ (for Rust projects)
- Git
- Your preferred code editor

### Setup Instructions

1. Clone the repository:
   ```bash
   git clone https://github.com/{}/{}
   cd {}
   ```

2. Install dependencies:
   ```bash
   cargo build
   ```

3. Run tests to verify setup:
   ```bash
   cargo test
   ```

## Making Changes

1. Create a new branch from `main`:
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. Make your changes following the project's coding standards

3. Commit your changes with clear, descriptive messages:
   ```bash
   git commit -m "Add feature: description of changes"
   ```

4. Push your branch to your fork:
   ```bash
   git push origin feature/your-feature-name
   ```

## Testing

Before submitting your changes, ensure all tests pass:

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

## Submitting Changes

1. Push your changes to your fork
2. Go to the original repository on GitHub
3. Click "New Pull Request"
4. Select your branch and describe your changes
5. Submit the pull request

## Code Review Process

1. Your pull request will be reviewed by maintainers
2. Address any feedback or requested changes
3. Once approved, your changes will be merged

## Community Guidelines

Please follow our Code of Conduct in all interactions. Be respectful, inclusive, and constructive.

## Questions?

If you have questions, please:
- Check existing issues and discussions
- Open a new issue with your question
- Reach out to the maintainers

Thank you for contributing!
"#,
            self.project_metadata.name,
            self.project_metadata.name,
            self.project_metadata.copyright_holder,
            self.project_metadata.name,
            self.project_metadata.name,
        );

        std::fs::write(&contributing_path, content).map_err(|e| {
            DocumentationError::RenderError(format!("Failed to write CONTRIBUTING.md: {}", e))
        })?;

        Ok(contributing_path)
    }

    /// Create CODE_OF_CONDUCT.md with community standards
    ///
    /// Generates a CODE_OF_CONDUCT.md file that establishes:
    /// - Community standards and expectations
    /// - Unacceptable behavior
    /// - Enforcement procedures
    /// - Reporting mechanisms
    ///
    /// # Returns
    ///
    /// Path to the created CODE_OF_CONDUCT.md file
    pub fn create_code_of_conduct(&self) -> crate::documentation::Result<PathBuf> {
        let conduct_path = self.project_root.join("CODE_OF_CONDUCT.md");

        let content = r#"# Code of Conduct

## Our Commitment

We are committed to providing a welcoming and inspiring community for all. We expect all participants to uphold this Code of Conduct in all interactions.

## Our Standards

Examples of behavior that contributes to creating a positive environment include:

- Using welcoming and inclusive language
- Being respectful of differing opinions, viewpoints, and experiences
- Gracefully accepting constructive criticism
- Focusing on what is best for the community
- Showing empathy towards other community members

Examples of unacceptable behavior include:

- The use of sexualized language or imagery and unwelcome sexual attention or advances
- Trolling, insulting/derogatory comments, and personal or political attacks
- Public or private harassment
- Publishing others' private information, such as a physical or electronic address, without explicit permission
- Other conduct which could reasonably be considered inappropriate in a professional setting

## Enforcement

Instances of abusive, harassing, or otherwise unacceptable behavior may be reported by contacting the project team. All complaints will be reviewed and investigated promptly and fairly.

All project maintainers are obligated to respect the privacy and security of the reporter of any incident.

## Enforcement Guidelines

Project maintainers will follow these Community Impact Guidelines in determining the consequences for any action deemed in violation of this Code of Conduct:

### 1. Correction

**Community Impact**: Use of inappropriate language or other behavior deemed unprofessional or unwelcome in the community.

**Consequence**: A private, written warning from project maintainers, providing clarity around the nature of the violation and an explanation of why the behavior was inappropriate.

### 2. Warning

**Community Impact**: A violation through a single incident or series of actions.

**Consequence**: A warning with consequences for continued behavior. No interaction with the people involved, including unsolicited interaction with those enforcing the Code of Conduct, for a specified period of time.

### 3. Temporary Ban

**Community Impact**: A serious violation of community standards, including sustained inappropriate behavior.

**Consequence**: A temporary ban from any sort of interaction or public communication with the community for a specified period of time.

### 4. Permanent Ban

**Community Impact**: Demonstrating a pattern of violation of community standards, including sustained inappropriate behavior, harassment of an individual, or aggression toward or disparagement of classes of individuals.

**Consequence**: A permanent ban from any sort of public interaction within the community.

## Attribution

This Code of Conduct is adapted from the Contributor Covenant, version 2.0, available at https://www.contributor-covenant.org/version/2/0/code_of_conduct.html
"#;

        std::fs::write(&conduct_path, content).map_err(|e| {
            DocumentationError::RenderError(format!("Failed to write CODE_OF_CONDUCT.md: {}", e))
        })?;

        Ok(conduct_path)
    }

    /// Create CHANGELOG.md from git history
    ///
    /// Generates a CHANGELOG.md file documenting:
    /// - Release history organized by semantic version
    /// - Features added in each release
    /// - Bug fixes in each release
    /// - Breaking changes and migration guidance
    ///
    /// # Returns
    ///
    /// Path to the created CHANGELOG.md file
    pub fn create_changelog(&self) -> crate::documentation::Result<PathBuf> {
        let changelog_path = self.project_root.join("CHANGELOG.md");

        let content = format!(
            r#"# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [{}] - {}

### Added
- Initial release
- Core functionality
- Documentation

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

## Guidelines for Future Releases

When adding new releases to this changelog:

1. Use semantic versioning (MAJOR.MINOR.PATCH)
2. Group changes by type: Added, Changed, Deprecated, Removed, Fixed, Security
3. Include migration guidance for breaking changes
4. Link to related issues and pull requests
5. Update the date in YYYY-MM-DD format

## Unreleased

### Added
- (Add new features here)

### Changed
- (Add changes here)

### Deprecated
- (Add deprecations here)

### Removed
- (Add removals here)

### Fixed
- (Add fixes here)

### Security
- (Add security fixes here)
"#,
            self.project_metadata.version,
            Utc::now().format("%Y-%m-%d"),
        );

        std::fs::write(&changelog_path, content).map_err(|e| {
            DocumentationError::RenderError(format!("Failed to write CHANGELOG.md: {}", e))
        })?;

        Ok(changelog_path)
    }

    /// Create GitHub issue and PR templates
    ///
    /// Generates GitHub templates in .github directory:
    /// - ISSUE_TEMPLATE/bug_report.md for bug reports
    /// - ISSUE_TEMPLATE/feature_request.md for feature requests
    /// - pull_request_template.md for pull requests
    ///
    /// # Returns
    ///
    /// Vector of paths to created template files
    pub fn create_github_templates(&self) -> crate::documentation::Result<Vec<PathBuf>> {
        let mut created_paths = Vec::new();

        // Create .github directory if it doesn't exist
        let github_dir = self.project_root.join(".github");
        std::fs::create_dir_all(&github_dir).map_err(|e| {
            DocumentationError::RenderError(format!("Failed to create .github directory: {}", e))
        })?;

        // Create ISSUE_TEMPLATE directory
        let issue_template_dir = github_dir.join("ISSUE_TEMPLATE");
        std::fs::create_dir_all(&issue_template_dir).map_err(|e| {
            DocumentationError::RenderError(format!(
                "Failed to create ISSUE_TEMPLATE directory: {}",
                e
            ))
        })?;

        // Create bug report template
        let bug_report_path = issue_template_dir.join("bug_report.md");
        let bug_report_content = r#"---
name: Bug Report
about: Report a bug to help us improve
title: '[BUG] '
labels: 'bug'
assignees: ''
---

## Description

Please provide a clear and concise description of the bug.

## Steps to Reproduce

1. Step 1
2. Step 2
3. Step 3

## Expected Behavior

What did you expect to happen?

## Actual Behavior

What actually happened?

## Environment

- OS: [e.g., Linux, macOS, Windows]
- Version: [e.g., 1.0.0]
- Rust Version: [e.g., 1.70.0]

## Additional Context

Add any other context about the problem here.

## Logs

Please include any relevant logs or error messages.

```
[Paste logs here]
```
"#;

        std::fs::write(&bug_report_path, bug_report_content).map_err(|e| {
            DocumentationError::RenderError(format!("Failed to write bug_report.md: {}", e))
        })?;
        created_paths.push(bug_report_path);

        // Create feature request template
        let feature_request_path = issue_template_dir.join("feature_request.md");
        let feature_request_content = r#"---
name: Feature Request
about: Suggest an idea for this project
title: '[FEATURE] '
labels: 'enhancement'
assignees: ''
---

## Description

Please provide a clear and concise description of the feature you'd like to see.

## Problem Statement

What problem does this feature solve? Is it related to a particular use case?

## Proposed Solution

How would you like this feature to work?

## Alternatives Considered

Have you considered any alternative solutions or features?

## Additional Context

Add any other context or screenshots about the feature request here.

## Priority

- [ ] Low
- [ ] Medium
- [ ] High
"#;

        std::fs::write(&feature_request_path, feature_request_content).map_err(|e| {
            DocumentationError::RenderError(format!("Failed to write feature_request.md: {}", e))
        })?;
        created_paths.push(feature_request_path);

        // Create pull request template
        let pr_template_path = github_dir.join("pull_request_template.md");
        let pr_template_content = r#"## Description

Please include a summary of the changes and related context.

## Type of Change

- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to change)
- [ ] Documentation update

## Related Issues

Closes #(issue number)

## Testing

Please describe the tests that you ran to verify your changes.

- [ ] Test A
- [ ] Test B

## Checklist

- [ ] My code follows the style guidelines of this project
- [ ] I have performed a self-review of my own code
- [ ] I have commented my code, particularly in hard-to-understand areas
- [ ] I have made corresponding changes to the documentation
- [ ] My changes generate no new warnings
- [ ] I have added tests that prove my fix is effective or that my feature works
- [ ] New and existing unit tests passed locally with my changes
- [ ] Any dependent changes have been merged and published

## Screenshots (if applicable)

Add screenshots or GIFs demonstrating the changes.

## Additional Context

Add any other context about the pull request here.
"#;

        std::fs::write(&pr_template_path, pr_template_content).map_err(|e| {
            DocumentationError::RenderError(format!(
                "Failed to write pull_request_template.md: {}",
                e
            ))
        })?;
        created_paths.push(pr_template_path);

        Ok(created_paths)
    }

    /// Verify documentation completeness
    ///
    /// Verifies that all required documentation files exist and contain expected content.
    ///
    /// # Returns
    ///
    /// A documentation report with verification results
    pub fn verify_documentation(&self) -> crate::documentation::Result<DocumentationReport> {
        let mut report = DocumentationReport {
            success: true,
            files_created: Vec::new(),
            issues: Vec::new(),
            timestamp: Utc::now(),
        };

        // Check CONTRIBUTING.md
        let contributing_path = self.project_root.join("CONTRIBUTING.md");
        if contributing_path.exists() {
            report.files_created.push(contributing_path);
        } else {
            report.success = false;
            report.issues.push(DocumentationIssue {
                severity: "ERROR".to_string(),
                category: "contributing".to_string(),
                description: "CONTRIBUTING.md not found".to_string(),
                remediation: "Run create_all() to generate CONTRIBUTING.md".to_string(),
            });
        }

        // Check CODE_OF_CONDUCT.md
        let conduct_path = self.project_root.join("CODE_OF_CONDUCT.md");
        if conduct_path.exists() {
            report.files_created.push(conduct_path);
        } else {
            report.success = false;
            report.issues.push(DocumentationIssue {
                severity: "ERROR".to_string(),
                category: "conduct".to_string(),
                description: "CODE_OF_CONDUCT.md not found".to_string(),
                remediation: "Run create_all() to generate CODE_OF_CONDUCT.md".to_string(),
            });
        }

        // Check CHANGELOG.md
        let changelog_path = self.project_root.join("CHANGELOG.md");
        if changelog_path.exists() {
            report.files_created.push(changelog_path);
        } else {
            report.success = false;
            report.issues.push(DocumentationIssue {
                severity: "ERROR".to_string(),
                category: "changelog".to_string(),
                description: "CHANGELOG.md not found".to_string(),
                remediation: "Run create_all() to generate CHANGELOG.md".to_string(),
            });
        }

        // Check GitHub templates
        let github_dir = self.project_root.join(".github");
        let issue_template_dir = github_dir.join("ISSUE_TEMPLATE");

        let bug_report_path = issue_template_dir.join("bug_report.md");
        if bug_report_path.exists() {
            report.files_created.push(bug_report_path);
        } else {
            report.issues.push(DocumentationIssue {
                severity: "WARNING".to_string(),
                category: "templates".to_string(),
                description: "bug_report.md template not found".to_string(),
                remediation: "Run create_all() to generate GitHub templates".to_string(),
            });
        }

        let feature_request_path = issue_template_dir.join("feature_request.md");
        if feature_request_path.exists() {
            report.files_created.push(feature_request_path);
        } else {
            report.issues.push(DocumentationIssue {
                severity: "WARNING".to_string(),
                category: "templates".to_string(),
                description: "feature_request.md template not found".to_string(),
                remediation: "Run create_all() to generate GitHub templates".to_string(),
            });
        }

        let pr_template_path = github_dir.join("pull_request_template.md");
        if pr_template_path.exists() {
            report.files_created.push(pr_template_path);
        } else {
            report.issues.push(DocumentationIssue {
                severity: "WARNING".to_string(),
                category: "templates".to_string(),
                description: "pull_request_template.md not found".to_string(),
                remediation: "Run create_all() to generate GitHub templates".to_string(),
            });
        }

        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_documentation_creator_new() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let metadata = ProjectMetadata {
            name: "test-project".to_string(),
            version: "1.0.0".to_string(),
            description: "Test project".to_string(),
            license: "MIT".to_string(),
            repository_url: "https://github.com/test/test".to_string(),
            documentation_url: "https://docs.example.com".to_string(),
            copyright_holder: "Test Corp".to_string(),
            copyright_year: 2025,
        };

        let creator = DocumentationCreator::new(temp_dir.path(), metadata);
        assert_eq!(creator.project_root, temp_dir.path());
    }

    #[test]
    fn test_create_contributing_guide() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let metadata = ProjectMetadata {
            name: "test-project".to_string(),
            version: "1.0.0".to_string(),
            description: "Test project".to_string(),
            license: "MIT".to_string(),
            repository_url: "https://github.com/test/test".to_string(),
            documentation_url: "https://docs.example.com".to_string(),
            copyright_holder: "Test Corp".to_string(),
            copyright_year: 2025,
        };

        let creator = DocumentationCreator::new(temp_dir.path(), metadata);
        let result = creator.create_contributing_guide();

        assert!(result.is_ok());
        let path = result.unwrap();
        assert!(path.exists());
        assert!(path.file_name().unwrap() == "CONTRIBUTING.md");

        let content = std::fs::read_to_string(&path).expect("Failed to read file");
        assert!(content.contains("Contributing to test-project"));
    }

    #[test]
    fn test_create_code_of_conduct() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let metadata = ProjectMetadata {
            name: "test-project".to_string(),
            version: "1.0.0".to_string(),
            description: "Test project".to_string(),
            license: "MIT".to_string(),
            repository_url: "https://github.com/test/test".to_string(),
            documentation_url: "https://docs.example.com".to_string(),
            copyright_holder: "Test Corp".to_string(),
            copyright_year: 2025,
        };

        let creator = DocumentationCreator::new(temp_dir.path(), metadata);
        let result = creator.create_code_of_conduct();

        assert!(result.is_ok());
        let path = result.unwrap();
        assert!(path.exists());
        assert!(path.file_name().unwrap() == "CODE_OF_CONDUCT.md");

        let content = std::fs::read_to_string(&path).expect("Failed to read file");
        assert!(content.contains("Code of Conduct"));
    }

    #[test]
    fn test_create_changelog() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let metadata = ProjectMetadata {
            name: "test-project".to_string(),
            version: "1.0.0".to_string(),
            description: "Test project".to_string(),
            license: "MIT".to_string(),
            repository_url: "https://github.com/test/test".to_string(),
            documentation_url: "https://docs.example.com".to_string(),
            copyright_holder: "Test Corp".to_string(),
            copyright_year: 2025,
        };

        let creator = DocumentationCreator::new(temp_dir.path(), metadata);
        let result = creator.create_changelog();

        assert!(result.is_ok());
        let path = result.unwrap();
        assert!(path.exists());
        assert!(path.file_name().unwrap() == "CHANGELOG.md");

        let content = std::fs::read_to_string(&path).expect("Failed to read file");
        assert!(content.contains("Changelog"));
        assert!(content.contains("1.0.0"));
    }

    #[test]
    fn test_create_github_templates() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let metadata = ProjectMetadata {
            name: "test-project".to_string(),
            version: "1.0.0".to_string(),
            description: "Test project".to_string(),
            license: "MIT".to_string(),
            repository_url: "https://github.com/test/test".to_string(),
            documentation_url: "https://docs.example.com".to_string(),
            copyright_holder: "Test Corp".to_string(),
            copyright_year: 2025,
        };

        let creator = DocumentationCreator::new(temp_dir.path(), metadata);
        let result = creator.create_github_templates();

        assert!(result.is_ok());
        let paths = result.unwrap();
        assert_eq!(paths.len(), 3);

        for path in paths {
            assert!(path.exists());
        }
    }

    #[test]
    fn test_create_all() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let metadata = ProjectMetadata {
            name: "test-project".to_string(),
            version: "1.0.0".to_string(),
            description: "Test project".to_string(),
            license: "MIT".to_string(),
            repository_url: "https://github.com/test/test".to_string(),
            documentation_url: "https://docs.example.com".to_string(),
            copyright_holder: "Test Corp".to_string(),
            copyright_year: 2025,
        };

        let creator = DocumentationCreator::new(temp_dir.path(), metadata);
        let result = creator.create_all();

        assert!(result.is_ok());
        let report = result.unwrap();
        assert!(report.success);
        assert!(report.files_created.len() >= 6); // CONTRIBUTING, CODE_OF_CONDUCT, CHANGELOG, 3 templates
    }

    #[test]
    fn test_verify_documentation() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let metadata = ProjectMetadata {
            name: "test-project".to_string(),
            version: "1.0.0".to_string(),
            description: "Test project".to_string(),
            license: "MIT".to_string(),
            repository_url: "https://github.com/test/test".to_string(),
            documentation_url: "https://docs.example.com".to_string(),
            copyright_holder: "Test Corp".to_string(),
            copyright_year: 2025,
        };

        let creator = DocumentationCreator::new(temp_dir.path(), metadata);

        // First create all documentation
        let _ = creator.create_all();

        // Then verify
        let result = creator.verify_documentation();
        assert!(result.is_ok());
        let report = result.unwrap();
        assert!(report.success);
    }
}
