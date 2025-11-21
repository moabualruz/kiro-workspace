//! Enterprise boilerplate structures and management
//!
//! Provides data structures for enterprise boilerplates including metadata,
//! technology stacks, and enterprise features with serialization/deserialization
//! support for YAML/JSON.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Enterprise boilerplate metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateMetadata {
    /// Unique identifier for the boilerplate
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Semantic version (e.g., "1.0.0")
    pub version: String,

    /// Technology stack information
    pub technology_stack: TechnologyStack,

    /// List of included enterprise features
    pub included_features: Vec<String>,

    /// Detailed enterprise feature definitions
    pub enterprise_features: Vec<EnterpriseFeature>,

    /// URL to documentation
    pub documentation_url: String,

    /// Filesystem path to boilerplate template
    pub path: String,

    /// Tags for categorization and discovery
    pub tags: Vec<String>,

    /// Additional metadata as key-value pairs
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

impl BoilerplateMetadata {
    /// Create new boilerplate metadata
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        version: impl Into<String>,
        technology_stack: TechnologyStack,
        path: impl Into<String>,
    ) -> Self {
        BoilerplateMetadata {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            version: version.into(),
            technology_stack,
            included_features: Vec::new(),
            enterprise_features: Vec::new(),
            documentation_url: String::new(),
            path: path.into(),
            tags: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Add an enterprise feature
    pub fn with_feature(mut self, feature: EnterpriseFeature) -> Self {
        self.included_features.push(feature.id.clone());
        self.enterprise_features.push(feature);
        self
    }

    /// Add a tag
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Set documentation URL
    pub fn with_documentation_url(mut self, url: impl Into<String>) -> Self {
        self.documentation_url = url.into();
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Validate boilerplate metadata
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Boilerplate ID cannot be empty".to_string());
        }

        if self.name.is_empty() {
            return Err("Boilerplate name cannot be empty".to_string());
        }

        if self.version.is_empty() {
            return Err("Boilerplate version cannot be empty".to_string());
        }

        if !is_valid_semver(&self.version) {
            return Err(format!("Invalid semantic version: {}", self.version));
        }

        if self.path.is_empty() {
            return Err("Boilerplate path cannot be empty".to_string());
        }

        // Validate technology stack
        self.technology_stack.validate()?;

        // Validate all enterprise features
        for feature in &self.enterprise_features {
            feature.validate()?;
        }

        Ok(())
    }

    /// Get feature by ID
    pub fn get_feature(&self, feature_id: &str) -> Option<&EnterpriseFeature> {
        self.enterprise_features.iter().find(|f| f.id == feature_id)
    }

    /// Check if feature is included
    pub fn has_feature(&self, feature_id: &str) -> bool {
        self.included_features.contains(&feature_id.to_string())
    }
}

/// Technology stack information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnologyStack {
    /// Programming language (e.g., "Java", "TypeScript", "Python")
    pub language: String,

    /// Framework name (e.g., "Spring Boot", "NestJS", "FastAPI")
    pub framework: String,

    /// Runtime environment (e.g., "JVM", "Node.js", "Python 3.11")
    pub runtime: String,

    /// Package manager (e.g., "Maven", "npm", "pip")
    pub package_manager: String,

    /// Minimum version requirement
    pub min_version: Option<String>,

    /// Maximum version requirement
    pub max_version: Option<String>,

    /// Additional constraints or requirements
    pub constraints: Vec<String>,
}

impl TechnologyStack {
    /// Create new technology stack
    pub fn new(
        language: impl Into<String>,
        framework: impl Into<String>,
        runtime: impl Into<String>,
        package_manager: impl Into<String>,
    ) -> Self {
        TechnologyStack {
            language: language.into(),
            framework: framework.into(),
            runtime: runtime.into(),
            package_manager: package_manager.into(),
            min_version: None,
            max_version: None,
            constraints: Vec::new(),
        }
    }

    /// Set version constraints
    pub fn with_version_constraints(
        mut self,
        min_version: Option<String>,
        max_version: Option<String>,
    ) -> Self {
        self.min_version = min_version;
        self.max_version = max_version;
        self
    }

    /// Add a constraint
    pub fn with_constraint(mut self, constraint: impl Into<String>) -> Self {
        self.constraints.push(constraint.into());
        self
    }

    /// Validate technology stack
    pub fn validate(&self) -> Result<(), String> {
        if self.language.is_empty() {
            return Err("Language cannot be empty".to_string());
        }

        if self.framework.is_empty() {
            return Err("Framework cannot be empty".to_string());
        }

        if self.runtime.is_empty() {
            return Err("Runtime cannot be empty".to_string());
        }

        if self.package_manager.is_empty() {
            return Err("Package manager cannot be empty".to_string());
        }

        // Validate version constraints if provided
        if let (Some(min), Some(max)) = (&self.min_version, &self.max_version) {
            if !is_valid_semver(min) {
                return Err(format!("Invalid minimum version: {}", min));
            }
            if !is_valid_semver(max) {
                return Err(format!("Invalid maximum version: {}", max));
            }
            if compare_versions(min, max) > 0 {
                return Err("Minimum version cannot be greater than maximum version".to_string());
            }
        }

        Ok(())
    }

    /// Check if compatible with given version
    pub fn is_version_compatible(&self, version: &str) -> bool {
        if let Some(ref min) = self.min_version {
            if compare_versions(version, min) < 0 {
                return false;
            }
        }

        if let Some(ref max) = self.max_version {
            if compare_versions(version, max) > 0 {
                return false;
            }
        }

        true
    }
}

/// Enterprise feature definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseFeature {
    /// Unique feature identifier
    pub id: String,

    /// Human-readable feature name
    pub name: String,

    /// Feature description
    pub description: String,

    /// Feature category
    pub category: FeatureCategory,

    /// Whether this feature is enabled by default
    pub enabled_by_default: bool,

    /// List of feature dependencies (other feature IDs)
    pub dependencies: Vec<String>,

    /// Configuration parameters for this feature
    pub configuration: HashMap<String, String>,

    /// Files or modules included with this feature
    pub included_modules: Vec<String>,

    /// Documentation URL for this feature
    pub documentation_url: Option<String>,
}

impl EnterpriseFeature {
    /// Create new enterprise feature
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        category: FeatureCategory,
    ) -> Self {
        EnterpriseFeature {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            category,
            enabled_by_default: true,
            dependencies: Vec::new(),
            configuration: HashMap::new(),
            included_modules: Vec::new(),
            documentation_url: None,
        }
    }

    /// Set whether feature is enabled by default
    pub fn with_enabled_by_default(mut self, enabled: bool) -> Self {
        self.enabled_by_default = enabled;
        self
    }

    /// Add a dependency
    pub fn with_dependency(mut self, dependency: impl Into<String>) -> Self {
        self.dependencies.push(dependency.into());
        self
    }

    /// Add configuration parameter
    pub fn with_configuration(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.configuration.insert(key.into(), value.into());
        self
    }

    /// Add included module
    pub fn with_module(mut self, module: impl Into<String>) -> Self {
        self.included_modules.push(module.into());
        self
    }

    /// Set documentation URL
    pub fn with_documentation_url(mut self, url: impl Into<String>) -> Self {
        self.documentation_url = Some(url.into());
        self
    }

    /// Validate enterprise feature
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Feature ID cannot be empty".to_string());
        }

        if self.name.is_empty() {
            return Err("Feature name cannot be empty".to_string());
        }

        Ok(())
    }
}

/// Feature category enumeration
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FeatureCategory {
    /// Security features (authentication, authorization, encryption)
    Security,

    /// Compliance features (audit logging, data protection)
    Compliance,

    /// Monitoring features (logging, metrics, tracing)
    Monitoring,

    /// Multi-tenancy features (tenant isolation, per-tenant config)
    MultiTenancy,

    /// Governance features (standards enforcement, policy management)
    Governance,

    /// Other features
    Other,
}

impl FeatureCategory {
    /// Get category as string
    pub fn as_str(&self) -> &'static str {
        match self {
            FeatureCategory::Security => "security",
            FeatureCategory::Compliance => "compliance",
            FeatureCategory::Monitoring => "monitoring",
            FeatureCategory::MultiTenancy => "multi_tenancy",
            FeatureCategory::Governance => "governance",
            FeatureCategory::Other => "other",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "security" => Some(FeatureCategory::Security),
            "compliance" => Some(FeatureCategory::Compliance),
            "monitoring" => Some(FeatureCategory::Monitoring),
            "multi_tenancy" => Some(FeatureCategory::MultiTenancy),
            "governance" => Some(FeatureCategory::Governance),
            "other" => Some(FeatureCategory::Other),
            _ => None,
        }
    }
}

impl std::fmt::Display for FeatureCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Helper function to validate semantic version format
fn is_valid_semver(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    parts.iter().all(|part| part.parse::<u32>().is_ok())
}

/// Compare two semantic versions
/// Returns: 1 if v1 > v2, -1 if v1 < v2, 0 if equal
fn compare_versions(v1: &str, v2: &str) -> i32 {
    let parts1: Vec<u32> = v1.split('.').filter_map(|p| p.parse().ok()).collect();
    let parts2: Vec<u32> = v2.split('.').filter_map(|p| p.parse().ok()).collect();

    for i in 0..3 {
        let p1 = parts1.get(i).copied().unwrap_or(0);
        let p2 = parts2.get(i).copied().unwrap_or(0);

        if p1 > p2 {
            return 1;
        } else if p1 < p2 {
            return -1;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_technology_stack_creation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        assert_eq!(stack.language, "Java");
        assert_eq!(stack.framework, "Spring Boot");
        assert_eq!(stack.runtime, "JVM");
        assert_eq!(stack.package_manager, "Maven");
    }

    #[test]
    fn test_technology_stack_validation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        assert!(stack.validate().is_ok());
    }

    #[test]
    fn test_technology_stack_validation_empty_language() {
        let stack = TechnologyStack::new("", "Spring Boot", "JVM", "Maven");
        assert!(stack.validate().is_err());
    }

    #[test]
    fn test_technology_stack_version_compatibility() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven")
            .with_version_constraints(Some("9.0.0".to_string()), Some("11.0.0".to_string()));

        assert!(stack.is_version_compatible("9.0.0"));
        assert!(stack.is_version_compatible("10.0.0"));
        assert!(stack.is_version_compatible("11.0.0"));
        assert!(!stack.is_version_compatible("8.0.0"));
        assert!(!stack.is_version_compatible("12.0.0"));
    }

    #[test]
    fn test_enterprise_feature_creation() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );
        assert_eq!(feature.id, "auth");
        assert_eq!(feature.name, "Authentication");
        assert_eq!(feature.category, FeatureCategory::Security);
        assert!(feature.enabled_by_default);
    }

    #[test]
    fn test_enterprise_feature_with_dependencies() {
        let feature = EnterpriseFeature::new(
            "authz",
            "Authorization",
            "Role-based authorization",
            FeatureCategory::Security,
        )
        .with_dependency("auth");

        assert!(feature.dependencies.contains(&"auth".to_string()));
    }

    #[test]
    fn test_enterprise_feature_validation() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );
        assert!(feature.validate().is_ok());
    }

    #[test]
    fn test_enterprise_feature_validation_empty_id() {
        let feature = EnterpriseFeature::new(
            "",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );
        assert!(feature.validate().is_err());
    }

    #[test]
    fn test_boilerplate_metadata_creation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        assert_eq!(metadata.id, "spring-boot-enterprise");
        assert_eq!(metadata.name, "Enterprise Spring Boot");
        assert_eq!(metadata.version, "1.0.0");
    }

    #[test]
    fn test_boilerplate_metadata_with_features() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        let auth_feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );

        metadata = metadata.with_feature(auth_feature);

        assert_eq!(metadata.enterprise_features.len(), 1);
        assert!(metadata.has_feature("auth"));
        assert!(metadata.get_feature("auth").is_some());
    }

    #[test]
    fn test_boilerplate_metadata_validation() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        assert!(metadata.validate().is_ok());
    }

    #[test]
    fn test_boilerplate_metadata_validation_invalid_version() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0",
            stack,
            "/path/to/boilerplate",
        );

        assert!(metadata.validate().is_err());
    }

    #[test]
    fn test_feature_category_display() {
        assert_eq!(FeatureCategory::Security.as_str(), "security");
        assert_eq!(FeatureCategory::Compliance.as_str(), "compliance");
        assert_eq!(FeatureCategory::Monitoring.as_str(), "monitoring");
        assert_eq!(FeatureCategory::MultiTenancy.as_str(), "multi_tenancy");
        assert_eq!(FeatureCategory::Governance.as_str(), "governance");
    }

    #[test]
    fn test_feature_category_from_str() {
        assert_eq!(
            FeatureCategory::from_str("security"),
            Some(FeatureCategory::Security)
        );
        assert_eq!(
            FeatureCategory::from_str("compliance"),
            Some(FeatureCategory::Compliance)
        );
        assert_eq!(FeatureCategory::from_str("invalid"), None);
    }

    #[test]
    fn test_version_comparison() {
        assert_eq!(compare_versions("2.0.0", "1.0.0"), 1);
        assert_eq!(compare_versions("1.0.0", "2.0.0"), -1);
        assert_eq!(compare_versions("1.0.0", "1.0.0"), 0);
        assert_eq!(compare_versions("1.5.0", "1.4.0"), 1);
        assert_eq!(compare_versions("1.0.5", "1.0.4"), 1);
    }

    #[test]
    fn test_is_valid_semver() {
        assert!(is_valid_semver("1.0.0"));
        assert!(is_valid_semver("0.0.0"));
        assert!(is_valid_semver("10.20.30"));
        assert!(!is_valid_semver("1.0"));
        assert!(!is_valid_semver("1.0.0.0"));
        assert!(!is_valid_semver("a.b.c"));
    }
}


#[cfg(test)]
mod property_tests {
    use super::*;

    /// Property 2: Feature Consistency
    /// *For any* enterprise boilerplate and set of enabled features, the same features
    /// SHALL be injected consistently across all generated projects using that boilerplate,
    /// regardless of generation order or timing.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_same_features_always_present() {
        // Create a boilerplate with multiple features
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let mut metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Add security features
        let auth_feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );

        let authz_feature = EnterpriseFeature::new(
            "authz",
            "Authorization",
            "Role-based authorization",
            FeatureCategory::Security,
        )
        .with_dependency("auth");

        // Add compliance features
        let audit_feature = EnterpriseFeature::new(
            "audit",
            "Audit Logging",
            "Comprehensive audit logging",
            FeatureCategory::Compliance,
        );

        // Add monitoring features
        let logging_feature = EnterpriseFeature::new(
            "logging",
            "Structured Logging",
            "Structured logging with correlation IDs",
            FeatureCategory::Monitoring,
        );

        metadata = metadata
            .with_feature(auth_feature)
            .with_feature(authz_feature)
            .with_feature(audit_feature)
            .with_feature(logging_feature);

        // Verify all features are present
        assert_eq!(metadata.enterprise_features.len(), 4);
        assert!(metadata.has_feature("auth"));
        assert!(metadata.has_feature("authz"));
        assert!(metadata.has_feature("audit"));
        assert!(metadata.has_feature("logging"));

        // Verify feature IDs are consistent
        let feature_ids: Vec<String> = metadata
            .enterprise_features
            .iter()
            .map(|f| f.id.clone())
            .collect();
        assert_eq!(
            feature_ids,
            vec!["auth", "authz", "audit", "logging"]
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );

        // Verify included_features list matches enterprise_features
        assert_eq!(metadata.included_features.len(), metadata.enterprise_features.len());
        for feature in &metadata.enterprise_features {
            assert!(metadata.included_features.contains(&feature.id));
        }
    }

    /// Property 2: Feature Consistency - Dependencies are preserved
    /// *For any* enterprise feature with dependencies, those dependencies SHALL be
    /// consistently maintained across all operations.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_dependencies_preserved() {
        // Create features with dependencies
        let auth_feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );

        let authz_feature = EnterpriseFeature::new(
            "authz",
            "Authorization",
            "Role-based authorization",
            FeatureCategory::Security,
        )
        .with_dependency("auth");

        let audit_feature = EnterpriseFeature::new(
            "audit",
            "Audit Logging",
            "Comprehensive audit logging",
            FeatureCategory::Compliance,
        )
        .with_dependency("auth")
        .with_dependency("authz");

        // Verify dependencies are preserved
        assert_eq!(auth_feature.dependencies.len(), 0);
        assert_eq!(authz_feature.dependencies.len(), 1);
        assert!(authz_feature.dependencies.contains(&"auth".to_string()));

        assert_eq!(audit_feature.dependencies.len(), 2);
        assert!(audit_feature.dependencies.contains(&"auth".to_string()));
        assert!(audit_feature.dependencies.contains(&"authz".to_string()));
    }

    /// Property 2: Feature Consistency - Feature categories are consistent
    /// *For any* enterprise feature, its category SHALL remain consistent and
    /// be one of the defined categories.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_categories_valid() {
        let categories = vec![
            FeatureCategory::Security,
            FeatureCategory::Compliance,
            FeatureCategory::Monitoring,
            FeatureCategory::MultiTenancy,
            FeatureCategory::Governance,
            FeatureCategory::Other,
        ];

        for category in categories {
            let feature = EnterpriseFeature::new(
                "test_feature",
                "Test Feature",
                "Test feature description",
                category,
            );

            // Verify category is preserved
            assert_eq!(feature.category, category);

            // Verify category can be converted to string
            let category_str = category.as_str();
            assert!(!category_str.is_empty());

            // Verify category can be parsed back
            let parsed = FeatureCategory::from_str(category_str);
            assert_eq!(parsed, Some(category));
        }
    }

    /// Property 2: Feature Consistency - Metadata validation is consistent
    /// *For any* boilerplate metadata, validation SHALL always produce the same
    /// result for the same input.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_validation_idempotent() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        let metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        );

        // Validate multiple times - should always succeed
        assert!(metadata.validate().is_ok());
        assert!(metadata.validate().is_ok());
        assert!(metadata.validate().is_ok());

        // Invalid metadata should always fail
        let invalid_stack = TechnologyStack::new("", "Spring Boot", "JVM", "Maven");
        let invalid_metadata = BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            invalid_stack,
            "/path/to/boilerplate",
        );

        // Should always fail for invalid data
        assert!(invalid_metadata.validate().is_err());
        assert!(invalid_metadata.validate().is_err());
        assert!(invalid_metadata.validate().is_err());
    }

    /// Property 2: Feature Consistency - Feature configuration is preserved
    /// *For any* enterprise feature with configuration, the configuration
    /// SHALL be consistently maintained.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_configuration_preserved() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        )
        .with_configuration("provider", "oauth2")
        .with_configuration("timeout", "30000")
        .with_configuration("retry_count", "3");

        // Verify configuration is preserved
        assert_eq!(feature.configuration.len(), 3);
        assert_eq!(feature.configuration.get("provider"), Some(&"oauth2".to_string()));
        assert_eq!(feature.configuration.get("timeout"), Some(&"30000".to_string()));
        assert_eq!(feature.configuration.get("retry_count"), Some(&"3".to_string()));
    }

    /// Property 2: Feature Consistency - Technology stack version compatibility
    /// *For any* technology stack with version constraints, version compatibility
    /// checks SHALL be consistent.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_version_compatibility() {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven")
            .with_version_constraints(Some("9.0.0".to_string()), Some("11.0.0".to_string()));

        // Test multiple times - should always be consistent
        for _ in 0..5 {
            assert!(stack.is_version_compatible("9.0.0"));
            assert!(stack.is_version_compatible("10.0.0"));
            assert!(stack.is_version_compatible("11.0.0"));
            assert!(!stack.is_version_compatible("8.0.0"));
            assert!(!stack.is_version_compatible("12.0.0"));
        }
    }

    /// Property 2: Feature Consistency - Feature modules are preserved
    /// *For any* enterprise feature with included modules, the modules
    /// SHALL be consistently maintained.
    ///
    /// **Validates: Requirements F7-2-2.1, F7-2-2.2, F7-2-2.3**
    #[test]
    fn property_feature_consistency_modules_preserved() {
        let feature = EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        )
        .with_module("oauth2-provider")
        .with_module("jwt-handler")
        .with_module("token-manager");

        // Verify modules are preserved
        assert_eq!(feature.included_modules.len(), 3);
        assert!(feature.included_modules.contains(&"oauth2-provider".to_string()));
        assert!(feature.included_modules.contains(&"jwt-handler".to_string()));
        assert!(feature.included_modules.contains(&"token-manager".to_string()));
    }
}
