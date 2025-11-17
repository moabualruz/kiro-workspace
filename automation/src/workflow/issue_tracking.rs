//! Issue Tracking System
//!
//! Implements issue detection, tracking, and management for generated code.
//! Tracks issues from detection through resolution and propagation.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Issue category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueCategory {
    /// Syntax error
    Syntax,
    /// Style violation
    Style,
    /// Logic error
    Logic,
    /// Performance issue
    Performance,
    /// Security issue
    Security,
    /// Compliance issue
    Compliance,
}

impl std::fmt::Display for IssueCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueCategory::Syntax => write!(f, "Syntax"),
            IssueCategory::Style => write!(f, "Style"),
            IssueCategory::Logic => write!(f, "Logic"),
            IssueCategory::Performance => write!(f, "Performance"),
            IssueCategory::Security => write!(f, "Security"),
            IssueCategory::Compliance => write!(f, "Compliance"),
        }
    }
}

/// Issue severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum IssueSeverity {
    /// Critical issue - must be fixed immediately
    Critical,
    /// Major issue - should be fixed soon
    Major,
    /// Minor issue - can be fixed later
    Minor,
    /// Informational - no action required
    Info,
}

impl std::fmt::Display for IssueSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueSeverity::Critical => write!(f, "Critical"),
            IssueSeverity::Major => write!(f, "Major"),
            IssueSeverity::Minor => write!(f, "Minor"),
            IssueSeverity::Info => write!(f, "Info"),
        }
    }
}

/// Resolution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionStatus {
    /// Issue detected but not yet analyzed
    Detected,
    /// Issue is being analyzed
    Analyzing,
    /// Issue has been resolved
    Resolved,
    /// Resolution is being propagated
    Propagating,
    /// Propagation complete
    Complete,
}

impl std::fmt::Display for ResolutionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResolutionStatus::Detected => write!(f, "Detected"),
            ResolutionStatus::Analyzing => write!(f, "Analyzing"),
            ResolutionStatus::Resolved => write!(f, "Resolved"),
            ResolutionStatus::Propagating => write!(f, "Propagating"),
            ResolutionStatus::Complete => write!(f, "Complete"),
        }
    }
}

/// Propagation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropagationStatus {
    /// Propagation not started
    NotStarted,
    /// Propagation in progress
    InProgress,
    /// Propagation complete
    Complete,
    /// Propagation failed
    Failed,
}

impl std::fmt::Display for PropagationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PropagationStatus::NotStarted => write!(f, "Not Started"),
            PropagationStatus::InProgress => write!(f, "In Progress"),
            PropagationStatus::Complete => write!(f, "Complete"),
            PropagationStatus::Failed => write!(f, "Failed"),
        }
    }
}

/// Issue record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    /// Unique issue identifier
    pub id: String,
    /// Issue title
    pub title: String,
    /// Issue description
    pub description: String,
    /// Issue category
    pub category: IssueCategory,
    /// Issue severity
    pub severity: IssueSeverity,
    /// When issue was detected
    pub detected_at: DateTime<Utc>,
    /// Who detected the issue
    pub detected_by: String,
    /// Files affected by this issue
    pub affected_files: Vec<String>,
    /// Source template that generated the issue
    pub source_template: Option<String>,
    /// Root cause analysis
    pub root_cause: Option<String>,
    /// Resolution status
    pub resolution_status: ResolutionStatus,
    /// Propagation status
    pub propagation_status: PropagationStatus,
    /// Related issues
    pub related_issues: Vec<String>,
}

impl Issue {
    /// Create a new issue
    pub fn new(
        title: String,
        description: String,
        category: IssueCategory,
        severity: IssueSeverity,
        detected_by: String,
    ) -> Self {
        Issue {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            description,
            category,
            severity,
            detected_at: Utc::now(),
            detected_by,
            affected_files: Vec::new(),
            source_template: None,
            root_cause: None,
            resolution_status: ResolutionStatus::Detected,
            propagation_status: PropagationStatus::NotStarted,
            related_issues: Vec::new(),
        }
    }

    /// Add affected file
    pub fn add_affected_file(mut self, file: String) -> Self {
        self.affected_files.push(file);
        self
    }

    /// Set source template
    pub fn set_source_template(mut self, template: String) -> Self {
        self.source_template = Some(template);
        self
    }

    /// Set root cause
    pub fn set_root_cause(mut self, cause: String) -> Self {
        self.root_cause = Some(cause);
        self
    }

    /// Add related issue
    pub fn add_related_issue(mut self, issue_id: String) -> Self {
        self.related_issues.push(issue_id);
        self
    }

    /// Update resolution status
    pub fn set_resolution_status(mut self, status: ResolutionStatus) -> Self {
        self.resolution_status = status;
        self
    }

    /// Update propagation status
    pub fn set_propagation_status(mut self, status: PropagationStatus) -> Self {
        self.propagation_status = status;
        self
    }
}

/// Issue statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueStatistics {
    /// Total issues tracked
    pub total_issues: usize,
    /// Issues by category
    pub by_category: HashMap<String, usize>,
    /// Issues by severity
    pub by_severity: HashMap<String, usize>,
    /// Issues by resolution status
    pub by_resolution_status: HashMap<String, usize>,
    /// Issues by propagation status
    pub by_propagation_status: HashMap<String, usize>,
    /// Critical issues count
    pub critical_count: usize,
    /// Resolved issues count
    pub resolved_count: usize,
    /// Propagated issues count
    pub propagated_count: usize,
}

impl IssueStatistics {
    /// Get resolution rate
    pub fn resolution_rate(&self) -> f32 {
        if self.total_issues == 0 {
            1.0
        } else {
            self.resolved_count as f32 / self.total_issues as f32
        }
    }

    /// Get propagation rate
    pub fn propagation_rate(&self) -> f32 {
        if self.total_issues == 0 {
            1.0
        } else {
            self.propagated_count as f32 / self.total_issues as f32
        }
    }
}

/// Issue tracking manager
pub struct IssueTracker {
    /// All tracked issues
    issues: HashMap<String, Issue>,
    /// Issues by category
    by_category: HashMap<IssueCategory, Vec<String>>,
    /// Issues by severity
    by_severity: HashMap<IssueSeverity, Vec<String>>,
}

impl IssueTracker {
    /// Create a new issue tracker
    pub fn new() -> Self {
        IssueTracker {
            issues: HashMap::new(),
            by_category: HashMap::new(),
            by_severity: HashMap::new(),
        }
    }

    /// Track a new issue
    pub fn track_issue(&mut self, issue: Issue) {
        let issue_id = issue.id.clone();
        let category = issue.category;
        let severity = issue.severity;

        self.issues.insert(issue_id.clone(), issue);

        self.by_category
            .entry(category)
            .or_insert_with(Vec::new)
            .push(issue_id.clone());

        self.by_severity
            .entry(severity)
            .or_insert_with(Vec::new)
            .push(issue_id);
    }

    /// Get issue by ID
    pub fn get_issue(&self, id: &str) -> Option<&Issue> {
        self.issues.get(id)
    }

    /// Get mutable issue by ID
    pub fn get_issue_mut(&mut self, id: &str) -> Option<&mut Issue> {
        self.issues.get_mut(id)
    }

    /// Get all issues
    pub fn all_issues(&self) -> Vec<&Issue> {
        self.issues.values().collect()
    }

    /// Get issues by category
    pub fn issues_by_category(&self, category: IssueCategory) -> Vec<&Issue> {
        self.by_category
            .get(&category)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.issues.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get issues by severity
    pub fn issues_by_severity(&self, severity: IssueSeverity) -> Vec<&Issue> {
        self.by_severity
            .get(&severity)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.issues.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get unresolved issues
    pub fn unresolved_issues(&self) -> Vec<&Issue> {
        self.issues
            .values()
            .filter(|i| i.resolution_status != ResolutionStatus::Complete)
            .collect()
    }

    /// Get critical issues
    pub fn critical_issues(&self) -> Vec<&Issue> {
        self.issues
            .values()
            .filter(|i| i.severity == IssueSeverity::Critical)
            .collect()
    }

    /// Get unpropagated issues
    pub fn unpropagated_issues(&self) -> Vec<&Issue> {
        self.issues
            .values()
            .filter(|i| i.propagation_status == PropagationStatus::NotStarted)
            .collect()
    }

    /// Get statistics
    pub fn statistics(&self) -> IssueStatistics {
        let mut by_category = HashMap::new();
        let mut by_severity = HashMap::new();
        let mut by_resolution_status = HashMap::new();
        let mut by_propagation_status = HashMap::new();

        for issue in self.issues.values() {
            *by_category
                .entry(issue.category.to_string())
                .or_insert(0) += 1;
            *by_severity
                .entry(issue.severity.to_string())
                .or_insert(0) += 1;
            *by_resolution_status
                .entry(issue.resolution_status.to_string())
                .or_insert(0) += 1;
            *by_propagation_status
                .entry(issue.propagation_status.to_string())
                .or_insert(0) += 1;
        }

        let critical_count = self.critical_issues().len();
        let resolved_count = self
            .issues
            .values()
            .filter(|i| i.resolution_status == ResolutionStatus::Complete)
            .count();
        let propagated_count = self
            .issues
            .values()
            .filter(|i| i.propagation_status == PropagationStatus::Complete)
            .count();

        IssueStatistics {
            total_issues: self.issues.len(),
            by_category,
            by_severity,
            by_resolution_status,
            by_propagation_status,
            critical_count,
            resolved_count,
            propagated_count,
        }
    }
}

impl Default for IssueTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_issue_creation() {
        let issue = Issue::new(
            "Missing semicolon".to_string(),
            "Line 5 is missing a semicolon".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Major,
            "validator@example.com".to_string(),
        );

        assert_eq!(issue.title, "Missing semicolon");
        assert_eq!(issue.category, IssueCategory::Syntax);
        assert_eq!(issue.severity, IssueSeverity::Major);
        assert_eq!(issue.resolution_status, ResolutionStatus::Detected);
    }

    #[test]
    fn test_issue_with_affected_files() {
        let issue = Issue::new(
            "Missing semicolon".to_string(),
            "Line 5 is missing a semicolon".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Major,
            "validator@example.com".to_string(),
        )
        .add_affected_file("main.rs".to_string())
        .add_affected_file("lib.rs".to_string());

        assert_eq!(issue.affected_files.len(), 2);
    }

    #[test]
    fn test_issue_tracker() {
        let mut tracker = IssueTracker::new();

        let issue1 = Issue::new(
            "Issue 1".to_string(),
            "Description 1".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Critical,
            "validator@example.com".to_string(),
        );

        let issue2 = Issue::new(
            "Issue 2".to_string(),
            "Description 2".to_string(),
            IssueCategory::Style,
            IssueSeverity::Minor,
            "validator@example.com".to_string(),
        );

        let id1 = issue1.id.clone();
        let id2 = issue2.id.clone();

        tracker.track_issue(issue1);
        tracker.track_issue(issue2);

        assert_eq!(tracker.all_issues().len(), 2);
        assert!(tracker.get_issue(&id1).is_some());
        assert!(tracker.get_issue(&id2).is_some());
    }

    #[test]
    fn test_issue_tracker_by_category() {
        let mut tracker = IssueTracker::new();

        let issue1 = Issue::new(
            "Issue 1".to_string(),
            "Description 1".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Critical,
            "validator@example.com".to_string(),
        );

        let issue2 = Issue::new(
            "Issue 2".to_string(),
            "Description 2".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Minor,
            "validator@example.com".to_string(),
        );

        tracker.track_issue(issue1);
        tracker.track_issue(issue2);

        let syntax_issues = tracker.issues_by_category(IssueCategory::Syntax);
        assert_eq!(syntax_issues.len(), 2);
    }

    #[test]
    fn test_issue_tracker_critical_issues() {
        let mut tracker = IssueTracker::new();

        let issue1 = Issue::new(
            "Issue 1".to_string(),
            "Description 1".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Critical,
            "validator@example.com".to_string(),
        );

        let issue2 = Issue::new(
            "Issue 2".to_string(),
            "Description 2".to_string(),
            IssueCategory::Style,
            IssueSeverity::Minor,
            "validator@example.com".to_string(),
        );

        tracker.track_issue(issue1);
        tracker.track_issue(issue2);

        let critical = tracker.critical_issues();
        assert_eq!(critical.len(), 1);
    }

    #[test]
    fn test_issue_statistics() {
        let mut tracker = IssueTracker::new();

        for i in 0..3 {
            let issue = Issue::new(
                format!("Issue {}", i),
                format!("Description {}", i),
                IssueCategory::Syntax,
                IssueSeverity::Critical,
                "validator@example.com".to_string(),
            );
            tracker.track_issue(issue);
        }

        let stats = tracker.statistics();
        assert_eq!(stats.total_issues, 3);
        assert_eq!(stats.critical_count, 3);
    }
}

