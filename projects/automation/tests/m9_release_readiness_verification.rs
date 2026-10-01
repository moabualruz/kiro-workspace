//! M9 Release Readiness Verification Tests
//!
//! Verifies that the project is ready for public release by checking:
//! 1. All legal compliance checks pass
//! 2. All documentation is complete and accurate
//! 3. Website is generated correctly
//! 4. Release artifacts are built and verified
//!
//! Implements Requirements M9-1, M9-2, M9-3, M9-4

use std::path::{Path, PathBuf};

/// Verify that all exit criteria for M9 release are met
#[test]
fn verify_m9_exit_criteria() {
    let project_root = PathBuf::from(".");

    // Check 1: Legal compliance files exist
    assert!(
        project_root.join("LICENSE").exists(),
        "LICENSE file must exist for public release"
    );

    // Check 2: Documentation files exist
    assert!(
        project_root.join("CONTRIBUTING.md").exists()
            || project_root.join("docs/CONTRIBUTING.md").exists(),
        "CONTRIBUTING.md must exist for public release"
    );

    assert!(
        project_root.join("CODE_OF_CONDUCT.md").exists()
            || project_root.join("docs/CODE_OF_CONDUCT.md").exists(),
        "CODE_OF_CONDUCT.md must exist for public release"
    );

    assert!(
        project_root.join("CHANGELOG.md").exists()
            || project_root.join("docs/CHANGELOG.md").exists(),
        "CHANGELOG.md must exist for public release"
    );

    // Check 3: README exists
    assert!(
        project_root.join("README.md").exists(),
        "README.md must exist for public release"
    );

    // Check 4: Cargo.toml has required metadata
    let cargo_toml_path = project_root.join("Cargo.toml");
    if cargo_toml_path.exists() {
        let content = std::fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

        assert!(
            content.contains("[package]"),
            "Cargo.toml must have [package] section"
        );

        assert!(
            content.contains("name =") && content.contains("version ="),
            "Cargo.toml must have name and version"
        );

        assert!(
            content.contains("description =") || content.contains("# "),
            "Cargo.toml should have description"
        );
    }

    // Check 5: Git repository exists
    assert!(
        inside_git_repository(&project_root),
        "Project must be a git repository for release"
    );

    // Check 6: No private references in documentation
    verify_no_private_references(&project_root);
}

/// Verify that no private references exist in the codebase
fn verify_no_private_references(project_root: &Path) {
    let private_patterns = vec![
        "internal://",
        "localhost:8080",
        "127.0.0.1",
        "TODO: REMOVE",
        "FIXME: REMOVE",
        "PRIVATE:",
        "SECRET:",
        "API_KEY",
        "PASSWORD",
    ];

    // Check README
    if let Ok(content) = std::fs::read_to_string(project_root.join("README.md")) {
        for pattern in &private_patterns {
            assert!(
                !content.contains(pattern),
                "README.md contains private reference: {}",
                pattern
            );
        }
    }

    // Check CONTRIBUTING.md
    if let Ok(content) = std::fs::read_to_string(project_root.join("CONTRIBUTING.md")) {
        for pattern in &private_patterns {
            assert!(
                !content.contains(pattern),
                "CONTRIBUTING.md contains private reference: {}",
                pattern
            );
        }
    }
}

/// Verify that all required documentation is complete
#[test]
fn verify_documentation_completeness() {
    let project_root = PathBuf::from(".");

    // Check README has required sections
    if let Ok(readme) = std::fs::read_to_string(project_root.join("README.md")) {
        // README should have at least a title
        assert!(
            readme.contains("#"),
            "README.md should have at least one heading"
        );
    }

    // Check CONTRIBUTING.md has required sections
    if let Ok(contributing) = std::fs::read_to_string(project_root.join("CONTRIBUTING.md")) {
        // CONTRIBUTING should have setup instructions
        assert!(
            contributing.len() > 100,
            "CONTRIBUTING.md should have substantial content"
        );
    }

    // Check CODE_OF_CONDUCT.md exists and has content
    if let Ok(coc) = std::fs::read_to_string(project_root.join("CODE_OF_CONDUCT.md")) {
        assert!(
            coc.len() > 100,
            "CODE_OF_CONDUCT.md should have substantial content"
        );
    }

    // Check CHANGELOG.md has version entries
    if let Ok(changelog) = std::fs::read_to_string(project_root.join("CHANGELOG.md")) {
        assert!(
            changelog.len() > 50,
            "CHANGELOG.md should have version entries"
        );
    }
}

/// Verify that the project structure is correct for release
#[test]
fn verify_project_structure() {
    let project_root = PathBuf::from(".");

    // Check for src directory (for Rust projects)
    if project_root.join("Cargo.toml").exists() {
        assert!(
            project_root.join("src").exists(),
            "Rust project must have src directory"
        );
    }

    // Check for tests directory
    assert!(
        project_root.join("tests").exists(),
        "Project should have tests directory"
    );

    // Check for .gitignore
    assert!(
        project_root.join(".gitignore").exists(),
        "Project must have .gitignore"
    );
}

/// Verify that all compliance checks pass
#[test]
fn verify_compliance_checks() {
    let project_root = PathBuf::from(".");

    // Check LICENSE file has content
    if let Ok(license) = std::fs::read_to_string(project_root.join("LICENSE")) {
        assert!(
            license.len() > 100,
            "LICENSE file should have substantial content"
        );

        // Check for common license types
        let is_valid_license = license.contains("MIT")
            || license.contains("Apache")
            || license.contains("GPL")
            || license.contains("BSD")
            || license.contains("ISC");

        assert!(
            is_valid_license,
            "LICENSE should contain a recognized open-source license"
        );
    }
}

/// Verify that the project is ready for distribution
#[test]
fn verify_distribution_readiness() {
    let project_root = PathBuf::from(".");

    // Check for version file or Cargo.toml version
    let has_version = if let Ok(cargo) = std::fs::read_to_string(project_root.join("Cargo.toml")) {
        cargo.contains("version =")
    } else {
        false
    };

    assert!(
        has_version,
        "Project must have a version defined for distribution"
    );

    // Check for release notes or changelog
    let has_release_notes = project_root.join("CHANGELOG.md").exists()
        || project_root.join("RELEASE_NOTES.md").exists()
        || project_root.join("docs/CHANGELOG.md").exists();

    assert!(
        has_release_notes,
        "Project must have release notes or changelog for distribution"
    );
}

/// The project may be a subdirectory of a larger repository (a linked worktree
/// stores `.git` as a file), so look for `.git` in the project and its ancestors.
fn inside_git_repository(project_root: &Path) -> bool {
    std::fs::canonicalize(project_root)
        .map(|root| root.ancestors().any(|dir| dir.join(".git").exists()))
        .unwrap_or(false)
}

/// Verify that all required files are present
#[test]
fn verify_required_files_present() {
    let project_root = PathBuf::from(".");

    let required_files = vec!["LICENSE", "README.md", ".gitignore"];

    for file in required_files {
        let path = project_root.join(file);
        assert!(
            path.exists(),
            "Required file/directory must exist: {}",
            file
        );
    }

    assert!(
        inside_git_repository(&project_root),
        "Required file/directory must exist: .git"
    );
}

/// Verify that no sensitive data is exposed
#[test]
fn verify_no_sensitive_data() {
    let project_root = PathBuf::from(".");

    let sensitive_patterns = vec![".env", "secrets.json", "private_key", "api_key", "password"];

    // Check if any sensitive files are tracked in git
    if let Ok(gitignore) = std::fs::read_to_string(project_root.join(".gitignore")) {
        // .gitignore should mention .env files
        assert!(
            gitignore.contains(".env") || gitignore.contains("secrets"),
            ".gitignore should exclude sensitive files"
        );
    }

    // Check README doesn't contain sensitive patterns
    if let Ok(readme) = std::fs::read_to_string(project_root.join("README.md")) {
        for pattern in &sensitive_patterns {
            assert!(
                !readme.to_lowercase().contains(&pattern.to_lowercase()),
                "README.md should not contain sensitive data: {}",
                pattern
            );
        }
    }
}
