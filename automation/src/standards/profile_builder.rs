use crate::standards::{
    Severity, StandardDefinition, StandardProfile, StandardReference,
};
use chrono::Utc;
use std::collections::HashMap;

/// Error type for profile builder operations
#[derive(Debug, Clone)]
pub enum ProfileBuilderError {
    InvalidTechnologyStack(String),
    DuplicateStandard(String),
    EmptyProfile,
    InvalidSeverityOverride(String),
    StandardNotFound(String),
}

impl std::fmt::Display for ProfileBuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProfileBuilderError::InvalidTechnologyStack(msg) => {
                write!(f, "Invalid technology stack: {}", msg)
            }
            ProfileBuilderError::DuplicateStandard(id) => {
                write!(f, "Standard '{}' already added to profile", id)
            }
            ProfileBuilderError::EmptyProfile => {
                write!(f, "Profile must contain at least one standard")
            }
            ProfileBuilderError::InvalidSeverityOverride(msg) => {
                write!(f, "Invalid severity override: {}", msg)
            }
            ProfileBuilderError::StandardNotFound(id) => {
                write!(f, "Standard '{}' not found", id)
            }
        }
    }
}

impl std::error::Error for ProfileBuilderError {}

/// Supported technology stacks
pub const SUPPORTED_TECHNOLOGIES: &[&str] = &[
    "TypeScript",
    "Python",
    "Rust",
    "Go",
    "Kotlin",
    "Java",
    "PHP",
    "Node.js",
    "React",
    "Vue",
    "Angular",
    "Django",
    "FastAPI",
    "Spring Boot",
    "Axum",
    "Gin",
    "Fiber",
    "Echo",
    "Ktor",
    "Symfony",
    "Laravel",
    "Flutter",
    "Dart",
];

/// Builder for creating standard profiles
pub struct ProfileBuilder {
    id: String,
    name: String,
    description: String,
    technology_stack: Vec<String>,
    standards: HashMap<String, StandardReference>,
}

impl ProfileBuilder {
    /// Create a new profile builder
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            technology_stack: Vec::new(),
            standards: HashMap::new(),
        }
    }

    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Add a technology to the stack
    pub fn add_technology(mut self, technology: impl Into<String>) -> Result<Self, ProfileBuilderError> {
        let tech = technology.into();
        
        // Validate technology
        if !SUPPORTED_TECHNOLOGIES.contains(&tech.as_str()) {
            return Err(ProfileBuilderError::InvalidTechnologyStack(format!(
                "Technology '{}' is not supported. Supported: {:?}",
                tech, SUPPORTED_TECHNOLOGIES
            )));
        }

        if !self.technology_stack.contains(&tech) {
            self.technology_stack.push(tech);
        }

        Ok(self)
    }

    /// Add multiple technologies
    pub fn with_technologies(
        mut self,
        technologies: Vec<String>,
    ) -> Result<Self, ProfileBuilderError> {
        for tech in technologies {
            self = self.add_technology(tech)?;
        }
        Ok(self)
    }

    /// Add a standard to the profile
    pub fn add_standard(
        mut self,
        standard_id: impl Into<String>,
        version: impl Into<String>,
    ) -> Result<Self, ProfileBuilderError> {
        let standard_id = standard_id.into();

        if self.standards.contains_key(&standard_id) {
            return Err(ProfileBuilderError::DuplicateStandard(standard_id));
        }

        self.standards.insert(
            standard_id.clone(),
            StandardReference {
                standard_id,
                version: version.into(),
                severity_override: None,
            },
        );

        Ok(self)
    }

    /// Add a standard with severity override
    pub fn add_standard_with_severity(
        mut self,
        standard_id: impl Into<String>,
        version: impl Into<String>,
        severity: Severity,
    ) -> Result<Self, ProfileBuilderError> {
        let standard_id = standard_id.into();

        if self.standards.contains_key(&standard_id) {
            return Err(ProfileBuilderError::DuplicateStandard(standard_id));
        }

        self.standards.insert(
            standard_id.clone(),
            StandardReference {
                standard_id,
                version: version.into(),
                severity_override: Some(severity),
            },
        );

        Ok(self)
    }

    /// Override severity for an existing standard in the profile
    pub fn override_severity(
        mut self,
        standard_id: impl Into<String>,
        severity: Severity,
    ) -> Result<Self, ProfileBuilderError> {
        let standard_id = standard_id.into();

        if let Some(reference) = self.standards.get_mut(&standard_id) {
            reference.severity_override = Some(severity);
            Ok(self)
        } else {
            Err(ProfileBuilderError::StandardNotFound(standard_id))
        }
    }

    /// Build the profile
    pub fn build(self) -> Result<StandardProfile, ProfileBuilderError> {
        // Validate technology stack
        if self.technology_stack.is_empty() {
            return Err(ProfileBuilderError::InvalidTechnologyStack(
                "Profile must specify at least one technology".to_string(),
            ));
        }

        // Validate standards
        if self.standards.is_empty() {
            return Err(ProfileBuilderError::EmptyProfile);
        }

        let standards: Vec<StandardReference> = self.standards.into_values().collect();

        Ok(StandardProfile {
            id: self.id,
            name: self.name,
            description: self.description,
            technology_stack: self.technology_stack,
            standards,
            created_at: Some(Utc::now()),
            updated_at: Some(Utc::now()),
        })
    }
}

/// Profile applicator for applying profiles to projects
pub struct ProfileApplicator {
    standards_store: HashMap<String, StandardDefinition>,
}

impl ProfileApplicator {
    /// Create a new profile applicator
    pub fn new() -> Self {
        Self {
            standards_store: HashMap::new(),
        }
    }

    /// Register a standard definition
    pub fn register_standard(&mut self, standard: StandardDefinition) {
        self.standards_store
            .insert(standard.id.clone(), standard);
    }

    /// Register multiple standards
    pub fn register_standards(&mut self, standards: Vec<StandardDefinition>) {
        for standard in standards {
            self.register_standard(standard);
        }
    }

    /// Apply a profile and resolve all standards
    pub fn apply_profile(
        &self,
        profile: &StandardProfile,
    ) -> Result<Vec<StandardDefinition>, ProfileBuilderError> {
        let mut resolved_standards = Vec::new();

        for reference in &profile.standards {
            let standard = self
                .standards_store
                .get(&reference.standard_id)
                .ok_or_else(|| {
                    ProfileBuilderError::StandardNotFound(reference.standard_id.clone())
                })?;

            // Apply severity override if present
            let mut resolved_standard = standard.clone();
            if let Some(override_severity) = reference.severity_override {
                for rule in &mut resolved_standard.rules {
                    rule.severity = override_severity;
                }
            }

            resolved_standards.push(resolved_standard);
        }

        Ok(resolved_standards)
    }

    /// Get all standards referenced by a profile
    pub fn get_profile_standards(
        &self,
        profile: &StandardProfile,
    ) -> Result<Vec<(StandardDefinition, Option<Severity>)>, ProfileBuilderError> {
        let mut standards = Vec::new();

        for reference in &profile.standards {
            let standard = self
                .standards_store
                .get(&reference.standard_id)
                .ok_or_else(|| {
                    ProfileBuilderError::StandardNotFound(reference.standard_id.clone())
                })?;

            standards.push((standard.clone(), reference.severity_override));
        }

        Ok(standards)
    }
}

impl Default for ProfileApplicator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{RuleExample, StandardCategory, StandardRuleDefinition, StandardDefinition, Severity};

    #[test]
    fn test_profile_builder_basic() {
        let profile = ProfileBuilder::new("typescript-strict", "TypeScript Strict")
            .with_description("Strict standards for TypeScript")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.id, "typescript-strict");
        assert_eq!(p.name, "TypeScript Strict");
        assert_eq!(p.technology_stack.len(), 1);
        assert_eq!(p.standards.len(), 1);
    }

    #[test]
    fn test_profile_builder_multiple_technologies() {
        let profile = ProfileBuilder::new("full-stack", "Full Stack")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_technology("Node.js".to_string())
            .unwrap()
            .add_technology("React".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.technology_stack.len(), 3);
    }

    #[test]
    fn test_profile_builder_invalid_technology() {
        let result = ProfileBuilder::new("test", "Test")
            .add_technology("InvalidTech".to_string());

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_duplicate_standard() {
        let result = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .add_standard("naming-conventions", "1.0.0");

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_empty_profile() {
        let result = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .build();

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_no_technology() {
        let result = ProfileBuilder::new("test", "Test")
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .build();

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_with_severity_override() {
        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Critical)
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.standards[0].severity_override, Some(Severity::Critical));
    }

    #[test]
    fn test_profile_builder_override_severity() {
        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .override_severity("naming-conventions", Severity::Error)
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.standards[0].severity_override, Some(Severity::Error));
    }

    #[test]
    fn test_profile_applicator_apply_profile() {
        let mut applicator = ProfileApplicator::new();

        let standard = StandardDefinition {
            id: "naming-conventions".to_string(),
            name: "Naming Conventions".to_string(),
            description: "Naming conventions".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        applicator.register_standard(standard);

        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Error)
            .unwrap()
            .build()
            .unwrap();

        let resolved = applicator.apply_profile(&profile).unwrap();

        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].rules[0].severity, Severity::Error);
    }

    #[test]
    fn test_profile_applicator_missing_standard() {
        let applicator = ProfileApplicator::new();

        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("missing-standard", "1.0.0")
            .unwrap()
            .build()
            .unwrap();

        let result = applicator.apply_profile(&profile);
        assert!(result.is_err());
    }
}
