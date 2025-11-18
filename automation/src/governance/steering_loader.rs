//! Steering rule loader for loading and caching steering rules from the file system
//!
//! The loader handles:
//! - Loading steering rules from `.kiro/steering/` directory
//! - Parsing YAML front-matter and Markdown content
//! - Caching rules in memory for performance
//! - Invalidating cache when files change
//! - Filtering rules based on context

use crate::governance::steering::*;
use chrono::Utc;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Loads and caches steering rules from the file system
pub struct SteeringRuleLoader {
    /// Root workspace path
    workspace_path: PathBuf,

    /// In-memory cache of loaded rules
    cache: Arc<RwLock<HashMap<String, SteeringRule>>>,

    /// Cache of file modification times for invalidation
    file_mtimes: Arc<RwLock<HashMap<PathBuf, std::time::SystemTime>>>,
}

impl SteeringRuleLoader {
    /// Create a new steering rule loader
    pub fn new(workspace_path: PathBuf) -> Self {
        Self {
            workspace_path,
            cache: Arc::new(RwLock::new(HashMap::new())),
            file_mtimes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Load all steering rules for a given context
    pub async fn load_rules(
        &self,
        context: &SteeringRuleContext,
    ) -> SteeringRuleResult<Vec<SteeringRule>> {
        // Load all rules from workspace and project directories
        let mut rules = Vec::new();

        // Load workspace-level rules
        rules.extend(self.load_workspace_rules().await?);

        // Load project-level rules if project is specified
        if let Some(project) = &context.project {
            rules.extend(self.load_project_rules(project).await?);
        }

        // Filter rules based on context
        let filtered = self.filter_rules(&rules, context)?;

        // Sort by precedence (project > workspace)
        let mut sorted = filtered;
        sorted.sort_by(|a, b| {
            let a_is_project = a.id.contains(&format!(
                "project-{}",
                context.project.as_ref().unwrap_or(&String::new())
            ));
            let b_is_project = b.id.contains(&format!(
                "project-{}",
                context.project.as_ref().unwrap_or(&String::new())
            ));

            if a_is_project && !b_is_project {
                std::cmp::Ordering::Less // Project rules come first
            } else if !a_is_project && b_is_project {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });

        Ok(sorted)
    }

    /// Load workspace-level steering rules
    pub async fn load_workspace_rules(&self) -> SteeringRuleResult<Vec<SteeringRule>> {
        let steering_dir = self.workspace_path.join(".kiro").join("steering");
        self.load_rules_from_directory(&steering_dir).await
    }

    /// Load project-level steering rules
    pub async fn load_project_rules(
        &self,
        project_name: &str,
    ) -> SteeringRuleResult<Vec<SteeringRule>> {
        let project_context_dir = self
            .workspace_path
            .join(".kiro")
            .join("specs")
            .join(project_name)
            .join("context");

        self.load_rules_from_directory(&project_context_dir).await
    }

    /// Load steering rules from a directory
    async fn load_rules_from_directory(&self, dir: &Path) -> SteeringRuleResult<Vec<SteeringRule>> {
        if !dir.exists() {
            return Ok(Vec::new());
        }

        let mut rules = Vec::new();

        // Find all .md files in the directory
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if path.extension().map(|e| e == "md").unwrap_or(false) {
                        if let Ok(rule) = self.load_rule_from_file(&path).await {
                            rules.push(rule);
                        }
                    }
                }
            }
        }

        Ok(rules)
    }

    /// Load a single steering rule from a file
    async fn load_rule_from_file(&self, path: &Path) -> SteeringRuleResult<SteeringRule> {
        // Check cache first
        let cache_key = path.to_string_lossy().to_string();

        {
            let cache = self.cache.read().await;
            if let Some(rule) = cache.get(&cache_key) {
                // Check if file has been modified
                if let Ok(metadata) = std::fs::metadata(path) {
                    if let Ok(mtime) = metadata.modified() {
                        let mtimes = self.file_mtimes.read().await;
                        if let Some(cached_mtime) = mtimes.get(path) {
                            if *cached_mtime == mtime {
                                return Ok(rule.clone());
                            }
                        }
                    }
                }
            }
        }

        // Load from file
        let content = tokio::fs::read_to_string(path)
            .await
            .map_err(|e| SteeringRuleError::FileError(e.to_string()))?;

        // Parse front-matter and content
        let (front_matter, markdown_content) = self.parse_file_content(&content)?;

        // Create rule ID from file name
        let file_name = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        let rule_id = format!("steering-{}", file_name);

        // Parse front-matter
        let fm: SteeringRuleFrontMatter = serde_yaml::from_str(&front_matter)
            .map_err(|e| SteeringRuleError::YamlError(e.to_string()))?;

        // Build inclusion strategy
        let inclusion = self.build_inclusion_strategy(&fm)?;

        // Parse dates
        let created_at = chrono::DateTime::parse_from_rfc3339(&fm.created)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        let updated_at = chrono::DateTime::parse_from_rfc3339(&fm.updated)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        let deprecation_date = fm.deprecation_date.as_ref().and_then(|d| {
            chrono::DateTime::parse_from_rfc3339(d)
                .map(|dt| dt.with_timezone(&Utc))
                .ok()
        });

        // Build references
        let references = fm
            .references
            .into_iter()
            .map(|r| Reference {
                ref_type: r.get("type").cloned().unwrap_or_default(),
                value: r.get("value").cloned().unwrap_or_default(),
                description: r.get("description").cloned(),
            })
            .collect();

        let rule = SteeringRule {
            id: rule_id,
            title: fm.title,
            description: fm.description,
            version: fm.version,
            content: markdown_content,
            inclusion,
            metadata: fm.metadata,
            references,
            deprecated: fm.deprecated,
            deprecation_date,
            migration_path: fm.migration_path,
            created_at,
            updated_at,
            created_by: fm.author,
            rationale: String::new(), // TODO: Add to front-matter
        };

        // Update cache
        {
            let mut cache = self.cache.write().await;
            cache.insert(cache_key.clone(), rule.clone());
        }

        // Update file mtime
        if let Ok(metadata) = std::fs::metadata(path) {
            if let Ok(mtime) = metadata.modified() {
                let mut mtimes = self.file_mtimes.write().await;
                mtimes.insert(path.to_path_buf(), mtime);
            }
        }

        Ok(rule)
    }

    /// Parse file content into front-matter and markdown
    fn parse_file_content(&self, content: &str) -> SteeringRuleResult<(String, String)> {
        if !content.starts_with("---") {
            return Err(SteeringRuleError::InvalidFormat(
                "Steering rule must start with --- for front-matter".to_string(),
            ));
        }

        let parts: Vec<&str> = content.splitn(3, "---").collect();
        if parts.len() < 3 {
            return Err(SteeringRuleError::InvalidFormat(
                "Invalid front-matter format".to_string(),
            ));
        }

        let front_matter = parts[1].trim().to_string();
        let markdown = parts[2].trim().to_string();

        Ok((front_matter, markdown))
    }

    /// Build inclusion strategy from front-matter
    fn build_inclusion_strategy(
        &self,
        fm: &SteeringRuleFrontMatter,
    ) -> SteeringRuleResult<InclusionStrategy> {
        match fm.inclusion.as_deref() {
            Some("fileMatch") => {
                if let Some(pattern) = &fm.file_match_pattern {
                    Ok(InclusionStrategy::FileMatch(pattern.clone()))
                } else {
                    Err(SteeringRuleError::InvalidInclusionStrategy(
                        "fileMatch requires file_match_pattern".to_string(),
                    ))
                }
            }
            Some("projectType") => {
                if let Some(pt) = &fm.project_type {
                    Ok(InclusionStrategy::ProjectType(pt.clone()))
                } else {
                    Err(SteeringRuleError::InvalidInclusionStrategy(
                        "projectType requires project_type".to_string(),
                    ))
                }
            }
            Some("language") => {
                if let Some(lang) = &fm.language {
                    Ok(InclusionStrategy::Language(lang.clone()))
                } else {
                    Err(SteeringRuleError::InvalidInclusionStrategy(
                        "language requires language".to_string(),
                    ))
                }
            }
            Some("framework") => {
                if let Some(fw) = &fm.framework {
                    Ok(InclusionStrategy::Framework(fw.clone()))
                } else {
                    Err(SteeringRuleError::InvalidInclusionStrategy(
                        "framework requires framework".to_string(),
                    ))
                }
            }
            Some("phase") => {
                if let Some(p) = &fm.phase {
                    Ok(InclusionStrategy::Phase(p.clone()))
                } else {
                    Err(SteeringRuleError::InvalidInclusionStrategy(
                        "phase requires phase".to_string(),
                    ))
                }
            }
            Some("operation") => {
                if let Some(op) = &fm.operation {
                    Ok(InclusionStrategy::Operation(op.clone()))
                } else {
                    Err(SteeringRuleError::InvalidInclusionStrategy(
                        "operation requires operation".to_string(),
                    ))
                }
            }
            Some("manual") => Ok(InclusionStrategy::Manual),
            Some(other) => Err(SteeringRuleError::InvalidInclusionStrategy(format!(
                "Unknown inclusion strategy: {}",
                other
            ))),
            None => Ok(InclusionStrategy::Always),
        }
    }

    /// Filter rules based on context
    fn filter_rules(
        &self,
        rules: &[SteeringRule],
        context: &SteeringRuleContext,
    ) -> SteeringRuleResult<Vec<SteeringRule>> {
        let mut filtered = Vec::new();

        for rule in rules {
            if self.should_include_rule(&rule.inclusion, context)? {
                filtered.push(rule.clone());
            }
        }

        Ok(filtered)
    }

    /// Determine if a rule should be included based on its inclusion strategy
    fn should_include_rule(
        &self,
        strategy: &InclusionStrategy,
        context: &SteeringRuleContext,
    ) -> SteeringRuleResult<bool> {
        match strategy {
            InclusionStrategy::Always => Ok(true),

            InclusionStrategy::FileMatch(pattern) => {
                if let Some(file_path) = &context.file_path {
                    Ok(self.matches_glob_pattern(pattern, file_path))
                } else {
                    Ok(false)
                }
            }

            InclusionStrategy::ProjectType(_pt) => {
                // TODO: Implement project type matching
                Ok(true)
            }

            InclusionStrategy::Language(lang) => Ok(context
                .language
                .as_ref()
                .map(|l| l == lang)
                .unwrap_or(false)),

            InclusionStrategy::Framework(fw) => {
                Ok(context.framework.as_ref().map(|f| f == fw).unwrap_or(false))
            }

            InclusionStrategy::Phase(phase) => {
                Ok(context.phase.as_ref().map(|p| p == phase).unwrap_or(false))
            }

            InclusionStrategy::Operation(op) => {
                Ok(context.operation.as_ref().map(|o| o == op).unwrap_or(false))
            }

            InclusionStrategy::Manual => Ok(false), // Manual rules only included when explicitly referenced
        }
    }

    /// Check if a file path matches a glob pattern
    fn matches_glob_pattern(&self, pattern: &str, file_path: &str) -> bool {
        // Simple glob matching - convert pattern to regex-like matching
        let pattern = pattern
            .replace(".", r"\.")
            .replace("*", ".*")
            .replace("?", ".");

        if let Ok(re) = regex::Regex::new(&format!("^{}$", pattern)) {
            re.is_match(file_path)
        } else {
            false
        }
    }

    /// Invalidate the entire cache
    pub async fn invalidate_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();

        let mut mtimes = self.file_mtimes.write().await;
        mtimes.clear();
    }

    /// Get a specific rule by ID
    pub async fn get_rule(&self, rule_id: &str) -> SteeringRuleResult<Option<SteeringRule>> {
        let cache = self.cache.read().await;
        Ok(cache.values().find(|r| r.id == rule_id).cloned())
    }

    /// List all loaded rules
    pub async fn list_rules(&self) -> SteeringRuleResult<Vec<SteeringRule>> {
        let cache = self.cache.read().await;
        Ok(cache.values().cloned().collect())
    }

    /// Search rules by criteria
    pub async fn search_rules(
        &self,
        criteria: &SteeringRuleCriteria,
    ) -> SteeringRuleResult<Vec<SteeringRule>> {
        let cache = self.cache.read().await;

        let results: Vec<_> = cache
            .values()
            .filter(|rule| {
                // Filter by title
                if let Some(title) = &criteria.title {
                    if !rule.title.to_lowercase().contains(&title.to_lowercase()) {
                        return false;
                    }
                }

                // Filter by language
                if let Some(lang) = &criteria.language {
                    if !rule
                        .metadata
                        .get("language")
                        .map(|l| l == lang)
                        .unwrap_or(false)
                    {
                        return false;
                    }
                }

                // Filter by framework
                if let Some(fw) = &criteria.framework {
                    if !rule
                        .metadata
                        .get("framework")
                        .map(|f| f == fw)
                        .unwrap_or(false)
                    {
                        return false;
                    }
                }

                // Filter by phase
                if let Some(phase) = &criteria.phase {
                    if !rule
                        .metadata
                        .get("phase")
                        .map(|p| p == phase)
                        .unwrap_or(false)
                    {
                        return false;
                    }
                }

                // Filter by operation
                if let Some(op) = &criteria.operation {
                    if !rule
                        .metadata
                        .get("operation")
                        .map(|o| o == op)
                        .unwrap_or(false)
                    {
                        return false;
                    }
                }

                // Filter deprecated
                if !criteria.include_deprecated && rule.deprecated {
                    return false;
                }

                true
            })
            .cloned()
            .collect();

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_steering_rule_loader_creation() {
        let loader = SteeringRuleLoader::new(PathBuf::from("/tmp"));
        assert_eq!(loader.workspace_path, PathBuf::from("/tmp"));
    }

    #[test]
    fn test_glob_pattern_matching() {
        let loader = SteeringRuleLoader::new(PathBuf::from("/tmp"));

        assert!(loader.matches_glob_pattern("*.ts", "file.ts"));
        assert!(!loader.matches_glob_pattern("*.ts", "file.js"));
        assert!(loader.matches_glob_pattern("src/**/*.ts", "src/components/button.ts"));
    }

    #[test]
    fn test_parse_file_content() {
        let loader = SteeringRuleLoader::new(PathBuf::from("/tmp"));

        let content = r#"---
title: Test
description: Test rule
version: 1.0.0
author: test
created: 2024-01-01T00:00:00Z
updated: 2024-01-01T00:00:00Z
---

# Test Content
"#;

        let (fm, md) = loader.parse_file_content(content).unwrap();
        assert!(fm.contains("title: Test"));
        assert!(md.contains("# Test Content"));
    }
}
