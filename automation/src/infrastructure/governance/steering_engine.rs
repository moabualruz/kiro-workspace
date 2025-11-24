//! Steering rule engine for applying and merging steering rules
//!
//! The engine handles:
//! - Loading rules for a given context
//! - Merging rules with conflict detection
//! - Formatting rules for AI components
//! - Tracking rule application

use crate::infrastructure::governance::steering::*;
use crate::infrastructure::governance::steering_loader::SteeringRuleLoader;
use chrono::Utc;
use std::sync::Arc;

/// Engine for applying steering rules to contexts
pub struct SteeringRuleEngine {
    /// Rule loader
    loader: Arc<SteeringRuleLoader>,
}

impl SteeringRuleEngine {
    /// Create a new steering rule engine
    pub fn new(loader: Arc<SteeringRuleLoader>) -> Self {
        Self { loader }
    }

    /// Apply steering rules for a given context
    pub async fn apply_rules(
        &self,
        context: &SteeringRuleContext,
    ) -> SteeringRuleResult<AppliedSteeringRules> {
        // Load rules for context
        let rules = self.loader.load_rules(context).await?;

        // Detect conflicts
        let conflicts = self.detect_conflicts(&rules)?;

        // Merge rules
        let merged = self.merge_rules(&rules)?;

        // Build precedence order
        let precedence_order: Vec<String> = rules.iter().map(|r| &r.id).cloned().collect();

        Ok(AppliedSteeringRules {
            rules,
            merged_content: merged.content,
            precedence_order,
            conflicts,
            timestamp: Utc::now(),
        })
    }

    /// Get rules for a context without applying them
    pub async fn get_rules_for_context(
        &self,
        context: &SteeringRuleContext,
    ) -> SteeringRuleResult<Vec<SteeringRule>> {
        self.loader.load_rules(context).await
    }

    /// Merge multiple steering rules into a single document
    pub fn merge_rules(&self, rules: &[SteeringRule]) -> SteeringRuleResult<MergedSteeringRules> {
        let mut sections = Vec::new();
        let mut merged_metadata = std::collections::HashMap::new();
        let mut content_parts = Vec::new();

        for rule in rules {
            // Add rule content as a section
            sections.push(SteeringRuleSection {
                title: rule.title.clone(),
                content: rule.content.clone(),
                source_rules: vec![rule.id.clone()],
            });

            // Add to merged content
            content_parts.push(format!("## {}\n\n{}\n", rule.title, rule.content));

            // Merge metadata (later rules override earlier ones)
            for (key, value) in &rule.metadata {
                merged_metadata.insert(key.clone(), value.clone());
            }
        }

        let content = content_parts.join("\n---\n\n");

        Ok(MergedSteeringRules {
            content,
            sections,
            metadata: merged_metadata,
        })
    }

    /// Format rules for AI component consumption
    pub fn format_for_ai(&self, rules: &[SteeringRule]) -> SteeringRuleResult<String> {
        let mut output = String::new();
        output.push_str("# Steering Rules\n\n");
        output.push_str(
            "The following rules guide your behavior and enforce workspace conventions:\n\n",
        );

        for (i, rule) in rules.iter().enumerate() {
            output.push_str(&format!("## Rule {}: {}\n\n", i + 1, rule.title));
            output.push_str(&format!("**Description**: {}\n\n", rule.description));

            if !rule.rationale.is_empty() {
                output.push_str(&format!("**Rationale**: {}\n\n", rule.rationale));
            }

            output.push_str(&format!("**Content**:\n\n{}\n\n", rule.content));

            if rule.deprecated {
                output.push_str("⚠️ **DEPRECATED**: This rule is deprecated");
                if let Some(date) = rule.deprecation_date {
                    output.push_str(&format!(
                        " and will be removed on {}",
                        date.format("%Y-%m-%d")
                    ));
                }
                if let Some(path) = &rule.migration_path {
                    output.push_str(&format!(". Please migrate to: {}", path));
                }
                output.push_str("\n\n");
            }

            output.push_str("---\n\n");
        }

        Ok(output)
    }

    /// Detect conflicts between steering rules
    pub fn detect_conflicts(
        &self,
        rules: &[SteeringRule],
    ) -> SteeringRuleResult<Vec<SteeringRuleConflict>> {
        let mut conflicts = Vec::new();

        // Check for overlapping rules (multiple rules with same scope)
        let mut scope_map: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();

        for rule in rules {
            let scope = format!("{:?}", rule.inclusion);
            scope_map.entry(scope).or_default().push(rule.id.clone());
        }

        for (scope, rule_ids) in scope_map {
            if rule_ids.len() > 1 {
                conflicts.push(SteeringRuleConflict {
                    rule_ids,
                    conflict_type: SteeringRuleConflictType::Overlapping,
                    description: format!("Multiple rules apply to scope: {}", scope),
                    severity: SteeringRuleConflictSeverity::Info,
                });
            }
        }

        // Check for deprecated rules
        for rule in rules {
            if rule.deprecated {
                conflicts.push(SteeringRuleConflict {
                    rule_ids: vec![rule.id.clone()],
                    conflict_type: SteeringRuleConflictType::PrecedenceConflict,
                    description: format!("Rule '{}' is deprecated", rule.title),
                    severity: SteeringRuleConflictSeverity::Warning,
                });
            }
        }

        Ok(conflicts)
    }

    /// Validate steering rules
    pub fn validate_rules(&self, rules: &[SteeringRule]) -> SteeringRuleResult<Vec<String>> {
        let mut errors = Vec::new();

        for rule in rules {
            // Check required fields
            if rule.id.is_empty() {
                errors.push("Rule ID is required".to_string());
            }
            if rule.title.is_empty() {
                errors.push("Rule title is required".to_string());
            }
            if rule.content.is_empty() {
                errors.push(format!("Rule '{}' has no content", rule.title));
            }

            // Check version format
            if !self.is_valid_semver(&rule.version) {
                errors.push(format!(
                    "Rule '{}' has invalid version: {}",
                    rule.title, rule.version
                ));
            }

            // Check deprecation consistency using pattern matching
            match (rule.deprecated, &rule.deprecation_date) {
                (true, None) => {
                    errors.push(format!(
                        "Deprecated rule '{}' must have deprecation_date",
                        rule.title
                    ));
                }
                _ => {}
            }
        }

        Ok(errors)
    }

    /// Check if a version string is valid semantic versioning
    pub fn is_valid_semver(&self, version: &str) -> bool {
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() != 3 {
            return false;
        }

        parts.iter().all(|p| p.parse::<u32>().is_ok())
    }

    /// Get rule statistics
    pub async fn get_statistics(&self) -> SteeringRuleResult<RuleStatistics> {
        let rules = self.loader.list_rules().await?;

        let total = rules.len();
        let deprecated = rules.iter().filter(|r| r.deprecated).count();
        let by_language: std::collections::HashMap<String, usize> = {
            let mut map = std::collections::HashMap::new();
            for rule in &rules {
                if let Some(lang) = rule.metadata.get("language") {
                    *map.entry(lang.clone()).or_insert(0) += 1;
                }
            }
            map
        };

        Ok(RuleStatistics {
            total,
            deprecated,
            by_language,
        })
    }
}

/// Statistics about steering rules
#[derive(Debug, Clone)]
pub struct RuleStatistics {
    /// Total number of rules
    pub total: usize,

    /// Number of deprecated rules
    pub deprecated: usize,

    /// Rules by language
    pub by_language: std::collections::HashMap<String, usize>,
}
