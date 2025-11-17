//! Template precedence and conflict resolution engine
//!
//! Provides template selection based on priority hierarchy and conflict resolution
//! for templates that apply to the same file.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::generation::{GenerationError, GenerationResult, Template, TemplateContext};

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
            .or_insert_with(Vec::new)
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
        matching.sort_by(|a, b| b.priority.cmp(&a.priority));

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
        templates.sort_by(|a, b| b.priority.cmp(&a.priority));

        // Check for explicit override markers
        for template in &templates {
            if let Some(marker) = self.extract_override_marker(&template.template.content) {
                match marker {
                    OverrideMarker::Override => {
                        // Use this template, ignore others
                        return Ok(template.template.clone());
                    }
                    OverrideMarker::Skip => {
                        // Skip this template, continue with others
                        continue;
                    }
                    OverrideMarker::Merge => {
                        // Merge with others
                        break;
                    }
                }
            }
        }

        // Default: use highest priority template
        Ok(templates[0].template.clone())
    }

    /// Apply template inheritance chain
    pub fn apply_inheritance(
        &self,
        template: &Template,
    ) -> GenerationResult<Template> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_ordering() {
        assert!(TemplatePriority::Project > TemplatePriority::Product);
        assert!(TemplatePriority::Product > TemplatePriority::Workspace);
        assert!(TemplatePriority::Workspace > TemplatePriority::LanguageFramework);
        assert!(TemplatePriority::LanguageFramework > TemplatePriority::Default);
    }

    #[test]
    fn test_priority_from_str() {
        assert_eq!(
            TemplatePriority::from_str("project"),
            Some(TemplatePriority::Project)
        );
        assert_eq!(
            TemplatePriority::from_str("workspace"),
            Some(TemplatePriority::Workspace)
        );
        assert_eq!(TemplatePriority::from_str("invalid"), None);
    }

    #[test]
    fn test_override_marker_parsing() {
        assert_eq!(
            OverrideMarker::from_str("@override"),
            Some(OverrideMarker::Override)
        );
        assert_eq!(
            OverrideMarker::from_str("@merge"),
            Some(OverrideMarker::Merge)
        );
        assert_eq!(
            OverrideMarker::from_str("@skip"),
            Some(OverrideMarker::Skip)
        );
        assert_eq!(OverrideMarker::from_str("invalid"), None);
    }

    #[test]
    fn test_precedence_engine_creation() {
        let engine = TemplatePrecedenceEngine::new();
        assert_eq!(engine.templates_by_priority.len(), 0);
    }

    #[test]
    fn test_register_template() {
        let mut engine = TemplatePrecedenceEngine::new();
        let template = Template::new("test", "1.0.0", "content", "controller");

        let result = engine.register_template(
            template,
            TemplatePriority::Project,
            "test_source",
        );

        assert!(result.is_ok());
        assert_eq!(engine.templates_by_priority.len(), 1);
    }

    #[test]
    fn test_select_template_highest_priority() {
        let mut engine = TemplatePrecedenceEngine::new();

        let default_template = Template::new("default", "1.0.0", "default content", "controller");
        let project_template = Template::new("project", "1.0.0", "project content", "controller");

        engine
            .register_template(
                default_template,
                TemplatePriority::Default,
                "default_source",
            )
            .unwrap();
        engine
            .register_template(
                project_template,
                TemplatePriority::Project,
                "project_source",
            )
            .unwrap();

        let context = TemplateContext::new();
        let selected = engine.select_template("test.ts", &context).unwrap();

        assert_eq!(selected.name, "project");
    }

    #[test]
    fn test_find_matching_templates() {
        let mut engine = TemplatePrecedenceEngine::new();

        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        engine
            .register_template(template1, TemplatePriority::Workspace, "source1")
            .unwrap();
        engine
            .register_template(template2, TemplatePriority::Project, "source2")
            .unwrap();

        let context = TemplateContext::new();
        let matching = engine.find_matching_templates("test.ts", &context).unwrap();

        assert_eq!(matching.len(), 2);
        // Should be sorted by priority (highest first)
        assert_eq!(matching[0].priority, TemplatePriority::Project);
        assert_eq!(matching[1].priority, TemplatePriority::Workspace);
    }

    #[test]
    fn test_resolve_conflicts_uses_highest_priority() {
        let template1 = PrioritizedTemplate::new(
            Template::new("template1", "1.0.0", "content1", "controller"),
            TemplatePriority::Workspace,
            "source1",
        );
        let template2 = PrioritizedTemplate::new(
            Template::new("template2", "1.0.0", "content2", "controller"),
            TemplatePriority::Project,
            "source2",
        );

        let engine = TemplatePrecedenceEngine::new();
        let resolved = engine
            .resolve_conflicts(vec![template1, template2])
            .unwrap();

        assert_eq!(resolved.name, "template2");
    }

    #[test]
    fn test_extract_override_marker() {
        let engine = TemplatePrecedenceEngine::new();

        let content_with_override = "@override\ntemplate content";
        let marker = engine.extract_override_marker(content_with_override);
        assert_eq!(marker, Some(OverrideMarker::Override));

        let content_with_merge = "@merge\ntemplate content";
        let marker = engine.extract_override_marker(content_with_merge);
        assert_eq!(marker, Some(OverrideMarker::Merge));

        let content_without_marker = "template content";
        let marker = engine.extract_override_marker(content_without_marker);
        assert_eq!(marker, None);
    }
}
