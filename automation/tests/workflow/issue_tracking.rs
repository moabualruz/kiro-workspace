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

