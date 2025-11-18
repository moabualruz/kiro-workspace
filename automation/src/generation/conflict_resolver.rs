//! Conflict resolution for templates
//!
//! Provides strategies for resolving conflicts when multiple templates apply to the same file.

use crate::generation::{GenerationError, GenerationResult, Template};
use serde::{Deserialize, Serialize};

/// Conflict resolution strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictResolutionStrategy {
    /// Use first (highest priority) template
    FirstMatch,
    /// Deep merge templates
    DeepMerge,
    /// Require manual resolution
    Manual,
}

impl ConflictResolutionStrategy {
    /// Get strategy as string
    pub fn as_str(&self) -> &'static str {
        match self {
            ConflictResolutionStrategy::FirstMatch => "first_match",
            ConflictResolutionStrategy::DeepMerge => "deep_merge",
            ConflictResolutionStrategy::Manual => "manual",
        }
    }

    /// Parse strategy from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "first_match" => Some(ConflictResolutionStrategy::FirstMatch),
            "deep_merge" => Some(ConflictResolutionStrategy::DeepMerge),
            "manual" => Some(ConflictResolutionStrategy::Manual),
            _ => None,
        }
    }
}

/// Conflict resolution rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictResolutionRule {
    /// Rule name
    pub name: String,
    /// Pattern to match (e.g., file extension, template type)
    pub pattern: String,
    /// Strategy to use
    pub strategy: ConflictResolutionStrategy,
}

impl ConflictResolutionRule {
    /// Create new rule
    pub fn new(
        name: impl Into<String>,
        pattern: impl Into<String>,
        strategy: ConflictResolutionStrategy,
    ) -> Self {
        ConflictResolutionRule {
            name: name.into(),
            pattern: pattern.into(),
            strategy,
        }
    }

    /// Check if rule matches pattern
    pub fn matches(&self, text: &str) -> bool {
        // Simple pattern matching (can be extended to regex)
        text.contains(&self.pattern)
    }
}

/// Conflict resolver
pub struct ConflictResolver {
    /// Conflict resolution rules
    pub rules: Vec<ConflictResolutionRule>,
    /// Default strategy
    pub default_strategy: ConflictResolutionStrategy,
}

impl ConflictResolver {
    /// Create new conflict resolver
    pub fn new(default_strategy: ConflictResolutionStrategy) -> Self {
        ConflictResolver {
            rules: Vec::new(),
            default_strategy,
        }
    }

    /// Add conflict resolution rule
    pub fn add_rule(&mut self, rule: ConflictResolutionRule) {
        self.rules.push(rule);
    }

    /// Resolve conflict between templates
    pub fn resolve(&self, file_path: &str, templates: Vec<Template>) -> GenerationResult<Template> {
        if templates.is_empty() {
            return Err(GenerationError::template("No templates to resolve"));
        }

        if templates.len() == 1 {
            return Ok(templates[0].clone());
        }

        // Find applicable strategy
        let strategy = self.find_strategy(file_path);

        match strategy {
            ConflictResolutionStrategy::FirstMatch => {
                // Use first template (highest priority)
                Ok(templates[0].clone())
            }
            ConflictResolutionStrategy::DeepMerge => {
                // Merge all templates
                self.merge_templates(templates)
            }
            ConflictResolutionStrategy::Manual => {
                // Return error requiring manual resolution
                Err(GenerationError::template(format!(
                    "Manual resolution required for file: {}",
                    file_path
                )))
            }
        }
    }

    /// Find applicable strategy for file
    pub fn find_strategy(&self, file_path: &str) -> ConflictResolutionStrategy {
        for rule in &self.rules {
            if rule.matches(file_path) {
                return rule.strategy;
            }
        }
        self.default_strategy
    }

    /// Merge multiple templates
    pub fn merge_templates(&self, templates: Vec<Template>) -> GenerationResult<Template> {
        if templates.is_empty() {
            return Err(GenerationError::template("No templates to merge"));
        }

        let mut merged = templates[0].clone();

        for template in &templates[1..] {
            merged = self.merge_two_templates(&merged, template)?;
        }

        Ok(merged)
    }

    /// Merge two templates
    fn merge_two_templates(
        &self,
        parent: &Template,
        child: &Template,
    ) -> GenerationResult<Template> {
        let mut merged = parent.clone();

        // Merge content (simple concatenation for now)
        // In a real implementation, this would do intelligent merging
        merged.content = format!("{}\n{}", parent.content, child.content);

        // Merge required placeholders
        for placeholder in &child.required_placeholders {
            if !merged.required_placeholders.contains(placeholder) {
                merged.required_placeholders.push(placeholder.clone());
            }
        }

        // Merge optional placeholders (child overrides parent)
        for (key, value) in &child.optional_placeholders {
            merged
                .optional_placeholders
                .insert(key.clone(), value.clone());
        }

        // Merge tags
        for tag in &child.tags {
            if !merged.tags.contains(tag) {
                merged.tags.push(tag.clone());
            }
        }

        // Merge metadata (child overrides parent)
        for (key, value) in &child.metadata {
            merged.metadata.insert(key.clone(), value.clone());
        }

        Ok(merged)
    }
}

impl Default for ConflictResolver {
    fn default() -> Self {
        ConflictResolver::new(ConflictResolutionStrategy::FirstMatch)
    }
}

/// Conflict detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictDetectionResult {
    /// File path with conflict
    pub file_path: String,
    /// Number of conflicting templates
    pub conflict_count: usize,
    /// Conflict severity (low, medium, high)
    pub severity: String,
    /// Conflict description
    pub description: String,
}

/// Conflict detector
pub struct ConflictDetector;

impl ConflictDetector {
    /// Detect conflicts between templates
    pub fn detect_conflicts(
        file_path: &str,
        templates: &[Template],
    ) -> GenerationResult<Option<ConflictDetectionResult>> {
        if templates.len() <= 1 {
            return Ok(None);
        }

        // Check for conflicting modifications
        let mut has_conflict = false;
        let mut conflict_description = String::new();

        // Simple conflict detection: check if templates have different content
        let first_content = templates[0].content.clone();
        for template in &templates[1..] {
            if template.content != first_content {
                has_conflict = true;
                conflict_description.push_str(&format!(
                    "Template '{}' has different content than '{}'. ",
                    template.name, templates[0].name
                ));
            }
        }

        if has_conflict {
            let severity = if templates.len() > 3 {
                "high".to_string()
            } else {
                "medium".to_string()
            };

            Ok(Some(ConflictDetectionResult {
                file_path: file_path.to_string(),
                conflict_count: templates.len(),
                severity,
                description: conflict_description,
            }))
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_from_str() {
        assert_eq!(
            ConflictResolutionStrategy::from_str("first_match"),
            Some(ConflictResolutionStrategy::FirstMatch)
        );
        assert_eq!(
            ConflictResolutionStrategy::from_str("deep_merge"),
            Some(ConflictResolutionStrategy::DeepMerge)
        );
        assert_eq!(
            ConflictResolutionStrategy::from_str("manual"),
            Some(ConflictResolutionStrategy::Manual)
        );
        assert_eq!(ConflictResolutionStrategy::from_str("invalid"), None);
    }

    #[test]
    fn test_conflict_resolution_rule() {
        let rule = ConflictResolutionRule::new(
            "json_files",
            ".json",
            ConflictResolutionStrategy::DeepMerge,
        );

        assert!(rule.matches("config.json"));
        assert!(!rule.matches("config.yaml"));
    }

    #[test]
    fn test_conflict_resolver_creation() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        assert_eq!(
            resolver.default_strategy,
            ConflictResolutionStrategy::FirstMatch
        );
    }

    #[test]
    fn test_resolve_single_template() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        let template = Template::new("test", "1.0.0", "content", "controller");

        let result = resolver.resolve("test.ts", vec![template.clone()]);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "test");
    }

    #[test]
    fn test_resolve_first_match_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = resolver.resolve("test.ts", vec![template1, template2]);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "template1");
    }

    #[test]
    fn test_resolve_deep_merge_strategy() {
        let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);
        resolver.add_rule(ConflictResolutionRule::new(
            "all_files",
            "",
            ConflictResolutionStrategy::DeepMerge,
        ));

        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = resolver.resolve("test.ts", vec![template1, template2]);
        assert!(result.is_ok());
        let merged = result.unwrap();
        assert!(merged.content.contains("content1"));
        assert!(merged.content.contains("content2"));
    }

    #[test]
    fn test_resolve_manual_strategy() {
        let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);
        resolver.add_rule(ConflictResolutionRule::new(
            "manual_files",
            ".manual",
            ConflictResolutionStrategy::Manual,
        ));

        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = resolver.resolve("test.manual", vec![template1, template2]);
        assert!(result.is_err());
    }

    #[test]
    fn test_conflict_detection_no_conflict() {
        let template = Template::new("test", "1.0.0", "content", "controller");
        let result = ConflictDetector::detect_conflicts("test.ts", &[template]);
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_conflict_detection_with_conflict() {
        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        let result = ConflictDetector::detect_conflicts("test.ts", &[template1, template2]);
        assert!(result.is_ok());

        let conflict = result.unwrap().unwrap();
        assert_eq!(conflict.file_path, "test.ts");
        assert_eq!(conflict.conflict_count, 2);
    }

    #[test]
    fn test_merge_templates() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::DeepMerge);
        let mut template1 = Template::new("template1", "1.0.0", "content1", "controller");
        template1.required_placeholders.push("name".to_string());

        let mut template2 = Template::new("template2", "1.0.0", "content2", "controller");
        template2.required_placeholders.push("email".to_string());

        let result = resolver.merge_templates(vec![template1, template2]);
        assert!(result.is_ok());

        let merged = result.unwrap();
        assert_eq!(merged.required_placeholders.len(), 2);
        assert!(merged.required_placeholders.contains(&"name".to_string()));
        assert!(merged.required_placeholders.contains(&"email".to_string()));
    }
}
