/// Organizational Needs Documenter
/// Documents new organizational needs identified during consolidation
/// 
/// This module provides functionality to:
/// - Identify new organizational needs
/// - Document needs for future consideration
/// - Create recommendations for workspace evolution
/// - Track needs that don't require new folders

use std::collections::HashMap;

/// Represents an organizational need identified during consolidation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganizationalNeed {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: NeedCategory,
    pub priority: Priority,
    pub identified_in: String,
    pub rationale: String,
    pub potential_solution: Option<String>,
    pub estimated_effort: String,
}

/// Category of organizational need
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeedCategory {
    ProcessImprovement,
    DocumentationGap,
    ToolingEnhancement,
    StructuralOptimization,
    GovernanceUpdate,
    TrainingNeed,
    AutomationOpportunity,
    Other,
}

impl NeedCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            NeedCategory::ProcessImprovement => "Process Improvement",
            NeedCategory::DocumentationGap => "Documentation Gap",
            NeedCategory::ToolingEnhancement => "Tooling Enhancement",
            NeedCategory::StructuralOptimization => "Structural Optimization",
            NeedCategory::GovernanceUpdate => "Governance Update",
            NeedCategory::TrainingNeed => "Training Need",
            NeedCategory::AutomationOpportunity => "Automation Opportunity",
            NeedCategory::Other => "Other",
        }
    }
}

/// Priority level for organizational need
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

impl Priority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
            Priority::Critical => "Critical",
        }
    }
}

/// Result of organizational needs documentation
#[derive(Debug, Clone)]
pub struct OrganizationalNeedsDocumentationResult {
    pub success: bool,
    pub needs_documented: usize,
    pub documentation: Option<OrganizationalNeedsDocumentation>,
    pub error_message: Option<String>,
}

/// Complete organizational needs documentation
#[derive(Debug, Clone)]
pub struct OrganizationalNeedsDocumentation {
    pub needs: Vec<OrganizationalNeed>,
    pub summary: NeedsSummary,
    pub recommendations: Vec<String>,
    pub next_steps: Vec<String>,
}

/// Summary of organizational needs
#[derive(Debug, Clone)]
pub struct NeedsSummary {
    pub total_needs: usize,
    pub critical_needs: usize,
    pub high_priority_needs: usize,
    pub needs_by_category: HashMap<String, usize>,
    pub total_estimated_effort: String,
}

/// Organizational Needs Documenter
pub struct OrganizationalNeedsDocumenter {
    needs: Vec<OrganizationalNeed>,
    recommendations: Vec<String>,
    next_steps: Vec<String>,
}

impl OrganizationalNeedsDocumenter {
    /// Create a new organizational needs documenter
    pub fn new() -> Self {
        OrganizationalNeedsDocumenter {
            needs: Vec::new(),
            recommendations: Vec::new(),
            next_steps: Vec::new(),
        }
    }
    
    /// Add an organizational need
    pub fn add_need(&mut self, need: OrganizationalNeed) {
        self.needs.push(need);
    }
    
    /// Add multiple organizational needs
    pub fn add_needs(&mut self, needs: Vec<OrganizationalNeed>) {
        self.needs.extend(needs);
    }
    
    /// Add a recommendation
    pub fn add_recommendation(&mut self, recommendation: String) {
        self.recommendations.push(recommendation);
    }
    
    /// Add multiple recommendations
    pub fn add_recommendations(&mut self, recommendations: Vec<String>) {
        self.recommendations.extend(recommendations);
    }
    
    /// Add a next step
    pub fn add_next_step(&mut self, step: String) {
        self.next_steps.push(step);
    }
    
    /// Add multiple next steps
    pub fn add_next_steps(&mut self, steps: Vec<String>) {
        self.next_steps.extend(steps);
    }
    
    /// Generate the organizational needs documentation
    pub fn generate_documentation(&self) -> OrganizationalNeedsDocumentationResult {
        if self.needs.is_empty() {
            return OrganizationalNeedsDocumentationResult {
                success: true,
                needs_documented: 0,
                documentation: Some(OrganizationalNeedsDocumentation {
                    needs: vec![],
                    summary: NeedsSummary {
                        total_needs: 0,
                        critical_needs: 0,
                        high_priority_needs: 0,
                        needs_by_category: HashMap::new(),
                        total_estimated_effort: "0 hours".to_string(),
                    },
                    recommendations: self.recommendations.clone(),
                    next_steps: self.next_steps.clone(),
                }),
                error_message: None,
            };
        }
        
        // Calculate summary statistics
        let critical_needs = self.needs.iter()
            .filter(|n| n.priority == Priority::Critical)
            .count();
        
        let high_priority_needs = self.needs.iter()
            .filter(|n| n.priority == Priority::High)
            .count();
        
        // Count needs by category
        let mut needs_by_category: HashMap<String, usize> = HashMap::new();
        for need in &self.needs {
            let category_name = need.category.as_str().to_string();
            *needs_by_category.entry(category_name).or_insert(0) += 1;
        }
        
        let summary = NeedsSummary {
            total_needs: self.needs.len(),
            critical_needs,
            high_priority_needs,
            needs_by_category,
            total_estimated_effort: self.calculate_total_effort(),
        };
        
        let documentation = OrganizationalNeedsDocumentation {
            needs: self.needs.clone(),
            summary,
            recommendations: self.recommendations.clone(),
            next_steps: self.next_steps.clone(),
        };
        
        OrganizationalNeedsDocumentationResult {
            success: true,
            needs_documented: self.needs.len(),
            documentation: Some(documentation),
            error_message: None,
        }
    }
    
    /// Calculate total estimated effort
    fn calculate_total_effort(&self) -> String {
        // Simple effort calculation - in a real system this would be more sophisticated
        let total_hours: usize = self.needs.iter()
            .filter_map(|n| {
                n.estimated_effort.split_whitespace()
                    .next()
                    .and_then(|s| s.parse::<usize>().ok())
            })
            .sum();
        
        if total_hours == 0 {
            "Unknown".to_string()
        } else {
            format!("{} hours", total_hours)
        }
    }
    
    /// Generate markdown documentation
    pub fn generate_markdown(&self) -> String {
        let mut markdown = String::new();
        
        markdown.push_str("# Organizational Needs Documentation\n\n");
        markdown.push_str(&format!("**Total Needs Identified**: {}\n", self.needs.len()));
        markdown.push_str(&format!("**Critical Needs**: {}\n", 
            self.needs.iter().filter(|n| n.priority == Priority::Critical).count()));
        markdown.push_str(&format!("**High Priority Needs**: {}\n\n", 
            self.needs.iter().filter(|n| n.priority == Priority::High).count()));
        
        // Needs by category
        markdown.push_str("## Needs by Category\n\n");
        let mut categories: Vec<_> = self.needs.iter()
            .map(|n| n.category.as_str())
            .collect();
        categories.sort();
        categories.dedup();
        
        for category in categories {
            let count = self.needs.iter()
                .filter(|n| n.category.as_str() == category)
                .count();
            markdown.push_str(&format!("- **{}**: {} needs\n", category, count));
        }
        markdown.push_str("\n");
        
        // Detailed needs
        markdown.push_str("## Detailed Needs\n\n");
        
        // Sort by priority (critical first)
        let mut sorted_needs = self.needs.clone();
        sorted_needs.sort_by(|a, b| b.priority.cmp(&a.priority));
        
        for need in sorted_needs {
            markdown.push_str(&format!("### {} ({})\n\n", need.title, need.priority.as_str()));
            markdown.push_str(&format!("**Category**: {}\n", need.category.as_str()));
            markdown.push_str(&format!("**Description**: {}\n", need.description));
            markdown.push_str(&format!("**Identified In**: {}\n", need.identified_in));
            markdown.push_str(&format!("**Rationale**: {}\n", need.rationale));
            
            if let Some(solution) = &need.potential_solution {
                markdown.push_str(&format!("**Potential Solution**: {}\n", solution));
            }
            
            markdown.push_str(&format!("**Estimated Effort**: {}\n\n", need.estimated_effort));
        }
        
        // Recommendations
        if !self.recommendations.is_empty() {
            markdown.push_str("## Recommendations\n\n");
            for (i, rec) in self.recommendations.iter().enumerate() {
                markdown.push_str(&format!("{}. {}\n", i + 1, rec));
            }
            markdown.push_str("\n");
        }
        
        // Next steps
        if !self.next_steps.is_empty() {
            markdown.push_str("## Next Steps\n\n");
            for (i, step) in self.next_steps.iter().enumerate() {
                markdown.push_str(&format!("{}. {}\n", i + 1, step));
            }
            markdown.push_str("\n");
        }
        
        markdown
    }
}

impl Default for OrganizationalNeedsDocumenter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_organizational_needs_documenter_creation() {
        let documenter = OrganizationalNeedsDocumenter::new();
        assert_eq!(documenter.needs.len(), 0);
        assert_eq!(documenter.recommendations.len(), 0);
        assert_eq!(documenter.next_steps.len(), 0);
    }
    
    #[test]
    fn test_add_need() {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        let need = OrganizationalNeed {
            id: "need-001".to_string(),
            title: "Automated Testing Framework".to_string(),
            description: "Need for automated testing across all projects".to_string(),
            category: NeedCategory::ToolingEnhancement,
            priority: Priority::High,
            identified_in: "Phase 6 Audit".to_string(),
            rationale: "Improve code quality and reduce manual testing".to_string(),
            potential_solution: Some("Implement CI/CD pipeline".to_string()),
            estimated_effort: "40 hours".to_string(),
        };
        
        documenter.add_need(need.clone());
        assert_eq!(documenter.needs.len(), 1);
        assert_eq!(documenter.needs[0], need);
    }
    
    #[test]
    fn test_add_recommendation() {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_recommendation("Establish testing standards".to_string());
        assert_eq!(documenter.recommendations.len(), 1);
    }
    
    #[test]
    fn test_add_next_step() {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_next_step("Review testing requirements".to_string());
        assert_eq!(documenter.next_steps.len(), 1);
    }
    
    #[test]
    fn test_generate_documentation_empty() {
        let documenter = OrganizationalNeedsDocumenter::new();
        let result = documenter.generate_documentation();
        
        assert!(result.success);
        assert_eq!(result.needs_documented, 0);
        assert!(result.documentation.is_some());
    }
    
    #[test]
    fn test_generate_documentation_with_needs() {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        
        let need1 = OrganizationalNeed {
            id: "need-001".to_string(),
            title: "Testing Framework".to_string(),
            description: "Need for testing".to_string(),
            category: NeedCategory::ToolingEnhancement,
            priority: Priority::High,
            identified_in: "Audit".to_string(),
            rationale: "Improve quality".to_string(),
            potential_solution: Some("CI/CD".to_string()),
            estimated_effort: "40 hours".to_string(),
        };
        
        let need2 = OrganizationalNeed {
            id: "need-002".to_string(),
            title: "Documentation Standards".to_string(),
            description: "Need for documentation".to_string(),
            category: NeedCategory::DocumentationGap,
            priority: Priority::Medium,
            identified_in: "Audit".to_string(),
            rationale: "Improve clarity".to_string(),
            potential_solution: None,
            estimated_effort: "20 hours".to_string(),
        };
        
        documenter.add_need(need1);
        documenter.add_need(need2);
        
        let result = documenter.generate_documentation();
        
        assert!(result.success);
        assert_eq!(result.needs_documented, 2);
        
        let doc = result.documentation.unwrap();
        assert_eq!(doc.summary.total_needs, 2);
        assert_eq!(doc.summary.high_priority_needs, 1);
    }
    
    #[test]
    fn test_generate_markdown() {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        
        let need = OrganizationalNeed {
            id: "need-001".to_string(),
            title: "Testing Framework".to_string(),
            description: "Need for testing".to_string(),
            category: NeedCategory::ToolingEnhancement,
            priority: Priority::High,
            identified_in: "Audit".to_string(),
            rationale: "Improve quality".to_string(),
            potential_solution: Some("CI/CD".to_string()),
            estimated_effort: "40 hours".to_string(),
        };
        
        documenter.add_need(need);
        documenter.add_recommendation("Establish testing standards".to_string());
        documenter.add_next_step("Review requirements".to_string());
        
        let markdown = documenter.generate_markdown();
        
        assert!(markdown.contains("# Organizational Needs Documentation"));
        assert!(markdown.contains("Testing Framework"));
        assert!(markdown.contains("Establish testing standards"));
        assert!(markdown.contains("Review requirements"));
    }
    
    #[test]
    fn test_priority_ordering() {
        assert!(Priority::Critical > Priority::High);
        assert!(Priority::High > Priority::Medium);
        assert!(Priority::Medium > Priority::Low);
    }
    
    #[test]
    fn test_category_as_str() {
        assert_eq!(NeedCategory::ProcessImprovement.as_str(), "Process Improvement");
        assert_eq!(NeedCategory::DocumentationGap.as_str(), "Documentation Gap");
        assert_eq!(NeedCategory::ToolingEnhancement.as_str(), "Tooling Enhancement");
    }
}
