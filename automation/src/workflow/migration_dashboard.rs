use super::hybrid_mode::{AdoptionStats, MigrationLevel};
use super::migration_orchestrator::{MigrationRecord, MigrationStatistics, MigrationStatus};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Migration dashboard display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationDashboard {
    /// Overall adoption statistics
    pub adoption_stats: AdoptionStats,
    /// Migration statistics
    pub migration_stats: MigrationStatistics,
    /// Project migration statuses
    pub project_statuses: Vec<ProjectMigrationStatus>,
    /// Recommendations
    pub recommendations: Vec<MigrationRecommendation>,
    /// Last updated timestamp
    pub last_updated: String,
}

/// Project migration status display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMigrationStatus {
    /// Project name
    pub project_name: String,
    /// Current migration level
    pub current_level: MigrationLevel,
    /// Migration status
    pub migration_status: MigrationStatus,
    /// Progress percentage
    pub progress_percentage: f64,
    /// Steps completed
    pub steps_completed: usize,
    /// Total steps
    pub total_steps: usize,
    /// Current step
    pub current_step: Option<String>,
    /// Error message if failed
    pub error_message: Option<String>,
    /// Rollback available
    pub rollback_available: bool,
    /// Rollback expiration date
    pub rollback_expiration: Option<String>,
}

/// Migration recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationRecommendation {
    /// Project name
    pub project_name: String,
    /// Current level
    pub current_level: MigrationLevel,
    /// Recommended next level
    pub recommended_level: MigrationLevel,
    /// Reason for recommendation
    pub reason: String,
    /// Benefits of migration
    pub benefits: Vec<String>,
    /// Estimated effort
    pub estimated_effort: String,
    /// Risk level
    pub risk_level: RiskLevel,
}

/// Risk level for migration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    /// Low risk
    Low,
    /// Medium risk
    Medium,
    /// High risk
    High,
}

impl std::fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskLevel::Low => write!(f, "Low"),
            RiskLevel::Medium => write!(f, "Medium"),
            RiskLevel::High => write!(f, "High"),
        }
    }
}

/// Migration dashboard builder
pub struct MigrationDashboardBuilder {
    adoption_stats: Option<AdoptionStats>,
    migration_stats: Option<MigrationStatistics>,
    project_statuses: Vec<ProjectMigrationStatus>,
    recommendations: Vec<MigrationRecommendation>,
}

impl MigrationDashboardBuilder {
    /// Create new dashboard builder
    pub fn new() -> Self {
        MigrationDashboardBuilder {
            adoption_stats: None,
            migration_stats: None,
            project_statuses: Vec::new(),
            recommendations: Vec::new(),
        }
    }

    /// Set adoption statistics
    pub fn with_adoption_stats(mut self, stats: AdoptionStats) -> Self {
        self.adoption_stats = Some(stats);
        self
    }

    /// Set migration statistics
    pub fn with_migration_stats(mut self, stats: MigrationStatistics) -> Self {
        self.migration_stats = Some(stats);
        self
    }

    /// Add project status
    pub fn add_project_status(mut self, status: ProjectMigrationStatus) -> Self {
        self.project_statuses.push(status);
        self
    }

    /// Add recommendation
    pub fn add_recommendation(mut self, recommendation: MigrationRecommendation) -> Self {
        self.recommendations.push(recommendation);
        self
    }

    /// Build dashboard
    pub fn build(self) -> MigrationDashboard {
        MigrationDashboard {
            adoption_stats: self.adoption_stats.unwrap_or_default(),
            migration_stats: self.migration_stats.unwrap_or_default(),
            project_statuses: self.project_statuses,
            recommendations: self.recommendations,
            last_updated: chrono::Utc::now().to_rfc3339(),
        }
    }
}

impl Default for MigrationDashboardBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Migration dashboard manager
pub struct MigrationDashboardManager {
    /// Current dashboard
    dashboard: MigrationDashboard,
}

impl MigrationDashboardManager {
    /// Create new dashboard manager
    pub fn new() -> Self {
        MigrationDashboardManager {
            dashboard: MigrationDashboard {
                adoption_stats: AdoptionStats::default(),
                migration_stats: MigrationStatistics::default(),
                project_statuses: Vec::new(),
                recommendations: Vec::new(),
                last_updated: chrono::Utc::now().to_rfc3339(),
            },
        }
    }

    /// Update dashboard
    pub fn update_dashboard(&mut self, dashboard: MigrationDashboard) {
        self.dashboard = dashboard;
    }

    /// Get current dashboard
    pub fn get_dashboard(&self) -> &MigrationDashboard {
        &self.dashboard
    }

    /// Get dashboard as JSON
    pub fn get_dashboard_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.dashboard)
    }

    /// Get dashboard as formatted text
    pub fn get_dashboard_text(&self) -> String {
        let mut output = String::new();

        output.push_str("=== Migration Dashboard ===\n\n");

        // Adoption Statistics
        output.push_str("Adoption Statistics:\n");
        output.push_str(&format!(
            "  Total Projects: {}\n",
            self.dashboard.adoption_stats.total_projects
        ));
        output.push_str(&format!(
            "  Adoption Rate: {:.1}%\n",
            self.dashboard.adoption_stats.adoption_percentage()
        ));
        output.push_str(&format!(
            "  Average Level: {:.2}\n",
            self.dashboard.adoption_stats.average_level()
        ));
        output.push_str(&format!(
            "  Unmanaged: {}\n",
            self.dashboard.adoption_stats.unmanaged_count
        ));
        output.push_str(&format!(
            "  Metadata: {}\n",
            self.dashboard.adoption_stats.metadata_count
        ));
        output.push_str(&format!(
            "  Generation: {}\n",
            self.dashboard.adoption_stats.generation_count
        ));
        output.push_str(&format!(
            "  Automation: {}\n",
            self.dashboard.adoption_stats.automation_count
        ));
        output.push_str(&format!(
            "  Full: {}\n\n",
            self.dashboard.adoption_stats.full_count
        ));

        // Migration Statistics
        output.push_str("Migration Statistics:\n");
        output.push_str(&format!(
            "  Total Migrations: {}\n",
            self.dashboard.migration_stats.total
        ));
        output.push_str(&format!(
            "  In Progress: {}\n",
            self.dashboard.migration_stats.in_progress
        ));
        output.push_str(&format!(
            "  Completed: {}\n",
            self.dashboard.migration_stats.completed
        ));
        output.push_str(&format!(
            "  Failed: {}\n",
            self.dashboard.migration_stats.failed
        ));
        output.push_str(&format!(
            "  Success Rate: {:.1}%\n\n",
            self.dashboard.migration_stats.success_rate()
        ));

        // Project Statuses
        if !self.dashboard.project_statuses.is_empty() {
            output.push_str("Project Migration Status:\n");
            for status in &self.dashboard.project_statuses {
                output.push_str(&format!(
                    "  {} ({})\n",
                    status.project_name, status.current_level
                ));
                output.push_str(&format!(
                    "    Status: {} ({:.0}%)\n",
                    status.migration_status, status.progress_percentage
                ));
                if let Some(step) = &status.current_step {
                    output.push_str(&format!("    Current Step: {}\n", step));
                }
                if let Some(error) = &status.error_message {
                    output.push_str(&format!("    Error: {}\n", error));
                }
            }
            output.push_str("\n");
        }

        // Recommendations
        if !self.dashboard.recommendations.is_empty() {
            output.push_str("Recommendations:\n");
            for rec in &self.dashboard.recommendations {
                output.push_str(&format!(
                    "  {} -> {} (Risk: {})\n",
                    rec.project_name, rec.recommended_level, rec.risk_level
                ));
                output.push_str(&format!("    Reason: {}\n", rec.reason));
                output.push_str(&format!("    Effort: {}\n", rec.estimated_effort));
                if !rec.benefits.is_empty() {
                    output.push_str("    Benefits:\n");
                    for benefit in &rec.benefits {
                        output.push_str(&format!("      - {}\n", benefit));
                    }
                }
            }
        }

        output.push_str(&format!(
            "\nLast Updated: {}\n",
            self.dashboard.last_updated
        ));

        output
    }

    /// Get projects by status
    pub fn get_projects_by_status(&self, status: MigrationStatus) -> Vec<String> {
        self.dashboard
            .project_statuses
            .iter()
            .filter(|p| p.migration_status == status)
            .map(|p| p.project_name.clone())
            .collect()
    }

    /// Get projects needing attention
    pub fn get_projects_needing_attention(&self) -> Vec<String> {
        self.dashboard
            .project_statuses
            .iter()
            .filter(|p| {
                p.migration_status == MigrationStatus::Failed
                    || p.migration_status == MigrationStatus::InProgress
            })
            .map(|p| p.project_name.clone())
            .collect()
    }

    /// Get rollback candidates
    pub fn get_rollback_candidates(&self) -> Vec<String> {
        self.dashboard
            .project_statuses
            .iter()
            .filter(|p| p.rollback_available)
            .map(|p| p.project_name.clone())
            .collect()
    }
}

impl Default for MigrationDashboardManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_dashboard_builder() {
        let dashboard = MigrationDashboardBuilder::new()
            .with_adoption_stats(AdoptionStats {
                total_projects: 10,
                unmanaged_count: 3,
                metadata_count: 2,
                generation_count: 3,
                automation_count: 1,
                full_count: 1,
            })
            .build();

        assert_eq!(dashboard.adoption_stats.total_projects, 10);
    }

    #[test]
    fn test_migration_dashboard_manager() {
        let mut manager = MigrationDashboardManager::new();

        let dashboard = MigrationDashboardBuilder::new()
            .with_adoption_stats(AdoptionStats {
                total_projects: 5,
                unmanaged_count: 2,
                metadata_count: 1,
                generation_count: 1,
                automation_count: 1,
                full_count: 0,
            })
            .build();

        manager.update_dashboard(dashboard);

        let text = manager.get_dashboard_text();
        assert!(text.contains("Migration Dashboard"));
        assert!(text.contains("Total Projects: 5"));
    }

    #[test]
    fn test_project_migration_status() {
        let status = ProjectMigrationStatus {
            project_name: "project-a".to_string(),
            current_level: MigrationLevel::Metadata,
            migration_status: MigrationStatus::InProgress,
            progress_percentage: 50.0,
            steps_completed: 2,
            total_steps: 4,
            current_step: Some("enable-generation".to_string()),
            error_message: None,
            rollback_available: true,
            rollback_expiration: Some("2025-12-18".to_string()),
        };

        assert_eq!(status.project_name, "project-a");
        assert_eq!(status.progress_percentage, 50.0);
    }
}
