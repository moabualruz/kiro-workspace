//! Unit tests for dependency updates core types
//!
//! Tests cover:
//! - Dependency struct creation and manipulation
//! - BreakingChange struct creation and manipulation
//! - UpdateReport struct creation and manipulation
//! - Serialization/deserialization of all types

use workspace_tools::infrastructure::dependency_updates::{
    BreakingChange, BreakingChangeCategory, BuildStatus, Dependency, DependencyUpdateDetail,
    Severity, TestStatus, UpdateReport,
};

// ============================================================================
// Dependency Tests
// ============================================================================

#[test]
fn test_dependency_creation_basic() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    assert_eq!(dep.name, "serde");
    assert_eq!(dep.current_version, "1.0.0");
    assert_eq!(dep.latest_version, "1.1.0");
    assert!(dep.is_direct);
    assert!(!dep.yanked);
    assert!(dep.features.is_empty());
}

#[test]
fn test_dependency_creation_transitive() {
    let dep = Dependency::new("tokio", "1.0.0", "1.5.0", false);
    assert_eq!(dep.name, "tokio");
    assert!(!dep.is_direct);
}

#[test]
fn test_dependency_has_update_true() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    assert!(dep.has_update());
}

#[test]
fn test_dependency_has_update_false() {
    let dep = Dependency::new("serde", "1.0.0", "1.0.0", true);
    assert!(!dep.has_update());
}

#[test]
fn test_dependency_with_features() {
    let features = vec!["derive".to_string(), "json".to_string()];
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true).with_features(features.clone());
    assert_eq!(dep.features, features);
    assert_eq!(dep.features.len(), 2);
}

#[test]
fn test_dependency_with_features_empty() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true).with_features(vec![]);
    assert!(dep.features.is_empty());
}

#[test]
fn test_dependency_with_yanked() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true).with_yanked(true);
    assert!(dep.yanked);
}

#[test]
fn test_dependency_with_yanked_false() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true).with_yanked(false);
    assert!(!dep.yanked);
}

#[test]
fn test_dependency_builder_chain() {
    let features = vec!["derive".to_string()];
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true)
        .with_features(features.clone())
        .with_yanked(false);
    assert_eq!(dep.features, features);
    assert!(!dep.yanked);
    assert!(dep.has_update());
}

#[test]
fn test_dependency_serialization() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true)
        .with_features(vec!["derive".to_string()])
        .with_yanked(false);

    let json = serde_json::to_string(&dep).expect("Failed to serialize");
    let deserialized: Dependency = serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(dep, deserialized);
}

#[test]
fn test_dependency_deserialization() {
    let json = r#"{
        "name": "serde",
        "current_version": "1.0.0",
        "latest_version": "1.1.0",
        "is_direct": true,
        "features": ["derive"],
        "yanked": false
    }"#;

    let dep: Dependency = serde_json::from_str(json).expect("Failed to deserialize");
    assert_eq!(dep.name, "serde");
    assert_eq!(dep.current_version, "1.0.0");
    assert_eq!(dep.latest_version, "1.1.0");
    assert!(dep.is_direct);
    assert_eq!(dep.features, vec!["derive"]);
    assert!(!dep.yanked);
}

// ============================================================================
// BreakingChange Tests
// ============================================================================

#[test]
fn test_breaking_change_creation_basic() {
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed");
    assert_eq!(change.dependency, "serde");
    assert_eq!(change.from_version, "1.0.0");
    assert_eq!(change.to_version, "2.0.0");
    assert_eq!(change.description, "API changed");
    assert_eq!(change.category, BreakingChangeCategory::ApiChange);
    assert_eq!(change.severity, Severity::Medium);
    assert!(change.migration_guide.is_empty());
}

#[test]
fn test_breaking_change_with_category() {
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
        .with_category(BreakingChangeCategory::FeatureRemoval);
    assert_eq!(change.category, BreakingChangeCategory::FeatureRemoval);
}

#[test]
fn test_breaking_change_with_severity() {
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
        .with_severity(Severity::Critical);
    assert_eq!(change.severity, Severity::Critical);
}

#[test]
fn test_breaking_change_with_migration_guide() {
    let guide = "Update your code to use the new API";
    let change =
        BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed").with_migration_guide(guide);
    assert_eq!(change.migration_guide, guide);
}

#[test]
fn test_breaking_change_builder_chain() {
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
        .with_category(BreakingChangeCategory::ApiChange)
        .with_severity(Severity::High)
        .with_migration_guide("Update your code");

    assert_eq!(change.category, BreakingChangeCategory::ApiChange);
    assert_eq!(change.severity, Severity::High);
    assert_eq!(change.migration_guide, "Update your code");
}

#[test]
fn test_breaking_change_serialization() {
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
        .with_category(BreakingChangeCategory::ApiChange)
        .with_severity(Severity::High)
        .with_migration_guide("Update your code");

    let json = serde_json::to_string(&change).expect("Failed to serialize");
    let deserialized: BreakingChange = serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(change, deserialized);
}

#[test]
fn test_breaking_change_deserialization() {
    let json = r#"{
        "dependency": "serde",
        "from_version": "1.0.0",
        "to_version": "2.0.0",
        "category": "api_change",
        "description": "API changed",
        "migration_guide": "Update your code",
        "severity": "high"
    }"#;

    let change: BreakingChange = serde_json::from_str(json).expect("Failed to deserialize");
    assert_eq!(change.dependency, "serde");
    assert_eq!(change.from_version, "1.0.0");
    assert_eq!(change.to_version, "2.0.0");
    assert_eq!(change.category, BreakingChangeCategory::ApiChange);
    assert_eq!(change.severity, Severity::High);
}

#[test]
fn test_breaking_change_categories() {
    let categories = vec![
        BreakingChangeCategory::ApiChange,
        BreakingChangeCategory::BehaviorChange,
        BreakingChangeCategory::FeatureRemoval,
        BreakingChangeCategory::DependencyChange,
    ];

    for category in categories {
        let change = BreakingChange::new("test", "1.0.0", "2.0.0", "test").with_category(category);
        assert_eq!(change.category, category);
    }
}

#[test]
fn test_severity_ordering() {
    assert!(Severity::Low < Severity::Medium);
    assert!(Severity::Medium < Severity::High);
    assert!(Severity::High < Severity::Critical);
}

// ============================================================================
// UpdateReport Tests
// ============================================================================

#[test]
fn test_update_report_creation() {
    let report = UpdateReport::new();
    assert_eq!(report.dependencies_scanned, 0);
    assert_eq!(report.dependencies_updated, 0);
    assert_eq!(report.breaking_changes_found, 0);
    assert_eq!(report.build_status, BuildStatus::Success);
    assert_eq!(report.test_status, TestStatus::AllPassed);
    assert!(report.details.is_empty());
}

#[test]
fn test_update_report_default() {
    let report = UpdateReport::default();
    assert_eq!(report.dependencies_scanned, 0);
    assert_eq!(report.build_status, BuildStatus::Success);
    assert_eq!(report.test_status, TestStatus::AllPassed);
}

#[test]
fn test_update_report_with_dependencies_scanned() {
    let report = UpdateReport::new().with_dependencies_scanned(10);
    assert_eq!(report.dependencies_scanned, 10);
}

#[test]
fn test_update_report_with_dependencies_updated() {
    let report = UpdateReport::new().with_dependencies_updated(5);
    assert_eq!(report.dependencies_updated, 5);
}

#[test]
fn test_update_report_with_breaking_changes_found() {
    let report = UpdateReport::new().with_breaking_changes_found(3);
    assert_eq!(report.breaking_changes_found, 3);
}

#[test]
fn test_update_report_with_build_status_success() {
    let report = UpdateReport::new().with_build_status(BuildStatus::Success);
    assert_eq!(report.build_status, BuildStatus::Success);
}

#[test]
fn test_update_report_with_build_status_failed() {
    let errors = vec!["error1".to_string(), "error2".to_string()];
    let report = UpdateReport::new().with_build_status(BuildStatus::Failed(errors.clone()));
    assert_eq!(report.build_status, BuildStatus::Failed(errors));
}

#[test]
fn test_update_report_with_test_status_all_passed() {
    let report = UpdateReport::new().with_test_status(TestStatus::AllPassed);
    assert_eq!(report.test_status, TestStatus::AllPassed);
}

#[test]
fn test_update_report_with_test_status_some_failed() {
    let failures = vec!["test1".to_string(), "test2".to_string()];
    let report = UpdateReport::new().with_test_status(TestStatus::SomeFailed(failures.clone()));
    assert_eq!(report.test_status, TestStatus::SomeFailed(failures));
}

#[test]
fn test_update_report_add_detail() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep);
    let report = UpdateReport::new().add_detail(detail.clone());
    assert_eq!(report.details.len(), 1);
    assert_eq!(report.details[0].dependency, detail.dependency);
}

#[test]
fn test_update_report_add_multiple_details() {
    let dep1 = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let dep2 = Dependency::new("tokio", "1.0.0", "1.5.0", true);
    let detail1 = DependencyUpdateDetail::new(dep1);
    let detail2 = DependencyUpdateDetail::new(dep2);

    let report = UpdateReport::new().add_detail(detail1).add_detail(detail2);

    assert_eq!(report.details.len(), 2);
}

#[test]
fn test_update_report_builder_chain() {
    let report = UpdateReport::new()
        .with_dependencies_scanned(10)
        .with_dependencies_updated(5)
        .with_breaking_changes_found(2)
        .with_build_status(BuildStatus::Success)
        .with_test_status(TestStatus::AllPassed);

    assert_eq!(report.dependencies_scanned, 10);
    assert_eq!(report.dependencies_updated, 5);
    assert_eq!(report.breaking_changes_found, 2);
    assert_eq!(report.build_status, BuildStatus::Success);
    assert_eq!(report.test_status, TestStatus::AllPassed);
}

#[test]
fn test_update_report_serialization() {
    let report = UpdateReport::new()
        .with_dependencies_scanned(10)
        .with_dependencies_updated(5)
        .with_breaking_changes_found(2);

    let json = serde_json::to_string(&report).expect("Failed to serialize");
    let deserialized: UpdateReport = serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(
        report.dependencies_scanned,
        deserialized.dependencies_scanned
    );
    assert_eq!(
        report.dependencies_updated,
        deserialized.dependencies_updated
    );
    assert_eq!(
        report.breaking_changes_found,
        deserialized.breaking_changes_found
    );
}

// ============================================================================
// DependencyUpdateDetail Tests
// ============================================================================

#[test]
fn test_dependency_update_detail_creation() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep.clone());
    assert_eq!(detail.dependency, dep);
    assert!(detail.success);
    assert!(detail.error.is_none());
    assert!(detail.breaking_changes.is_empty());
}

#[test]
fn test_dependency_update_detail_add_breaking_change() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let change = BreakingChange::new("serde", "1.0.0", "1.1.0", "API changed");
    let detail = DependencyUpdateDetail::new(dep).add_breaking_change(change.clone());

    assert_eq!(detail.breaking_changes.len(), 1);
    assert_eq!(detail.breaking_changes[0], change);
}

#[test]
fn test_dependency_update_detail_with_error() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep).with_error("Update failed");

    assert!(!detail.success);
    assert_eq!(detail.error, Some("Update failed".to_string()));
}

#[test]
fn test_dependency_update_detail_builder_chain() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let change = BreakingChange::new("serde", "1.0.0", "1.1.0", "API changed");
    let detail = DependencyUpdateDetail::new(dep)
        .add_breaking_change(change)
        .with_error("Update failed");

    assert_eq!(detail.breaking_changes.len(), 1);
    assert!(!detail.success);
    assert_eq!(detail.error, Some("Update failed".to_string()));
}

#[test]
fn test_dependency_update_detail_serialization() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let change = BreakingChange::new("serde", "1.0.0", "1.1.0", "API changed");
    let detail = DependencyUpdateDetail::new(dep).add_breaking_change(change);

    let json = serde_json::to_string(&detail).expect("Failed to serialize");
    let deserialized: DependencyUpdateDetail =
        serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(detail.dependency, deserialized.dependency);
    assert_eq!(
        detail.breaking_changes.len(),
        deserialized.breaking_changes.len()
    );
}

// ============================================================================
// Integration Tests
// ============================================================================

#[test]
fn test_full_report_construction() {
    let dep1 = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let dep2 = Dependency::new("tokio", "1.0.0", "1.5.0", true);

    let change1 =
        BreakingChange::new("serde", "1.0.0", "1.1.0", "API changed").with_severity(Severity::High);

    let detail1 = DependencyUpdateDetail::new(dep1).add_breaking_change(change1);
    let detail2 = DependencyUpdateDetail::new(dep2);

    let report = UpdateReport::new()
        .with_dependencies_scanned(2)
        .with_dependencies_updated(2)
        .with_breaking_changes_found(1)
        .with_build_status(BuildStatus::Success)
        .with_test_status(TestStatus::AllPassed)
        .add_detail(detail1)
        .add_detail(detail2);

    assert_eq!(report.dependencies_scanned, 2);
    assert_eq!(report.dependencies_updated, 2);
    assert_eq!(report.breaking_changes_found, 1);
    assert_eq!(report.details.len(), 2);
}

#[test]
fn test_report_with_failures() {
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep).with_error("Compilation failed");

    let build_errors = vec!["error1".to_string(), "error2".to_string()];
    let test_failures = vec!["test1".to_string()];

    let report = UpdateReport::new()
        .with_dependencies_scanned(1)
        .with_dependencies_updated(1)
        .with_build_status(BuildStatus::Failed(build_errors))
        .with_test_status(TestStatus::SomeFailed(test_failures))
        .add_detail(detail);

    assert_eq!(report.details.len(), 1);
    assert!(!report.details[0].success);
}
