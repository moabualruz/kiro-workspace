//! Bulk Learning Coordinator
//!
//! This module coordinates bulk learning across all projects during evolution mode.
//! It scans all eligible projects, extracts patterns, and generates improvement proposals.

use crate::infrastructure::learning::{
    DataFilter, FilteredDataResult, LearningBoundaryEnforcer, LearningError, LearningResult,
    Pattern, PatternType,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Result of bulk learning analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkLearningResult {
    /// Unique session ID
    pub session_id: String,

    /// When the analysis started
    pub started_at: DateTime<Utc>,

    /// When the analysis completed
    pub completed_at: DateTime<Utc>,

    /// Projects analyzed
    pub projects_analyzed: Vec<String>,

    /// Projects skipped (not eligible)
    pub projects_skipped: Vec<String>,

    /// Patterns discovered by type
    pub patterns_by_type: HashMap<String, Vec<DiscoveredPattern>>,

    /// Total patterns discovered
    pub total_patterns: usize,

    /// Data filtering statistics
    pub filtering_stats: FilteringStatistics,

    /// Analysis errors
    pub errors: Vec<String>,

    /// Whether analysis completed successfully
    pub is_successful: bool,
}

/// A discovered pattern with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredPattern {
    /// Pattern name
    pub name: String,

    /// Pattern type
    pub pattern_type: String,

    /// Frequency of pattern (0.0 to 1.0)
    pub frequency: f64,

    /// Projects where pattern was found
    pub projects: Vec<String>,

    /// Example of the pattern
    pub example: String,

    /// Confidence in the pattern (0.0 to 1.0)
    pub confidence: f64,

    /// When the pattern was discovered
    pub discovered_at: DateTime<Utc>,
}

/// Statistics about data filtering during learning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilteringStatistics {
    /// Total data items processed
    pub total_items: usize,

    /// Data items filtered out
    pub filtered_items: usize,

    /// Percentage of data filtered
    pub filter_percentage: f64,

    /// PII instances removed
    pub pii_removed: usize,

    /// Sensitive content removed
    pub sensitive_content_removed: usize,

    /// Business logic removed
    pub business_logic_removed: usize,

    /// Compliance-sensitive content removed
    pub compliance_sensitive_removed: usize,
}

impl FilteringStatistics {
    /// Create new filtering statistics
    pub fn new() -> Self {
        FilteringStatistics {
            total_items: 0,
            filtered_items: 0,
            filter_percentage: 0.0,
            pii_removed: 0,
            sensitive_content_removed: 0,
            business_logic_removed: 0,
            compliance_sensitive_removed: 0,
        }
    }

    /// Update statistics from filtered data result
    pub fn update_from_filter_result(&mut self, result: &FilteredDataResult) {
        self.total_items += 1;
        if result.filtered_size < result.original_size {
            self.filtered_items += 1;
        }
        self.pii_removed += result.pii_removed.len();
        self.sensitive_content_removed += result.filtered_out.len();
        self.business_logic_removed += 0; // Not tracked separately in FilteredDataResult
        self.compliance_sensitive_removed += 0; // Not tracked separately in FilteredDataResult

        if self.total_items > 0 {
            self.filter_percentage = (self.filtered_items as f64 / self.total_items as f64) * 100.0;
        }
    }
}

impl Default for FilteringStatistics {
    fn default() -> Self {
        Self::new()
    }
}

/// Bulk learning coordinator
pub struct BulkLearningCoordinator {
    /// Learning boundary enforcer
    boundary_enforcer: LearningBoundaryEnforcer,

    /// Data filter
    data_filter: DataFilter,
}

impl BulkLearningCoordinator {
    /// Create a new bulk learning coordinator
    pub fn new(boundary_enforcer: LearningBoundaryEnforcer, data_filter: DataFilter) -> Self {
        BulkLearningCoordinator {
            boundary_enforcer,
            data_filter,
        }
    }

    /// Analyze all projects and extract patterns
    pub fn analyze_all_projects(
        &self,
        session_id: String,
        projects: Vec<ProjectData>,
    ) -> LearningResult<BulkLearningResult> {
        let started_at = Utc::now();
        let mut result = BulkLearningResult {
            session_id,
            started_at,
            completed_at: Utc::now(),
            projects_analyzed: Vec::new(),
            projects_skipped: Vec::new(),
            patterns_by_type: HashMap::new(),
            total_patterns: 0,
            filtering_stats: FilteringStatistics::new(),
            errors: Vec::new(),
            is_successful: true,
        };

        for project in projects {
            match self.analyze_project(&project, &mut result.filtering_stats) {
                Ok(patterns) => {
                    result.projects_analyzed.push(project.name.clone());

                    for pattern in patterns {
                        let pattern_type_str = format!("{:?}", pattern.pattern_type);
                        result
                            .patterns_by_type
                            .entry(pattern_type_str)
                            .or_default()
                            .push(DiscoveredPattern {
                                name: pattern.name,
                                pattern_type: format!("{:?}", pattern.pattern_type),
                                frequency: pattern.frequency,
                                projects: vec![project.name.clone()],
                                example: pattern.example,
                                confidence: pattern.confidence,
                                discovered_at: Utc::now(),
                            });

                        result.total_patterns += 1;
                    }
                },
                Err(e) => {
                    result.projects_skipped.push(project.name.clone());
                    result
                        .errors
                        .push(format!("Failed to analyze project {}: {}", project.name, e));
                },
            }
        }

        result.completed_at = Utc::now();
        result.is_successful = result.errors.is_empty();

        Ok(result)
    }

    /// Analyze a single project
    fn analyze_project(
        &self,
        project: &ProjectData,
        filtering_stats: &mut FilteringStatistics,
    ) -> LearningResult<Vec<Pattern>> {
        // Check if project is eligible for learning
        let project_type = match project.project_type.as_str() {
            "personal" => crate::infrastructure::learning::ProjectType::Personal,
            "commercial" => crate::infrastructure::learning::ProjectType::Commercial,
            "open-source" => crate::infrastructure::learning::ProjectType::OpenSource,
            "private" => crate::infrastructure::learning::ProjectType::Private,
            _ => crate::infrastructure::learning::ProjectType::Personal,
        };

        if !self
            .boundary_enforcer
            .is_project_eligible_for_learning(project_type)
        {
            return Err(LearningError::boundary_violation(format!(
                "Project {} is not eligible for learning",
                project.name
            )));
        }

        // Filter project data
        let filtered_data = self.data_filter.filter_code(&project.code)?;
        filtering_stats.update_from_filter_result(&filtered_data);

        // Extract basic patterns from filtered data
        // In a real implementation, this would use PatternAnalyzer
        let patterns = vec![Pattern::new(
            PatternType::Naming,
            format!("{}_pattern", project.name),
            "Naming convention pattern",
            0.8,
            vec![project.name.clone()],
            "camelCase naming convention",
        )];

        Ok(patterns)
    }

    /// Aggregate patterns across projects
    pub fn aggregate_patterns(
        &self,
        patterns_by_type: &HashMap<String, Vec<DiscoveredPattern>>,
    ) -> LearningResult<Vec<AggregatedPattern>> {
        let mut aggregated = Vec::new();

        for (pattern_type, patterns) in patterns_by_type {
            if patterns.is_empty() {
                continue;
            }

            // Calculate frequency across all projects
            let total_projects = patterns.iter().flat_map(|p| &p.projects).count();
            let unique_projects = patterns
                .iter()
                .flat_map(|p| &p.projects)
                .collect::<std::collections::HashSet<_>>()
                .len();

            // Calculate average confidence
            let avg_confidence =
                patterns.iter().map(|p| p.confidence).sum::<f64>() / patterns.len() as f64;

            // Group by name
            let mut by_name: HashMap<String, Vec<&DiscoveredPattern>> = HashMap::new();
            for pattern in patterns {
                by_name
                    .entry(pattern.name.clone())
                    .or_default()
                    .push(pattern);
            }

            for (name, group) in by_name {
                aggregated.push(AggregatedPattern {
                    name,
                    pattern_type: pattern_type.clone(),
                    frequency: (unique_projects as f64 / total_projects.max(1) as f64)
                        .clamp(0.0, 1.0),
                    projects_found: unique_projects,
                    total_occurrences: group.len(),
                    confidence: avg_confidence,
                    examples: group.iter().map(|p| &p.example).cloned().collect(),
                });
            }
        }

        Ok(aggregated)
    }

    /// Identify learning opportunities
    pub fn identify_opportunities(
        &self,
        aggregated_patterns: &[AggregatedPattern],
    ) -> LearningResult<Vec<LearningOpportunity>> {
        let mut opportunities = Vec::new();

        for pattern in aggregated_patterns {
            // High frequency patterns are good candidates for templates/boilerplates
            if pattern.frequency >= 0.7 && pattern.confidence >= 0.8 {
                opportunities.push(LearningOpportunity {
                    pattern_name: pattern.name.clone(),
                    pattern_type: pattern.pattern_type.clone(),
                    opportunity_type: OpportunityType::CreateTemplate,
                    priority: Priority::High,
                    affected_projects: pattern.projects_found,
                    estimated_impact: pattern.frequency,
                    rationale: format!(
                        "Pattern found in {} projects with {:.0}% frequency",
                        pattern.projects_found,
                        pattern.frequency * 100.0
                    ),
                });
            }

            // Medium frequency patterns could improve boilerplates
            if pattern.frequency >= 0.5 && pattern.frequency < 0.7 && pattern.confidence >= 0.75 {
                opportunities.push(LearningOpportunity {
                    pattern_name: pattern.name.clone(),
                    pattern_type: pattern.pattern_type.clone(),
                    opportunity_type: OpportunityType::ImproveBoilerplate,
                    priority: Priority::Medium,
                    affected_projects: pattern.projects_found,
                    estimated_impact: pattern.frequency,
                    rationale: format!(
                        "Pattern found in {} projects with {:.0}% frequency",
                        pattern.projects_found,
                        pattern.frequency * 100.0
                    ),
                });
            }

            // Consistent patterns could become workspace rules
            if pattern.frequency >= 0.8 && pattern.confidence >= 0.85 {
                opportunities.push(LearningOpportunity {
                    pattern_name: pattern.name.clone(),
                    pattern_type: pattern.pattern_type.clone(),
                    opportunity_type: OpportunityType::CreateRule,
                    priority: Priority::High,
                    affected_projects: pattern.projects_found,
                    estimated_impact: pattern.frequency,
                    rationale: format!(
                        "Highly consistent pattern found in {} projects",
                        pattern.projects_found
                    ),
                });
            }
        }

        Ok(opportunities)
    }
}

/// Project data for analysis
#[derive(Debug, Clone)]
pub struct ProjectData {
    /// Project name
    pub name: String,

    /// Project type
    pub project_type: String,

    /// Project code
    pub code: String,
}

/// Aggregated pattern across projects
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedPattern {
    /// Pattern name
    pub name: String,

    /// Pattern type
    pub pattern_type: String,

    /// Frequency across projects (0.0 to 1.0)
    pub frequency: f64,

    /// Number of projects where pattern was found
    pub projects_found: usize,

    /// Total occurrences of pattern
    pub total_occurrences: usize,

    /// Confidence in the pattern (0.0 to 1.0)
    pub confidence: f64,

    /// Examples of the pattern
    pub examples: Vec<String>,
}

/// Learning opportunity identified from patterns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningOpportunity {
    /// Pattern name
    pub pattern_name: String,

    /// Pattern type
    pub pattern_type: String,

    /// Type of opportunity
    pub opportunity_type: OpportunityType,

    /// Priority of opportunity
    pub priority: Priority,

    /// Number of projects affected
    pub affected_projects: usize,

    /// Estimated impact (0.0 to 1.0)
    pub estimated_impact: f64,

    /// Rationale for the opportunity
    pub rationale: String,
}

/// Type of learning opportunity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpportunityType {
    /// Create a new template
    CreateTemplate,

    /// Improve an existing boilerplate
    ImproveBoilerplate,

    /// Create a new workspace rule
    CreateRule,

    /// Update an existing rule
    UpdateRule,

    /// Standardize naming convention
    StandardizeNaming,
}

impl std::fmt::Display for OpportunityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpportunityType::CreateTemplate => write!(f, "CreateTemplate"),
            OpportunityType::ImproveBoilerplate => write!(f, "ImproveBoilerplate"),
            OpportunityType::CreateRule => write!(f, "CreateRule"),
            OpportunityType::UpdateRule => write!(f, "UpdateRule"),
            OpportunityType::StandardizeNaming => write!(f, "StandardizeNaming"),
        }
    }
}

/// Priority of a learning opportunity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    /// Low priority
    Low,

    /// Medium priority
    Medium,

    /// High priority
    High,

    /// Critical priority
    Critical,
}

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Priority::Low => write!(f, "Low"),
            Priority::Medium => write!(f, "Medium"),
            Priority::High => write!(f, "High"),
            Priority::Critical => write!(f, "Critical"),
        }
    }
}
