//! Template precedence and conflict resolution engine
//!
//! Provides template selection based on priority hierarchy and conflict resolution
//! for templates that apply to the same file.

use crate::infrastructure::generation::{
    GenerationError, GenerationResult, Template, TemplateContext,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Priority levels for template selection
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TemplatePriority {
    /// Default templates (lowest priority)
    Default = 0,
    /// Language/framework templates
    LanguageFramework = 1,
    /// Workspace-level templates
    Workspace = 2,
    /// Product-level templates (for grouped projects)
    Product = 3,
    /// Project-specific templates (highest priority)
    Project = 4,
}

impl TemplatePriority {
    /// Get priority level as string
    pub fn as_str(&self) -> &'static str {
        match self {
            TemplatePriority::Default => "default",
            TemplatePriority::LanguageFramework => "language_framework",
            TemplatePriority::Workspace => "workspace",
            TemplatePriority::Product => "product",
            TemplatePriority::Project => "project",
        }
    }

    /// Parse priority from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "default" => Some(TemplatePriority::Default),
            "language_framework" => Some(TemplatePriority::LanguageFramework),
            "workspace" => Some(TemplatePriority::Workspace),
            "product" => Some(TemplatePriority::Product),
            "project" => Some(TemplatePriority::Project),
            _ => None,
        }
    }
}

/// Template with priority information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrioritizedTemplate {
    /// The template
    pub template: Template,
    /// Priority level
    pub priority: TemplatePriority,
    /// Source path (for debugging)
    pub source: String,
}

impl PrioritizedTemplate {
    /// Create new prioritized template
    pub fn new(template: Template, priority: TemplatePriority, source: impl Into<String>) -> Self {
        PrioritizedTemplate {
            template,
            priority,
            source: source.into(),
        }
    }
}

/// Override marker in template content
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OverrideMarker {
    /// Override parent template completely
    Override,
    /// Merge with parent template
    Merge,
    /// Skip this template
    Skip,
}

impl OverrideMarker {
    /// Parse marker from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "@override" => Some(OverrideMarker::Override),
            "@merge" => Some(OverrideMarker::Merge),
            "@skip" => Some(OverrideMarker::Skip),
            _ => None,
        }
    }

    /// Get marker as string
    pub fn as_str(&self) -> &'static str {
        match self {
            OverrideMarker::Override => "@override",
            OverrideMarker::Merge => "@merge",
            OverrideMarker::Skip => "@skip",
        }
    }
}

/// Conflict between templates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateConflict {
    /// File path that has conflict
    pub file_path: String,
    /// Templates that conflict
    pub conflicting_templates: Vec<PrioritizedTemplate>,
    /// Conflict description
    pub description: String,
}

/// Resolution for a conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictResolution {
    /// Conflict that was resolved
    pub conflict: TemplateConflict,
    /// Resolution strategy used
    pub strategy: String,
    /// Resolved template
    pub resolved_template: Template,
}

/// Template precedence engine
pub struct TemplatePrecedenceEngine {
    /// Templates grouped by priority
    templates_by_priority: HashMap<TemplatePriority, Vec<PrioritizedTemplate>>,
}

impl TemplatePrecedenceEngine {
    /// Create new precedence engine
    pub fn new() -> Self {
        TemplatePrecedenceEngine {
            templates_by_priority: HashMap::new(),
        }
    }

    /// Register template with priority
    pub fn register_template(
        &mut self,
        template: Template,
        priority: TemplatePriority,
        source: impl Into<String>,
    ) -> GenerationResult<()> {
        template.validate()?;

        let prioritized = PrioritizedTemplate::new(template, priority, source);
        self.templates_by_priority
            .entry(priority)
            .or_default()
            .push(prioritized);

        Ok(())
    }

    /// Select template for file based on priority
    pub fn select_template(
        &self,
        file_path: &str,
        context: &TemplateContext,
    ) -> GenerationResult<Template> {
        // Priority order from highest to lowest
        let priority_order = [
            TemplatePriority::Project,
            TemplatePriority::Product,
            TemplatePriority::Workspace,
            TemplatePriority::LanguageFramework,
            TemplatePriority::Default,
        ];

        for priority in &priority_order {
            if let Some(templates) = self.templates_by_priority.get(priority) {
                for prioritized in templates {
                    if self.template_matches(&prioritized.template, file_path, context) {
                        return Ok(prioritized.template.clone());
                    }
                }
            }
        }

        Err(GenerationError::template(format!(
            "No template found for file: {}",
            file_path
        )))
    }

    /// Find all templates that match file
    pub fn find_matching_templates(
        &self,
        file_path: &str,
        context: &TemplateContext,
    ) -> GenerationResult<Vec<PrioritizedTemplate>> {
        let mut matching = Vec::new();

        for templates in self.templates_by_priority.values() {
            for prioritized in templates {
                if self.template_matches(&prioritized.template, file_path, context) {
                    matching.push(prioritized.clone());
                }
            }
        }

        // Sort by priority (highest first)
        matching.sort_by_key(|a| std::cmp::Reverse(a.priority));

        Ok(matching)
    }

    /// Resolve conflicts between templates
    pub fn resolve_conflicts(
        &self,
        mut templates: Vec<PrioritizedTemplate>,
    ) -> GenerationResult<Template> {
        if templates.is_empty() {
            return Err(GenerationError::template("No templates to resolve"));
        }

        if templates.len() == 1 {
            return Ok(templates[0].template.clone());
        }

        // Sort by priority (highest first)
        templates.sort_by_key(|a| std::cmp::Reverse(a.priority));

        // Check for explicit override markers
        for template in &templates {
            if let Some(marker) = self.extract_override_marker(&template.template.content) {
                match marker {
                    OverrideMarker::Override => {
                        // Use this template, ignore others
                        return Ok(template.template.clone());
                    },
                    OverrideMarker::Skip => {
                        // Skip this template, continue with others
                        continue;
                    },
                    OverrideMarker::Merge => {
                        // Merge with others
                        break;
                    },
                }
            }
        }

        // Default: use highest priority template
        Ok(templates[0].template.clone())
    }

    /// Apply template inheritance chain
    pub fn apply_inheritance(&self, template: &Template) -> GenerationResult<Template> {
        // For now, return template as-is
        // Inheritance chain resolution would be implemented here
        Ok(template.clone())
    }

    /// Check if template matches file
    fn template_matches(
        &self,
        template: &Template,
        file_path: &str,
        _context: &TemplateContext,
    ) -> bool {
        // Match based on template type and file extension
        // This is a simple implementation that can be extended

        // Check if template type matches file type
        let file_ext = std::path::Path::new(file_path)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        // Match template type to file extension
        match template.template_type.as_str() {
            "controller" => file_ext == "ts" || file_ext == "js",
            "service" => file_ext == "ts" || file_ext == "js",
            "entity" => file_ext == "ts" || file_ext == "js",
            "module" => file_ext == "ts" || file_ext == "js",
            "component" => file_ext == "tsx" || file_ext == "jsx",
            "style" => file_ext == "css" || file_ext == "scss",
            "config" => file_ext == "json" || file_ext == "yaml" || file_ext == "yml",
            _ => true, // Default: match any file
        }
    }

    /// Extract override marker from template content
    pub fn extract_override_marker(&self, content: &str) -> Option<OverrideMarker> {
        // Check first line for override marker
        for line in content.lines().take(5) {
            let trimmed = line.trim();
            if let Some(marker) = OverrideMarker::from_str(trimmed) {
                return Some(marker);
            }
        }
        None
    }
}

impl Default for TemplatePrecedenceEngine {
    fn default() -> Self {
        Self::new()
    }
}
