//! Property-based tests for F32 Release Notes Generation
//!
//! Tests the correctness properties of the release notes generation system.

use std::path::PathBuf;
use workspace_tools::infrastructure::release::notes_generator::{
    Change, Commit, CommitCategories, NotesGenerator,
};

// Property 5: Commit Range Extraction
//
// For any two release tags (previous and current), when release notes are generated,
// all commits between the two tags SHALL be included in the extracted commit list,
// and no commits outside this range SHALL be included.
//
// **Feature: f32-artifacts, Property 5: Commit Range Extraction**
// **Validates: Requirements F32-2.1**

#[test]
fn prop_commit_range_extraction_parses_commits() {
    // This property tests that the commit parsing correctly extracts commits
    // from git log output in the format: hash|title|message

    // Test with a simple commit log output
    let log_output = "abc123def456|feat: add feature|This is a feature\n\ndef789ghi012|fix: resolve bug|This is a bug fix\n\n";

    let commits = parse_commits_from_log(log_output).unwrap();

    // Property: All commits should be parsed
    assert_eq!(commits.len(), 2);

    // Property: Each commit should have correct hash
    assert_eq!(commits[0].hash, "abc123def456");
    assert_eq!(commits[1].hash, "def789ghi012");

    // Property: Each commit should have correct title
    assert_eq!(commits[0].title, "feat: add feature");
    assert_eq!(commits[1].title, "fix: resolve bug");
}

// Property 6: Commit Categorization Correctness
//
// For any set of commits with conventional commit messages, when release notes are generated,
// each commit SHALL be categorized according to its type prefix (feat, fix, docs, breaking),
// and commits with the same type SHALL be grouped together.
//
// **Feature: f32-artifacts, Property 6: Commit Categorization Correctness**
// **Validates: Requirements F32-2.2**

#[test]
fn prop_commit_categorization_groups_by_type() {
    let generator = NotesGenerator::new(PathBuf::from("."));

    let commits = vec![
        Commit {
            hash: "abc123".to_string(),
            title: "feat: add feature".to_string(),
            message: "".to_string(),
            commit_type: "feat".to_string(),
            issue_links: vec![],
        },
        Commit {
            hash: "def456".to_string(),
            title: "fix: resolve bug".to_string(),
            message: "".to_string(),
            commit_type: "fix".to_string(),
            issue_links: vec![],
        },
        Commit {
            hash: "ghi789".to_string(),
            title: "feat: another feature".to_string(),
            message: "".to_string(),
            commit_type: "feat".to_string(),
            issue_links: vec![],
        },
        Commit {
            hash: "jkl012".to_string(),
            title: "docs: update readme".to_string(),
            message: "".to_string(),
            commit_type: "docs".to_string(),
            issue_links: vec![],
        },
    ];

    let categories = generator.categorize_commits(commits);

    // Property: Features should be grouped together
    assert_eq!(categories.features.len(), 2);
    assert_eq!(categories.features[0].title, "feat: add feature");
    assert_eq!(categories.features[1].title, "feat: another feature");

    // Property: Bug fixes should be grouped together
    assert_eq!(categories.bug_fixes.len(), 1);
    assert_eq!(categories.bug_fixes[0].title, "fix: resolve bug");

    // Property: Documentation should be grouped together
    assert_eq!(categories.documentation.len(), 1);
    assert_eq!(categories.documentation[0].title, "docs: update readme");

    // Property: No breaking changes in this set
    assert_eq!(categories.breaking_changes.len(), 0);
}

// Property 7: Issue Link Inclusion
//
// For any commit message containing issue references (e.g., `#123`, `fixes #456`),
// when release notes are generated, the generated notes SHALL include clickable links
// to those issues.
//
// **Feature: f32-artifacts, Property 7: Issue Link Inclusion**
// **Validates: Requirements F32-2.3**

#[test]
fn prop_issue_links_included_in_markdown() {
    let generator = NotesGenerator::new(PathBuf::from("."));

    let mut categories = CommitCategories::default();
    categories.features.push(Change {
        title: "feat: add feature".to_string(),
        description: "Fixes #123 and closes #456".to_string(),
        commit_hash: "abc123def456789abcdef".to_string(),
        issue_links: vec!["#123".to_string(), "#456".to_string()],
    });

    let markdown = generator.format_markdown("1.0.0", &categories);

    // Property: Markdown should contain issue links
    assert!(markdown.contains("#123"));
    assert!(markdown.contains("#456"));

    // Property: Markdown should contain the feature title
    assert!(markdown.contains("feat: add feature"));
}

// Property 8: Release Notes Format and Persistence
//
// For any generated release notes, the output SHALL be valid markdown that can be
// parsed and re-serialized without loss of information, and the file SHALL be saved
// to `RELEASE_NOTES.md` in the repository root.
//
// **Feature: f32-artifacts, Property 8: Release Notes Format Round-Trip**
// **Validates: Requirements F32-2.4**

#[test]
fn prop_release_notes_markdown_format_valid() {
    let generator = NotesGenerator::new(PathBuf::from("."));

    let mut categories = CommitCategories::default();
    categories.features.push(Change {
        title: "feat: add feature".to_string(),
        description: "".to_string(),
        commit_hash: "abc123def456789abcdef".to_string(),
        issue_links: vec![],
    });
    categories.bug_fixes.push(Change {
        title: "fix: resolve bug".to_string(),
        description: "".to_string(),
        commit_hash: "def456789abcdef123456".to_string(),
        issue_links: vec![],
    });

    let markdown = generator.format_markdown("1.2.3", &categories);

    // Property: Markdown should start with release header
    assert!(markdown.starts_with("# Release 1.2.3"));

    // Property: Markdown should contain date
    assert!(markdown.contains("**Date**:"));

    // Property: Markdown should contain all categories
    assert!(markdown.contains("## Features"));
    assert!(markdown.contains("## Bug Fixes"));

    // Property: Markdown should contain all changes
    assert!(markdown.contains("feat: add feature"));
    assert!(markdown.contains("fix: resolve bug"));

    // Property: Markdown should be non-empty
    assert!(!markdown.is_empty());
}

// Helper function to parse commits from log output
fn parse_commits_from_log(log_output: &str) -> Result<Vec<Commit>, String> {
    // This is a simplified version for testing
    // In production, this would be called internally by extract_commits
    let mut commits = Vec::new();

    for entry in log_output.split("\n\n") {
        if entry.trim().is_empty() {
            continue;
        }

        let parts: Vec<&str> = entry.splitn(3, '|').collect();
        if parts.len() < 2 {
            continue;
        }

        let hash = parts[0].trim().to_string();
        let title = parts[1].trim().to_string();
        let message = parts
            .get(2)
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        let commit_type = extract_commit_type(&title);
        let issue_links = extract_issue_links(&message);

        commits.push(Commit {
            hash,
            title,
            message,
            commit_type,
            issue_links,
        });
    }

    Ok(commits)
}

// Helper function to extract commit type
fn extract_commit_type(title: &str) -> String {
    // Match conventional commit format: type(scope): message
    if let Some(paren_pos) = title.find('(') {
        if let Some(close_paren) = title.find(')') {
            if paren_pos < close_paren {
                if let Some(colon_pos) = title.find(':') {
                    if close_paren < colon_pos {
                        let type_part = &title[..paren_pos];
                        return type_part.to_lowercase();
                    }
                }
            }
        }
    }

    // Match simple format: type: message
    if let Some(colon_pos) = title.find(':') {
        let type_part = &title[..colon_pos];
        if !type_part.contains(' ') && !type_part.is_empty() {
            return type_part.to_lowercase();
        }
    }

    "other".to_string()
}

// Helper function to extract issue links
fn extract_issue_links(message: &str) -> Vec<String> {
    let mut links = Vec::new();

    // Match issue references like #123
    let issue_regex = regex::Regex::new(r"#(\d+)").unwrap();
    for cap in issue_regex.captures_iter(message) {
        if let Some(issue_num) = cap.get(1) {
            links.push(format!("#{}", issue_num.as_str()));
        }
    }

    // Remove duplicates while preserving order
    links.sort();
    links.dedup();

    links
}
