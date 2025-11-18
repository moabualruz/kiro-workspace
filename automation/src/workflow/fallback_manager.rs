//! Fallback Manager for Offline and Degraded Mode Support
//!
//! Implements fallback strategies for code generation and service operations
//! when primary services are unavailable. Provides layered fallback chains
//! to ensure graceful degradation.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Fallback strategy for generation operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GenerationFallbackLevel {
    /// Primary: Local LLM Mode (if available and online)
    LocalLLM,
    /// Fallback 1: Static Generation with cached templates
    StaticWithCache,
    /// Fallback 2: Static Generation with local templates
    StaticLocal,
    /// Fallback 3: Queue operation for later
    Queue,
}

impl std::fmt::Display for GenerationFallbackLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GenerationFallbackLevel::LocalLLM => write!(f, "Local LLM"),
            GenerationFallbackLevel::StaticWithCache => write!(f, "Static (Cached)"),
            GenerationFallbackLevel::StaticLocal => write!(f, "Static (Local)"),
            GenerationFallbackLevel::Queue => write!(f, "Queue for Later"),
        }
    }
}

/// Service fallback status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceFallbackStatus {
    /// Service name
    pub service_name: String,
    /// Is fallback active
    pub fallback_active: bool,
    /// Fallback type being used
    pub fallback_type: String,
    /// Reason for fallback
    pub reason: String,
    /// Cached data available
    pub cached_data_available: bool,
}

/// Cached template manager for offline use
pub struct CachedTemplateManager {
    /// Cache directory path
    #[allow(dead_code)]
    cache_dir: PathBuf,
    /// Template cache
    templates: HashMap<String, String>,
    /// Cache metadata
    metadata: HashMap<String, TemplateMetadata>,
}

/// Template cache metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateMetadata {
    /// Template name
    pub name: String,
    /// Template version
    pub version: String,
    /// Last updated timestamp
    pub last_updated: String,
    /// Template language/framework
    pub language: String,
    /// Cache hit count
    pub cache_hits: u64,
}

impl CachedTemplateManager {
    /// Create a new cached template manager
    pub fn new(cache_dir: PathBuf) -> Self {
        CachedTemplateManager {
            cache_dir,
            templates: HashMap::new(),
            metadata: HashMap::new(),
        }
    }

    /// Load template from cache
    pub fn get_template(&self, template_id: &str) -> Option<String> {
        self.templates.get(template_id).cloned()
    }

    /// Store template in cache
    pub fn cache_template(
        &mut self,
        template_id: String,
        content: String,
        metadata: TemplateMetadata,
    ) {
        self.templates.insert(template_id.clone(), content);
        self.metadata.insert(template_id, metadata);
    }

    /// Get template metadata
    pub fn get_metadata(&self, template_id: &str) -> Option<TemplateMetadata> {
        self.metadata.get(template_id).cloned()
    }

    /// List all cached templates
    pub fn list_cached_templates(&self) -> Vec<String> {
        self.templates.keys().cloned().collect()
    }

    /// Clear cache
    pub fn clear_cache(&mut self) {
        self.templates.clear();
        self.metadata.clear();
    }

    /// Get cache size
    pub fn cache_size(&self) -> usize {
        self.templates.len()
    }

    /// Update cache hit count
    pub fn record_cache_hit(&mut self, template_id: &str) {
        if let Some(metadata) = self.metadata.get_mut(template_id) {
            metadata.cache_hits += 1;
        }
    }
}

/// Local validation rule engine for offline validation
pub struct LocalValidationEngine {
    /// Validation rules
    rules: HashMap<String, ValidationRule>,
}

/// Validation rule for local validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRule {
    /// Rule ID
    pub id: String,
    /// Rule name
    pub name: String,
    /// Rule description
    pub description: String,
    /// Rule pattern or logic
    pub pattern: String,
    /// Severity level
    pub severity: String,
}

impl LocalValidationEngine {
    /// Create a new local validation engine
    pub fn new() -> Self {
        LocalValidationEngine {
            rules: HashMap::new(),
        }
    }

    /// Add validation rule
    pub fn add_rule(&mut self, rule: ValidationRule) {
        self.rules.insert(rule.id.clone(), rule);
    }

    /// Validate content against rules
    pub fn validate(&self, content: &str) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();

        for rule in self.rules.values() {
            // Simple pattern matching for validation
            if !content.contains(&rule.pattern) && rule.severity == "required" {
                issues.push(ValidationIssue {
                    rule_id: rule.id.clone(),
                    rule_name: rule.name.clone(),
                    severity: rule.severity.clone(),
                    message: format!("Missing required pattern: {}", rule.pattern),
                });
            }
        }

        issues
    }

    /// Get rule by ID
    pub fn get_rule(&self, rule_id: &str) -> Option<ValidationRule> {
        self.rules.get(rule_id).cloned()
    }

    /// List all rules
    pub fn list_rules(&self) -> Vec<ValidationRule> {
        self.rules.values().cloned().collect()
    }
}

impl Default for LocalValidationEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Validation issue from local validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    /// Rule ID that failed
    pub rule_id: String,
    /// Rule name
    pub rule_name: String,
    /// Severity level
    pub severity: String,
    /// Issue message
    pub message: String,
}

/// Fallback manager for handling service unavailability
pub struct FallbackManager {
    /// Template cache manager
    template_cache: CachedTemplateManager,
    /// Local validation engine
    validation_engine: LocalValidationEngine,
    /// Service fallback statuses
    service_statuses: HashMap<String, ServiceFallbackStatus>,
}

impl FallbackManager {
    /// Create a new fallback manager
    pub fn new(cache_dir: PathBuf) -> Self {
        FallbackManager {
            template_cache: CachedTemplateManager::new(cache_dir),
            validation_engine: LocalValidationEngine::new(),
            service_statuses: HashMap::new(),
        }
    }

    /// Get next fallback level for generation
    pub fn get_generation_fallback_chain(&self) -> Vec<GenerationFallbackLevel> {
        vec![
            GenerationFallbackLevel::LocalLLM,
            GenerationFallbackLevel::StaticWithCache,
            GenerationFallbackLevel::StaticLocal,
            GenerationFallbackLevel::Queue,
        ]
    }

    /// Activate fallback for service
    pub fn activate_service_fallback(
        &mut self,
        service_name: String,
        fallback_type: String,
        reason: String,
    ) {
        let status = ServiceFallbackStatus {
            service_name: service_name.clone(),
            fallback_active: true,
            fallback_type,
            reason,
            cached_data_available: true,
        };
        self.service_statuses.insert(service_name, status);
    }

    /// Deactivate fallback for service
    pub fn deactivate_service_fallback(&mut self, service_name: &str) {
        if let Some(status) = self.service_statuses.get_mut(service_name) {
            status.fallback_active = false;
        }
    }

    /// Get service fallback status
    pub fn get_service_status(&self, service_name: &str) -> Option<ServiceFallbackStatus> {
        self.service_statuses.get(service_name).cloned()
    }

    /// Check if service has fallback active
    pub fn is_fallback_active(&self, service_name: &str) -> bool {
        self.service_statuses
            .get(service_name)
            .map(|s| s.fallback_active)
            .unwrap_or(false)
    }

    /// Get template cache manager
    pub fn template_cache_mut(&mut self) -> &mut CachedTemplateManager {
        &mut self.template_cache
    }

    /// Get template cache manager (read-only)
    pub fn template_cache(&self) -> &CachedTemplateManager {
        &self.template_cache
    }

    /// Get validation engine
    pub fn validation_engine_mut(&mut self) -> &mut LocalValidationEngine {
        &mut self.validation_engine
    }

    /// Get validation engine (read-only)
    pub fn validation_engine(&self) -> &LocalValidationEngine {
        &self.validation_engine
    }

    /// Get all service statuses
    pub fn get_all_service_statuses(&self) -> Vec<ServiceFallbackStatus> {
        self.service_statuses.values().cloned().collect()
    }

    /// Clear all fallbacks
    pub fn clear_all_fallbacks(&mut self) {
        self.service_statuses.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_generation_fallback_chain() {
        let manager = FallbackManager::new(PathBuf::from("/tmp/cache"));
        let chain = manager.get_generation_fallback_chain();
        assert_eq!(chain.len(), 4);
        assert_eq!(chain[0], GenerationFallbackLevel::LocalLLM);
        assert_eq!(chain[1], GenerationFallbackLevel::StaticWithCache);
        assert_eq!(chain[2], GenerationFallbackLevel::StaticLocal);
        assert_eq!(chain[3], GenerationFallbackLevel::Queue);
    }

    #[test]
    fn test_cached_template_manager() {
        let mut manager = CachedTemplateManager::new(PathBuf::from("/tmp/cache"));
        let template = "fn main() {}".to_string();
        let metadata = TemplateMetadata {
            name: "rust_main".to_string(),
            version: "1.0.0".to_string(),
            last_updated: "2024-01-01".to_string(),
            language: "rust".to_string(),
            cache_hits: 0,
        };

        manager.cache_template("rust_main".to_string(), template.clone(), metadata);
        assert_eq!(manager.get_template("rust_main"), Some(template));
        assert_eq!(manager.cache_size(), 1);
    }

    #[test]
    fn test_cache_hit_tracking() {
        let mut manager = CachedTemplateManager::new(PathBuf::from("/tmp/cache"));
        let metadata = TemplateMetadata {
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            last_updated: "2024-01-01".to_string(),
            language: "rust".to_string(),
            cache_hits: 0,
        };

        manager.cache_template("test".to_string(), "content".to_string(), metadata);
        manager.record_cache_hit("test");
        manager.record_cache_hit("test");

        let updated = manager.get_metadata("test").unwrap();
        assert_eq!(updated.cache_hits, 2);
    }

    #[test]
    fn test_local_validation_engine() {
        let mut engine = LocalValidationEngine::new();
        let rule = ValidationRule {
            id: "rule1".to_string(),
            name: "Test Rule".to_string(),
            description: "Test validation rule".to_string(),
            pattern: "fn main".to_string(),
            severity: "required".to_string(),
        };

        engine.add_rule(rule);
        let issues = engine.validate("fn main() {}");
        assert_eq!(issues.len(), 0);

        let issues = engine.validate("fn other() {}");
        assert_eq!(issues.len(), 1);
    }

    #[test]
    fn test_fallback_manager_service_status() {
        let mut manager = FallbackManager::new(PathBuf::from("/tmp/cache"));
        manager.activate_service_fallback(
            "metadata".to_string(),
            "cached".to_string(),
            "Service unavailable".to_string(),
        );

        assert!(manager.is_fallback_active("metadata"));
        let status = manager.get_service_status("metadata").unwrap();
        assert_eq!(status.service_name, "metadata");
        assert!(status.fallback_active);
    }

    #[test]
    fn test_fallback_manager_deactivate() {
        let mut manager = FallbackManager::new(PathBuf::from("/tmp/cache"));
        manager.activate_service_fallback(
            "metadata".to_string(),
            "cached".to_string(),
            "Service unavailable".to_string(),
        );

        manager.deactivate_service_fallback("metadata");
        assert!(!manager.is_fallback_active("metadata"));
    }

    #[test]
    fn test_generation_fallback_level_display() {
        assert_eq!(GenerationFallbackLevel::LocalLLM.to_string(), "Local LLM");
        assert_eq!(
            GenerationFallbackLevel::StaticWithCache.to_string(),
            "Static (Cached)"
        );
        assert_eq!(
            GenerationFallbackLevel::StaticLocal.to_string(),
            "Static (Local)"
        );
        assert_eq!(
            GenerationFallbackLevel::Queue.to_string(),
            "Queue for Later"
        );
    }
}
