//! Release notes generation from commit history
//!
//! Extracts commits between tags, categorizes them by conventional commit type,
//! and generates markdown release notes.
//!
//! Implements Requirements F32-2.1, F32-2.2, F32-2.3, F32-2.4
//!
//! # Commit Message Format
//!
//! This module uses conventional commit format to categorize changes:
//!
//! - `feat:` - New features
//! - `fix:` - Bug fixes
//! - `docs:` - Documentation changes
//! - `breaking:` - Breaking changes
//!
//! # Examples
//!
//! ```no_run
//! use workspace_tools::infrastructure::release::NotesGenerator;
//! use std::path::PathBuf;
//!
//! let generator = NotesGenerator::new(PathBuf::from("."));
//! let notes = generator.generate("1.2.3", Some("v1.2.2"), "v1.2.3")?;
//! println!("Generated {} features", notes.categories.features.len());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::infrastructure::release::error::{ReleaseError, Result};
use chrono::{DateTime, Utc};
use regex::Regex;
use std::path::PathBuf;
use std::process::Command;

/// Represents a single commit in the repository
///
/// Stores commit metadata including hash, message, type, and issue links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// Full commit hash (SHA-1)
    pub hash: String,
    /// Commit message title (first line)
    pub title: String,
    /// Full commit message (all lines)
    pub message: String,
    /// Commit type (feat, fix, docs, breaking, etc.)
    pub commit_type: String,
    /// Issue/PR links found in commit message (e.g., #123, fixes #456)
    pub issue_links: Vec<String>,
}

/// Categorized commits for release notes
///
/// Groups commits by type for organized release notes generation.
#[derive(Debug, Clone, Default)]
pub struct CommitCategories {
    /// Breaking changes (commits with `breaking:` prefix)
    pub breaking_changes: Vec<Change>,
    /// New features (commits with `feat:` prefix)
    pub features: Vec<Change>,
    /// Bug fixes (commits with `fix:` prefix)
    pub bug_fixes: Vec<Change>,
    /// Documentation changes (commits with `docs:` prefix)
    pub documentation: Vec<Change>,
    /// Other changes (commits that don't match above categories)
    pub other: Vec<Change>,
}

/// A single change entry in release notes
///
/// Represents a categorized commit with title, description, and issue links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Change title (commit message first line)
    pub title: String,
    /// Full change description (complete commit message)
    pub description: String,
    /// Commit hash for reference
    pub commit_hash: String,
    /// Issue/PR links (e.g., #123, fixes #456)
    pub issue_links: Vec<String>,
}

/// Generated release notes
///
/// Contains categorized commits and markdown-formatted release notes.
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::NotesGenerator;
/// use std::path::PathBuf;
///
/// let generator = NotesGenerator::new(PathBuf::from("."));
/// let notes = generator.generate("1.2.3", Some("v1.2.2"), "v1.2.3")?;
///
/// println!("Version: {}", notes.version);
/// println!("Date: {}", notes.date);
/// println!("Features: {}", notes.categories.features.len());
/// println!("\n{}", notes.markdown);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct ReleaseNotes {
    /// Release version (e.g., "1.2.3")
    pub version: String,
    /// Release date (UTC)
    pub date: DateTime<Utc>,
    /// Categorized commits
    pub categories: CommitCategories,
    /// Markdown formatted notes (ready for RELEASE_NOTES.md)
    pub markdown: String,
}

/// Generates release notes from commit history
///
/// Extracts commits between two tags, categorizes them by conventional commit type,
/// and generates markdown-formatted release notes.
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::NotesGenerator;
/// use std::path::PathBuf;
///
/// let generator = NotesGenerator::new(PathBuf::from("."));
///
/// // Generate notes between two tags
/// let notes = generator.generate("1.2.3", Some("v1.2.2"), "v1.2.3")?;
///
/// // Access categorized commits
/// println!("Breaking changes: {}", notes.categories.breaking_changes.len());
/// println!("Features: {}", notes.categories.features.len());
/// println!("Bug fixes: {}", notes.categories.bug_fixes.len());
///
/// // Get markdown output
/// println!("{}", notes.markdown);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct NotesGenerator {
    repo_path: PathBuf,
}

impl NotesGenerator {
    /// Create a new NotesGenerator
    pub fn new(repo_path: PathBuf) -> Self {
        NotesGenerator { repo_path }
    }

    /// Extract commits between two tags
    ///
    /// Returns all commits between `from_tag` and `to_tag` (inclusive of to_tag, exclusive of from_tag).
    /// If `from_tag` is None, extracts all commits up to `to_tag`.
    pub fn extract_commits(&self, from_tag: Option<&str>, to_tag: &str) -> Result<Vec<Commit>> {
        let range = if let Some(from) = from_tag {
            format!("{}..{}", from, to_tag)
        } else {
            // If no from_tag, get all commits up to to_tag
            to_tag.to_string()
        };

        // Get commit log with format: hash|title|message
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("log")
            .arg(&range)
            .arg("--format=%H|%s|%b")
            .arg("--no-merges")
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Failed to get commit log: {}", e))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ReleaseError::GitOperationFailed(format!(
                "Git log failed: {}",
                stderr
            )));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let commits = self.parse_commits(&stdout)?;

        if commits.is_empty() && from_tag.is_some() {
            return Err(ReleaseError::NoCommitsInRange {
                from: from_tag.unwrap_or("").to_string(),
                to: to_tag.to_string(),
            });
        }

        Ok(commits)
    }

    /// Parse commit log output into Commit structures
    fn parse_commits(&self, log_output: &str) -> Result<Vec<Commit>> {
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

            let commit_type = self.extract_commit_type(&title);
            let issue_links = self.extract_issue_links(&message);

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

    /// Extract commit type from conventional commit message
    ///
    /// Recognizes: feat, fix, docs, breaking, chore, style, refactor, perf, test
    fn extract_commit_type(&self, title: &str) -> String {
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

    /// Extract issue links from commit message
    ///
    /// Recognizes: #123, fixes #456, closes #789, etc.
    fn extract_issue_links(&self, message: &str) -> Vec<String> {
        let mut links = Vec::new();

        // Match issue references like #123
        let issue_regex = Regex::new(r"#(\d+)").unwrap();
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

    /// Categorize commits by type
    pub fn categorize_commits(&self, commits: Vec<Commit>) -> CommitCategories {
        let mut categories = CommitCategories::default();

        for commit in commits {
            let change = Change {
                title: commit.title.clone(),
                description: commit.message.clone(),
                commit_hash: commit.hash.clone(),
                issue_links: commit.issue_links.clone(),
            };

            match commit.commit_type.as_str() {
                "breaking" => categories.breaking_changes.push(change),
                "feat" => categories.features.push(change),
                "fix" => categories.bug_fixes.push(change),
                "docs" => categories.documentation.push(change),
                _ => categories.other.push(change),
            }
        }

        categories
    }

    /// Format categorized commits as markdown
    pub fn format_markdown(&self, version: &str, categories: &CommitCategories) -> String {
        let mut markdown = String::new();

        markdown.push_str(&format!("# Release {}\n\n", version));
        markdown.push_str(&format!("**Date**: {}\n\n", Utc::now().format("%Y-%m-%d")));

        if !categories.breaking_changes.is_empty() {
            markdown.push_str("## Breaking Changes\n\n");
            for change in &categories.breaking_changes {
                markdown.push_str(&self.format_change(change));
            }
            markdown.push('\n');
        }

        if !categories.features.is_empty() {
            markdown.push_str("## Features\n\n");
            for change in &categories.features {
                markdown.push_str(&self.format_change(change));
            }
            markdown.push('\n');
        }

        if !categories.bug_fixes.is_empty() {
            markdown.push_str("## Bug Fixes\n\n");
            for change in &categories.bug_fixes {
                markdown.push_str(&self.format_change(change));
            }
            markdown.push('\n');
        }

        if !categories.documentation.is_empty() {
            markdown.push_str("## Documentation\n\n");
            for change in &categories.documentation {
                markdown.push_str(&self.format_change(change));
            }
            markdown.push('\n');
        }

        if !categories.other.is_empty() {
            markdown.push_str("## Other Changes\n\n");
            for change in &categories.other {
                markdown.push_str(&self.format_change(change));
            }
            markdown.push('\n');
        }

        markdown
    }

    /// Format a single change as markdown
    fn format_change(&self, change: &Change) -> String {
        let mut line = format!("- {}", change.title);

        if !change.issue_links.is_empty() {
            line.push_str(" (");
            line.push_str(&change.issue_links.join(", "));
            line.push(')');
        }

        line.push_str(&format!(" - `{}`\n", &change.commit_hash[..8]));

        line
    }

    /// Generate complete release notes
    pub fn generate(
        &self,
        version: &str,
        from_tag: Option<&str>,
        to_tag: &str,
    ) -> Result<ReleaseNotes> {
        let commits = self.extract_commits(from_tag, to_tag)?;
        let categories = self.categorize_commits(commits);
        let markdown = self.format_markdown(version, &categories);

        Ok(ReleaseNotes {
            version: version.to_string(),
            date: Utc::now(),
            categories,
            markdown,
        })
    }

    /// Save release notes to file
    pub fn save_release_notes(&self, notes: &ReleaseNotes, path: &PathBuf) -> Result<()> {
        std::fs::write(path, &notes.markdown)
            .map_err(|e| ReleaseError::IoError(format!("Failed to write release notes: {}", e)))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_commit_type_conventional() {
        let generator = NotesGenerator::new(PathBuf::from("."));

        assert_eq!(
            generator.extract_commit_type("feat: add new feature"),
            "feat"
        );
        assert_eq!(generator.extract_commit_type("fix: resolve bug"), "fix");
        assert_eq!(generator.extract_commit_type("docs: update readme"), "docs");
        assert_eq!(
            generator.extract_commit_type("feat(api): add endpoint"),
            "feat"
        );
        assert_eq!(
            generator.extract_commit_type("fix(core): resolve issue"),
            "fix"
        );
    }

    #[test]
    fn test_extract_commit_type_non_conventional() {
        let generator = NotesGenerator::new(PathBuf::from("."));

        assert_eq!(
            generator.extract_commit_type("Update documentation"),
            "other"
        );
        assert_eq!(generator.extract_commit_type("Merge pull request"), "other");
    }

    #[test]
    fn test_extract_issue_links() {
        let generator = NotesGenerator::new(PathBuf::from("."));

        let links = generator.extract_issue_links("Fixes #123 and closes #456");
        assert_eq!(links, vec!["#123", "#456"]);

        let links = generator.extract_issue_links("No issues here");
        assert!(links.is_empty());

        let links = generator.extract_issue_links("Duplicate #123 #123");
        assert_eq!(links, vec!["#123"]);
    }

    #[test]
    fn test_categorize_commits() {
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
        ];

        let categories = generator.categorize_commits(commits);
        assert_eq!(categories.features.len(), 1);
        assert_eq!(categories.bug_fixes.len(), 1);
        assert_eq!(categories.breaking_changes.len(), 0);
    }

    #[test]
    fn test_format_markdown() {
        let generator = NotesGenerator::new(PathBuf::from("."));

        let mut categories = CommitCategories::default();
        categories.features.push(Change {
            title: "Add new feature".to_string(),
            description: "".to_string(),
            commit_hash: "abc123def456".to_string(),
            issue_links: vec!["#123".to_string()],
        });

        let markdown = generator.format_markdown("1.2.3", &categories);

        assert!(markdown.contains("# Release 1.2.3"));
        assert!(markdown.contains("## Features"));
        assert!(markdown.contains("Add new feature"));
        assert!(markdown.contains("#123"));
        assert!(markdown.contains("abc123de"));
    }
}
