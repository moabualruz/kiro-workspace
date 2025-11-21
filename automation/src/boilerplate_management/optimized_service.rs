//! Optimized boilerplate management service with caching and performance tracking

use crate::boilerplate_management::{
    BoilerplateError, BoilerplateGenerationConfig, BoilerplateMetadata, BoilerplateRegistry,
    BoilerplateResult, FeatureConfigurator, GeneratedProject, ProjectStructure,
    BoilerplateCache, BoilerplateCacheConfig, BoilerplatePerformanceTracker, GenerationTimer,
};

/// Optimized boilerplate management service with caching
pub struct OptimizedBoilerplateManagementService {
    registry: BoilerplateRegistry,
    cache: BoilerplateCache,
    performance_tracker: BoilerplatePerformanceTracker,
}

impl OptimizedBoilerplateManagementService {
    /// Create a new optimized boilerplate management service
    pub fn new() -> Self {
        Self {
            registry: BoilerplateRegistry::new(),
            cache: BoilerplateCache::new(BoilerplateCacheConfig::default()),
            performance_tracker: BoilerplatePerformanceTracker::new(),
        }
    }

    /// Create with custom cache config
    pub fn with_cache_config(cache_config: BoilerplateCacheConfig) -> Self {
        Self {
            registry: BoilerplateRegistry::new(),
            cache: BoilerplateCache::new(cache_config),
            performance_tracker: BoilerplatePerformanceTracker::new(),
        }
    }

    /// List all available boilerplates
    pub fn list_boilerplates(&self) -> Vec<BoilerplateMetadata> {
        self.registry.list()
    }

    /// Get boilerplate by ID (with caching)
    pub async fn get_boilerplate(&self, id: &str) -> BoilerplateResult<BoilerplateMetadata> {
        let timer = GenerationTimer::start();

        // Try cache first
        if let Some(cached) = self.cache.get(id).await {
            let duration = timer.elapsed_ms();
            self.performance_tracker.record_registry_lookup(duration, true).await;
            return Ok(cached);
        }

        // Get from registry
        let metadata = self.registry.get(id)?;

        // Cache for future access
        self.cache.cache(metadata.clone()).await?;

        let duration = timer.elapsed_ms();
        self.performance_tracker.record_registry_lookup(duration, true).await;

        Ok(metadata)
    }

    /// Register a new boilerplate
    pub async fn register_boilerplate(&mut self, metadata: BoilerplateMetadata) -> BoilerplateResult<()> {
        self.registry.register(metadata.clone())?;
        
        // Cache the newly registered boilerplate
        self.cache.cache(metadata).await?;
        
        Ok(())
    }

    /// Generate a project from boilerplate (with performance tracking)
    pub async fn generate_project(
        &self,
        config: BoilerplateGenerationConfig,
    ) -> BoilerplateResult<GeneratedProject> {
        let timer = GenerationTimer::start();

        // Get boilerplate metadata (uses cache)
        let boilerplate = self.get_boilerplate(&config.boilerplate_id).await?;

        // Validate feature compatibility
        let validation = FeatureConfigurator::validate_compatibility(&boilerplate.enterprise_features)?;
        if !validation.is_valid {
            let duration = timer.elapsed_ms();
            self.performance_tracker.record_generation(duration, false).await;
            return Err(BoilerplateError::FeatureCompatibility(
                format!("Feature compatibility errors: {:?}", validation.errors),
            ));
        }

        // Create project structure
        let mut project = GeneratedProject {
            root_path: format!("./{}", config.project_name),
            structure: ProjectStructure {
                root: config.project_name.clone(),
                directories: vec![
                    "src".to_string(),
                    "config".to_string(),
                    "tests".to_string(),
                    "docs".to_string(),
                ],
            },
            configuration_files: vec![],
            source_files: vec![],
            documentation_files: vec![],
            cicd_files: vec![],
            applied_standards: boilerplate.included_features.clone(),
            compliance_status: crate::boilerplate_management::ComplianceStatus::Pending,
        };

        // Inject enabled features with performance tracking
        for feature in &boilerplate.enterprise_features {
            if config.enabled_features.contains(&feature.name) {
                let feature_timer = GenerationTimer::start();

                match feature.name.as_str() {
                    "security" => {
                        FeatureConfigurator::inject_security_features(&mut project, &feature.config)?;
                    }
                    "compliance" => {
                        FeatureConfigurator::inject_compliance_features(&mut project, &feature.config)?;
                    }
                    "monitoring" => {
                        FeatureConfigurator::inject_monitoring_features(&mut project, &feature.config)?;
                    }
                    "multi-tenancy" => {
                        FeatureConfigurator::inject_multi_tenancy_features(&mut project, &feature.config)?;
                    }
                    _ => {}
                }

                let feature_duration = feature_timer.elapsed_ms();
                self.performance_tracker.record_feature_injection(feature_duration, true).await;
            }
        }

        // Update compliance status
        project.compliance_status = crate::boilerplate_management::ComplianceStatus::Compliant;

        let duration = timer.elapsed_ms();
        self.performance_tracker.record_generation(duration, true).await;

        Ok(project)
    }

    /// Validate boilerplate
    pub fn validate_boilerplate(&self, id: &str) -> BoilerplateResult<crate::boilerplate_management::ValidationResult> {
        let boilerplate = self.registry.get(id)?;

        // Validate boilerplate structure
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        if boilerplate.name.is_empty() {
            errors.push("Boilerplate name cannot be empty".to_string());
        }

        if boilerplate.technology_stack.language.is_empty() {
            errors.push("Technology stack language cannot be empty".to_string());
        }

        if boilerplate.path.is_empty() {
            errors.push("Boilerplate path cannot be empty".to_string());
        }

        // Validate features
        let feature_validation = FeatureConfigurator::validate_compatibility(&boilerplate.enterprise_features)?;
        errors.extend(feature_validation.errors);
        warnings.extend(feature_validation.warnings);

        Ok(crate::boilerplate_management::ValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings,
        })
    }

    /// Get features for a boilerplate
    pub fn get_features(&self, id: &str) -> BoilerplateResult<Vec<crate::boilerplate_management::EnterpriseFeature>> {
        let boilerplate = self.registry.get(id)?;
        Ok(boilerplate.enterprise_features)
    }

    /// Get performance metrics
    pub async fn get_performance_metrics(&self) -> crate::boilerplate_management::GenerationMetrics {
        self.performance_tracker.get_generation_metrics().await
    }

    /// Get registry lookup metrics
    pub async fn get_registry_lookup_metrics(&self) -> crate::boilerplate_management::GenerationMetrics {
        self.performance_tracker.get_registry_lookup_metrics().await
    }

    /// Get feature injection metrics
    pub async fn get_feature_injection_metrics(&self) -> crate::boilerplate_management::GenerationMetrics {
        self.performance_tracker.get_feature_injection_metrics().await
    }

    /// Get performance report
    pub async fn get_performance_report(&self) -> String {
        self.performance_tracker.get_report().await
    }

    /// Get cache size
    pub async fn get_cache_size(&self) -> usize {
        self.cache.size().await
    }

    /// Clear cache
    pub async fn clear_cache(&self) {
        self.cache.clear().await;
    }
}

impl Default for OptimizedBoilerplateManagementService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_boilerplate_with_cache() {
        let service = OptimizedBoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        // First call should hit registry
        let result1 = service.get_boilerplate(&id).await;
        assert!(result1.is_err()); // Not registered yet

        // Register and try again
        let mut service = OptimizedBoilerplateManagementService::new();
        service.register_boilerplate(metadata).await.unwrap();

        // Should be cached now
        let result2 = service.get_boilerplate(&id).await;
        assert!(result2.is_ok());

        // Cache size should be 1
        assert_eq!(service.get_cache_size().await, 1);
    }

    #[tokio::test]
    async fn test_performance_tracking() {
        let mut service = OptimizedBoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        service.register_boilerplate(metadata).await.unwrap();

        // Get boilerplate to trigger performance tracking
        service.get_boilerplate(&id).await.unwrap();

        let metrics = service.get_registry_lookup_metrics().await;
        assert_eq!(metrics.total_generations, 1);
        assert!(metrics.avg_time_ms >= 0.0);
    }

    fn create_test_boilerplate() -> BoilerplateMetadata {
        BoilerplateMetadata {
            id: "test-boilerplate".to_string(),
            name: "Test Boilerplate".to_string(),
            description: "A test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec!["security".to_string()],
            enterprise_features: vec![],
            documentation_url: "https://example.com/docs".to_string(),
            path: "/path/to/boilerplate".to_string(),
        }
    }
}
