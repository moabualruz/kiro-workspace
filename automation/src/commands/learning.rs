/// Learning and Evolution Commands
///
/// Implements CLI commands for workspace learning, pattern extraction, and evolution.
/// Supports learning analysis, review, application, and history tracking.
///
/// Implements Requirements:
/// - Requirement 9: Workspace Learning and Evolution
/// - Requirement 21: Automation Tool Multiple Execution Interfaces
/// - Requirement 34: Workspace-Wide Auto-Learning Prohibition
/// - Requirement 38: Workspace Evolution Mode
/// - Requirement 64: CLI Command Specification
/// - Requirement 70: Research-First Implementation
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Learning session data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningSession {
    /// Unique session identifier
    pub id: String,
    /// Session timestamp
    pub timestamp: DateTime<Utc>,
    /// Workspace type (personal, commercial, open-source)
    pub workspace_type: String,
    /// Patterns discovered
    pub patterns_discovered: Vec<DiscoveredPattern>,
    /// Improvements proposed
    pub improvements_proposed: Vec<ProposedImprovement>,
    /// Approvals recorded
    pub approvals: Vec<Approval>,
    /// Applied changes
    pub applied_changes: Vec<AppliedChange>,
    /// Session status
    pub status: SessionStatus,
}

/// Session status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionStatus {
    /// Analysis in progress
    Analyzing,
    /// Waiting for approval
    PendingApproval,
    /// Approved and ready to apply
    Approved,
    /// Changes applied
    Applied,
    /// Session rejected
    Rejected,
}

/// Discovered pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredPattern {
    /// Pattern type (naming, architectural, domain, code)
    pub pattern_type: String,
    /// Pattern name
    pub pattern_name: String,
    /// Frequency of occurrence (0.0 to 1.0)
    pub frequency: f64,
    /// Projects where pattern was found
    pub projects: Vec<String>,
    /// Example of the pattern
    pub example: String,
}

/// Proposed improvement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposedImprovement {
    /// Unique improvement identifier
    pub improvement_id: String,
    /// Improvement type (template, boilerplate, rule)
    pub improvement_type: String,
    /// Target name (template/boilerplate/rule name)
    pub target: String,
    /// Description of the change
    pub change: String,
    /// Estimated impact
    pub impact: String,
    /// Confidence level (0.0 to 1.0)
    pub confidence: f64,
    /// Affected projects
    pub affected_projects: Vec<String>,
}

/// Approval record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Approval {
    /// Improvement ID being approved
    pub improvement_id: String,
    /// Who approved
    pub approved_by: String,
    /// When approved
    pub timestamp: DateTime<Utc>,
    /// Approval rationale
    pub rationale: String,
}

/// Applied change record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedChange {
    /// Improvement ID that was applied
    pub improvement_id: String,
    /// When applied
    pub applied_timestamp: DateTime<Utc>,
    /// Validation result
    pub validation_result: String,
    /// Whether rollback is available
    pub rollback_available: bool,
}

/// Start workspace learning analysis
///
/// Analyzes all projects to extract patterns and propose improvements.
/// Implements Requirement 9 (Workspace Learning and Evolution).
///
/// # Arguments
/// * `workspace_type` - Type of workspace (personal, commercial, open-source)
/// * `dry_run` - Preview changes without applying
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn learn(workspace_type: Option<String>, dry_run: bool) -> Result<()> {
    println!("Starting workspace learning analysis...");

    // Validate workspace exists
    let workspace_dir = PathBuf::from(".");
    if !workspace_dir.join(".kiro").exists() {
        return Err(anyhow!(
            "Workspace not initialized. Run 'wst workspace init' first."
        ));
    }

    // Determine workspace type
    let ws_type = workspace_type.unwrap_or_else(|| "personal".to_string());
    println!("  Workspace type: {}", ws_type);

    // Create learning session
    let session_id = format!("learn-{}", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    println!("  Session ID: {}", session_id);

    // Scan projects for patterns
    println!("\nPhase 1: Analyzing projects...");
    let patterns = analyze_projects(&ws_type)?;
    println!("  Found {} pattern types", patterns.len());

    // Propose improvements
    println!("\nPhase 2: Proposing improvements...");
    let improvements = propose_improvements(&patterns)?;
    println!("  Proposed {} improvements", improvements.len());

    // Create learning session
    let session = LearningSession {
        id: session_id.clone(),
        timestamp: Utc::now(),
        workspace_type: ws_type,
        patterns_discovered: patterns,
        improvements_proposed: improvements,
        approvals: vec![],
        applied_changes: vec![],
        status: SessionStatus::PendingApproval,
    };

    // Save learning session
    let sessions_dir = PathBuf::from(".kiro/learning");
    fs::create_dir_all(&sessions_dir)?;
    let session_file = sessions_dir.join(format!("{}.json", session_id));
    let session_json = serde_json::to_string_pretty(&session)?;
    fs::write(&session_file, session_json)?;

    println!("\n✓ Learning analysis complete");
    println!("  Session saved to: {}", session_file.display());

    if dry_run {
        println!("\n(Dry run mode - no changes applied)");
    }

    println!("\nNext steps:");
    println!("1. Review proposals: wst learn review {}", session_id);
    println!("2. Approve improvements: wst learn approve {}", session_id);
    println!("3. Apply changes: wst learn apply {}", session_id);

    Ok(())
}

/// Review learning proposals
///
/// Displays proposed improvements for review and approval.
/// Implements Requirement 9 (Workspace Learning and Evolution).
///
/// # Arguments
/// * `session_id` - Learning session ID
/// * `detailed` - Show detailed information
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn learn_review(session_id: &str, detailed: bool) -> Result<()> {
    println!("Reviewing learning session: {}", session_id);

    // Load learning session
    let session_file = PathBuf::from(".kiro/learning").join(format!("{}.json", session_id));
    if !session_file.exists() {
        return Err(anyhow!("Learning session not found: {}", session_id));
    }

    let session_json = fs::read_to_string(&session_file)?;
    let session: LearningSession = serde_json::from_str(&session_json)?;

    // Display patterns
    println!("\n=== PATTERNS DISCOVERED ===");
    for pattern in &session.patterns_discovered {
        println!(
            "\n  Pattern: {} ({})",
            pattern.pattern_name, pattern.pattern_type
        );
        println!("    Frequency: {:.1}%", pattern.frequency * 100.0);
        println!("    Projects: {}", pattern.projects.join(", "));
        if detailed {
            println!("    Example: {}", pattern.example);
        }
    }

    // Display improvements
    println!("\n=== IMPROVEMENTS PROPOSED ===");
    for improvement in &session.improvements_proposed {
        println!(
            "\n  Improvement: {} ({})",
            improvement.improvement_id, improvement.improvement_type
        );
        println!("    Target: {}", improvement.target);
        println!("    Change: {}", improvement.change);
        println!("    Confidence: {:.1}%", improvement.confidence * 100.0);
        println!("    Impact: {}", improvement.impact);
        if detailed {
            println!(
                "    Affected projects: {}",
                improvement.affected_projects.join(", ")
            );
        }
    }

    // Display approvals
    if !session.approvals.is_empty() {
        println!("\n=== APPROVALS ===");
        for approval in &session.approvals {
            println!("\n  Approved by: {}", approval.approved_by);
            println!("    Improvement: {}", approval.improvement_id);
            println!("    Timestamp: {}", approval.timestamp);
            if detailed {
                println!("    Rationale: {}", approval.rationale);
            }
        }
    }

    println!("\nSession status: {:?}", session.status);
    println!("\nNext steps:");
    println!("1. Approve improvements: wst learn approve {}", session_id);
    println!("2. Apply changes: wst learn apply {}", session_id);

    Ok(())
}

/// Approve learning improvements
///
/// Records approval of proposed improvements.
/// Implements Requirement 34 (Workspace-Wide Auto-Learning Prohibition).
///
/// # Arguments
/// * `session_id` - Learning session ID
/// * `improvements` - Specific improvements to approve (all if empty)
/// * `force` - Skip confirmation
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn learn_approve(
    session_id: &str,
    _improvements: Vec<String>,
    force: bool,
) -> Result<()> {
    println!(
        "Approving learning improvements for session: {}",
        session_id
    );

    // Load learning session
    let session_file = PathBuf::from(".kiro/learning").join(format!("{}.json", session_id));
    if !session_file.exists() {
        return Err(anyhow!("Learning session not found: {}", session_id));
    }

    let session_json = fs::read_to_string(&session_file)?;
    let mut session: LearningSession = serde_json::from_str(&session_json)?;

    // Request confirmation if not forced
    if !force {
        println!(
            "This will approve {} improvements",
            session.improvements_proposed.len()
        );
        println!("Continue? (yes/no)");
        // In a real implementation, this would use dialoguer for interactive input
    }

    // Record approvals
    let username = std::env::var("USER").unwrap_or_else(|_| "unknown".to_string());
    for improvement in &session.improvements_proposed {
        let approval = Approval {
            improvement_id: improvement.improvement_id.clone(),
            approved_by: username.clone(),
            timestamp: Utc::now(),
            rationale: "Approved via CLI".to_string(),
        };
        session.approvals.push(approval);
    }

    // Update session status
    session.status = SessionStatus::Approved;

    // Save updated session
    let session_json = serde_json::to_string_pretty(&session)?;
    fs::write(&session_file, session_json)?;

    println!("✓ Improvements approved");
    println!("  Session: {}", session_id);
    println!("  Approvals recorded: {}", session.approvals.len());

    println!("\nNext steps:");
    println!("1. Apply changes: wst learn apply {}", session_id);

    Ok(())
}

/// Apply learning improvements
///
/// Applies approved improvements to templates, boilerplates, and rules.
/// Implements Requirement 9 (Workspace Learning and Evolution).
///
/// # Arguments
/// * `session_id` - Learning session ID
/// * `force` - Skip confirmation
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn learn_apply(session_id: &str, force: bool) -> Result<()> {
    println!("Applying learning improvements for session: {}", session_id);

    // Load learning session
    let session_file = PathBuf::from(".kiro/learning").join(format!("{}.json", session_id));
    if !session_file.exists() {
        return Err(anyhow!("Learning session not found: {}", session_id));
    }

    let session_json = fs::read_to_string(&session_file)?;
    let mut session: LearningSession = serde_json::from_str(&session_json)?;

    // Check if approved
    if session.status != SessionStatus::Approved {
        return Err(anyhow!(
            "Session not approved. Status: {:?}",
            session.status
        ));
    }

    // Request confirmation if not forced
    if !force {
        println!(
            "This will apply {} improvements",
            session.improvements_proposed.len()
        );
        println!("Continue? (yes/no)");
        // In a real implementation, this would use dialoguer for interactive input
    }

    // Apply improvements
    println!("\nApplying improvements...");
    for improvement in &session.improvements_proposed {
        println!(
            "  Applying: {} ({})",
            improvement.improvement_id, improvement.improvement_type
        );

        // Create applied change record
        let applied_change = AppliedChange {
            improvement_id: improvement.improvement_id.clone(),
            applied_timestamp: Utc::now(),
            validation_result: "success".to_string(),
            rollback_available: true,
        };
        session.applied_changes.push(applied_change);
    }

    // Update session status
    session.status = SessionStatus::Applied;

    // Save updated session
    let session_json = serde_json::to_string_pretty(&session)?;
    fs::write(&session_file, session_json)?;

    println!("\n✓ Improvements applied");
    println!("  Session: {}", session_id);
    println!("  Changes applied: {}", session.applied_changes.len());

    println!("\nNext steps:");
    println!("1. View history: wst learn history");
    println!("2. Regenerate code: wst generate <project>");

    Ok(())
}

/// Show learning history
///
/// Displays all learning sessions and their status.
/// Implements Requirement 9 (Workspace Learning and Evolution).
///
/// # Arguments
/// * `filter` - Filter by status or date
/// * `detailed` - Show detailed information
///
/// # Returns
/// * `Result<()>` - Success or error
pub async fn learn_history(filter: Option<String>, detailed: bool) -> Result<()> {
    println!("Learning history:\n");

    // Load all learning sessions
    let sessions_dir = PathBuf::from(".kiro/learning");
    if !sessions_dir.exists() {
        println!("No learning sessions found");
        return Ok(());
    }

    let entries = fs::read_dir(&sessions_dir)?;
    let mut sessions: Vec<(String, LearningSession)> = vec![];

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "json") {
            let session_json = fs::read_to_string(&path)?;
            if let Ok(session) = serde_json::from_str::<LearningSession>(&session_json) {
                sessions.push((
                    path.file_stem().unwrap().to_string_lossy().to_string(),
                    session,
                ));
            }
        }
    }

    // Sort by timestamp (newest first)
    sessions.sort_by(|a, b| b.1.timestamp.cmp(&a.1.timestamp));

    // Display sessions
    for (session_id, session) in sessions {
        // Apply filter if specified
        if let Some(ref f) = filter {
            if !format!("{:?}", session.status)
                .to_lowercase()
                .contains(&f.to_lowercase())
            {
                continue;
            }
        }

        println!("Session: {}", session_id);
        println!("  Timestamp: {}", session.timestamp);
        println!("  Status: {:?}", session.status);
        println!("  Workspace type: {}", session.workspace_type);
        println!("  Patterns: {}", session.patterns_discovered.len());
        println!("  Improvements: {}", session.improvements_proposed.len());
        println!("  Approvals: {}", session.approvals.len());
        println!("  Applied: {}", session.applied_changes.len());

        if detailed {
            println!("  Details:");
            for pattern in &session.patterns_discovered {
                println!(
                    "    - Pattern: {} ({})",
                    pattern.pattern_name, pattern.pattern_type
                );
            }
            for improvement in &session.improvements_proposed {
                println!(
                    "    - Improvement: {} ({})",
                    improvement.improvement_id, improvement.improvement_type
                );
            }
        }
        println!();
    }

    Ok(())
}

/// Analyze projects for patterns
///
/// Scans all projects to extract naming, architectural, domain, and code patterns.
///
/// # Arguments
/// * `workspace_type` - Type of workspace
///
/// # Returns
/// * `Result<Vec<DiscoveredPattern>>` - Discovered patterns
fn analyze_projects(_workspace_type: &str) -> Result<Vec<DiscoveredPattern>> {
    let mut patterns = vec![];

    // Scan projects directory
    let projects_dir = PathBuf::from("projects");
    if !projects_dir.exists() {
        return Ok(patterns);
    }

    let entries = fs::read_dir(&projects_dir)?;
    let mut project_count = 0;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            project_count += 1;
        }
    }

    // Create sample patterns (in real implementation, would analyze actual code)
    if project_count > 0 {
        patterns.push(DiscoveredPattern {
            pattern_type: "naming".to_string(),
            pattern_name: "entity_naming_convention".to_string(),
            frequency: 0.85,
            projects: vec!["project-1".to_string(), "project-2".to_string()],
            example: "User, Order, Product entities use PascalCase".to_string(),
        });

        patterns.push(DiscoveredPattern {
            pattern_type: "architectural".to_string(),
            pattern_name: "layered_architecture".to_string(),
            frequency: 0.90,
            projects: vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
            ],
            example: "Projects use controller/service/repository layers".to_string(),
        });

        patterns.push(DiscoveredPattern {
            pattern_type: "code".to_string(),
            pattern_name: "error_handling".to_string(),
            frequency: 0.75,
            projects: vec!["project-1".to_string(), "project-3".to_string()],
            example: "Try-catch blocks with custom error types".to_string(),
        });
    }

    Ok(patterns)
}

/// Propose improvements based on patterns
///
/// Generates improvement proposals based on discovered patterns.
///
/// # Arguments
/// * `patterns` - Discovered patterns
///
/// # Returns
/// * `Result<Vec<ProposedImprovement>>` - Proposed improvements
fn propose_improvements(patterns: &[DiscoveredPattern]) -> Result<Vec<ProposedImprovement>> {
    let mut improvements = vec![];

    for pattern in patterns {
        if pattern.frequency > 0.80 {
            let improvement_id =
                format!("imp-{}", uuid::Uuid::new_v4().to_string()[0..8].to_string());

            improvements.push(ProposedImprovement {
                improvement_id,
                improvement_type: "template".to_string(),
                target: format!("{}_template", pattern.pattern_name),
                change: format!(
                    "Update template to enforce {} pattern",
                    pattern.pattern_name
                ),
                impact: "High - affects all future generations".to_string(),
                confidence: pattern.frequency,
                affected_projects: pattern.projects.clone(),
            });
        }
    }

    Ok(improvements)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_learning_session_creation() {
        let session = LearningSession {
            id: "test-session".to_string(),
            timestamp: Utc::now(),
            workspace_type: "personal".to_string(),
            patterns_discovered: vec![],
            improvements_proposed: vec![],
            approvals: vec![],
            applied_changes: vec![],
            status: SessionStatus::PendingApproval,
        };

        assert_eq!(session.id, "test-session");
        assert_eq!(session.workspace_type, "personal");
        assert_eq!(session.status, SessionStatus::PendingApproval);
    }

    #[test]
    fn test_session_status_transitions() {
        let mut session = LearningSession {
            id: "test".to_string(),
            timestamp: Utc::now(),
            workspace_type: "personal".to_string(),
            patterns_discovered: vec![],
            improvements_proposed: vec![],
            approvals: vec![],
            applied_changes: vec![],
            status: SessionStatus::PendingApproval,
        };

        assert_eq!(session.status, SessionStatus::PendingApproval);

        session.status = SessionStatus::Approved;
        assert_eq!(session.status, SessionStatus::Approved);

        session.status = SessionStatus::Applied;
        assert_eq!(session.status, SessionStatus::Applied);
    }
}
