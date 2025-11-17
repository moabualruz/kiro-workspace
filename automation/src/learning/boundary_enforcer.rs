//! Learning boundary enforcement
//!
//! This module enforces learning boundaries to prevent chaotic or unintended learning.
//! It defines what data is allowed/forbidden for learning and enforces IP boundaries
//! based on workspace type and project classification.

use serde::{Deserialize, Serialize};

use super::error::{LearningError, LearningResult};

/// Data classification level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DataClassification {
    /// Public data - can be learned from
    Public,
    /// Internal data - can be learned from in same workspace type
    Internal,
    /// Proprietary data - restricted learning
    Proprietary,
    /// Sensitive data - cannot be learned from
    Sensitive,
}

impl std::fmt::Display for DataClassification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataClassification::Public => write!(f, "public"),
            DataClassification::Internal => write!(f, "internal"),
            DataClassification::Proprietary => write!(f, "proprietary"),
            DataClassification::Sensitive => write!(f, "sensitive"),
        }
    }
}

/// Project type for learning differentiation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProjectType {
    /// Personal project
    Personal,
    /// Commercial/proprietary project
    Commercial,
    /// Open-source project
    OpenSource,
    /// Private/sensitive project
    Private,
}

impl std::fmt::Display for ProjectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectType::Personal => write!(f, "personal"),
            ProjectType::Commercial => write!(f, "commercial"),
            ProjectType::OpenSource => write!(f, "open-source"),
            ProjectType::Private => write!(f, "private"),
        }
    }
}

/// Workspace type for learning differentiation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkspaceType {
    /// Personal workspace - learn from all projects
    Personal,
    /// Commercial workspace - exclude proprietary projects
    Commercial,
    /// Open-source workspace - learn from all projects, respect licensing
    OpenSource,
}

impl std::fmt::Display for WorkspaceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkspaceType::Personal => write!(f, "personal"),
            WorkspaceType::Commercial => write!(f, "commercial"),
            WorkspaceType::OpenSource => write!(f, "open-source"),
        }
    }
}

/// Allowed learning data types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllowedLearningData {
    /// Code structure and organization
    pub code_structure: bool,
    /// Naming conventions
    pub naming_conventions: bool,
    /// Architectural patterns
    pub architectural_patterns: bool,
    /// Template improvements
    pub template_improvements: bool,
    /// Boilerplate enhancements
    pub boilerplate_enhancements: bool,
}

impl Default for AllowedLearningData {
    fn default() -> Self {
        AllowedLearningData {
            code_structure: true,
            naming_conventions: true,
            architectural_patterns: true,
            template_improvements: true,
            boilerplate_enhancements: true,
        }
    }
}

/// Forbidden learning data types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForbiddenLearningData {
    /// Business logic
    pub business_logic: bool,
    /// Proprietary algorithms
    pub proprietary_algorithms: bool,
    /// Sensitive data
    pub sensitive_data: bool,
    /// PII (Personally Identifiable Information)
    pub pii: bool,
    /// Security credentials
    pub security_credentials: bool,
    /// Compliance-sensitive content
    pub compliance_sensitive_content: bool,
}

impl Default for ForbiddenLearningData {
    fn default() -> Self {
        ForbiddenLearningData {
            business_logic: true,
            proprietary_algorithms: true,
            sensitive_data: true,
            pii: true,
            security_credentials: true,
            compliance_sensitive_content: true,
        }
    }
}

/// Eligible pattern types for learning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EligiblePatterns {
    /// Naming patterns
    pub naming: bool,
    /// Domain patterns
    pub domain: bool,
    /// Architectural patterns
    pub architectural: bool,
    /// Code patterns
    pub code: bool,
}

impl Default for EligiblePatterns {
    fn default() -> Self {
        EligiblePatterns {
            naming: true,
            domain: true,
            architectural: true,
            code: true,
        }
    }
}

/// Learning boundary configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningBoundaryConfig {
    /// Workspace type
    pub workspace_type: WorkspaceType,
    /// Allowed learning data
    pub allowed_data: AllowedLearningData,
    /// Forbidden learning data
    pub forbidden_data: ForbiddenLearningData,
    /// Eligible patterns
    pub eligible_patterns: EligiblePatterns,
    /// Project types to exclude from learning
    pub excluded_project_types: Vec<ProjectType>,
    /// Require explicit permission for proprietary projects
    pub require_permission_for_proprietary: bool,
    /// Anonymize sensitive business data
    pub anonymize_business_data: bool,
    /// Exclude PII from pattern extraction
    pub exclude_pii: bool,
}

impl Default for LearningBoundaryConfig {
    fn default() -> Self {
        LearningBoundaryConfig {
            workspace_type: WorkspaceType::Personal,
            allowed_data: AllowedLearningData::default(),
            forbidden_data: ForbiddenLearningData::default(),
            eligible_patterns: EligiblePatterns::default(),
            excluded_project_types: vec![],
            require_permission_for_proprietary: true,
            anonymize_business_data: true,
            exclude_pii: true,
        }
    }
}

impl LearningBoundaryConfig {
    /// Create configuration for personal workspace
    pub fn personal() -> Self {
        LearningBoundaryConfig {
            workspace_type: WorkspaceType::Personal,
            excluded_project_types: vec![],
            require_permission_for_proprietary: false,
            ..Default::default()
        }
    }

    /// Create configuration for commercial workspace
    pub fn commercial() -> Self {
        LearningBoundaryConfig {
            workspace_type: WorkspaceType::Commercial,
            excluded_project_types: vec![ProjectType::Commercial, ProjectType::Private],
            require_permission_for_proprietary: true,
            ..Default::default()
        }
    }

    /// Create configuration for open-source workspace
    pub fn open_source() -> Self {
        LearningBoundaryConfig {
            workspace_type: WorkspaceType::OpenSource,
            excluded_project_types: vec![ProjectType::Private],
            require_permission_for_proprietary: false,
            ..Default::default()
        }
    }
}

/// Learning boundary enforcer
pub struct LearningBoundaryEnforcer {
    config: LearningBoundaryConfig,
}

impl LearningBoundaryEnforcer {
    /// Create a new learning boundary enforcer
    pub fn new(config: LearningBoundaryConfig) -> Self {
        LearningBoundaryEnforcer { config }
    }

    /// Check if a project is eligible for learning
    pub fn is_project_eligible_for_learning(&self, project_type: ProjectType) -> bool {
        // Check if project type is excluded
        if self.config.excluded_project_types.contains(&project_type) {
            return false;
        }

        // Check workspace-specific rules
        match self.config.workspace_type {
            WorkspaceType::Personal => true,
            WorkspaceType::Commercial => {
                // Exclude commercial and private projects
                project_type != ProjectType::Commercial && project_type != ProjectType::Private
            }
            WorkspaceType::OpenSource => {
                // Exclude only private projects
                project_type != ProjectType::Private
            }
        }
    }

    /// Check if data classification is allowed for learning
    pub fn is_data_classification_allowed(&self, classification: DataClassification) -> bool {
        match classification {
            DataClassification::Public => true,
            DataClassification::Internal => {
                // Internal data allowed in same workspace type
                self.config.workspace_type != WorkspaceType::Commercial
            }
            DataClassification::Proprietary => {
                // Proprietary data only allowed in personal workspace
                self.config.workspace_type == WorkspaceType::Personal
            }
            DataClassification::Sensitive => false,
        }
    }

    /// Check if a data type is allowed for learning
    pub fn is_data_type_allowed(&self, data_type: &str) -> bool {
        match data_type {
            "code_structure" => self.config.allowed_data.code_structure,
            "naming_conventions" => self.config.allowed_data.naming_conventions,
            "architectural_patterns" => self.config.allowed_data.architectural_patterns,
            "template_improvements" => self.config.allowed_data.template_improvements,
            "boilerplate_enhancements" => self.config.allowed_data.boilerplate_enhancements,
            _ => false,
        }
    }

    /// Check if a data type is forbidden for learning
    pub fn is_data_type_forbidden(&self, data_type: &str) -> bool {
        match data_type {
            "business_logic" => self.config.forbidden_data.business_logic,
            "proprietary_algorithms" => self.config.forbidden_data.proprietary_algorithms,
            "sensitive_data" => self.config.forbidden_data.sensitive_data,
            "pii" => self.config.forbidden_data.pii,
            "security_credentials" => self.config.forbidden_data.security_credentials,
            "compliance_sensitive_content" => self.config.forbidden_data.compliance_sensitive_content,
            _ => false,
        }
    }

    /// Check if a pattern type is eligible for learning
    pub fn is_pattern_type_eligible(&self, pattern_type: &str) -> bool {
        match pattern_type {
            "naming" => self.config.eligible_patterns.naming,
            "domain" => self.config.eligible_patterns.domain,
            "architectural" => self.config.eligible_patterns.architectural,
            "code" => self.config.eligible_patterns.code,
            _ => false,
        }
    }

    /// Validate that data is eligible for learning
    pub fn validate_data_eligibility(
        &self,
        project_type: ProjectType,
        data_classification: DataClassification,
        data_types: &[&str],
    ) -> LearningResult<()> {
        // Check project eligibility
        if !self.is_project_eligible_for_learning(project_type) {
            return Err(LearningError::BoundaryViolation(format!(
                "Project type {} is not eligible for learning in {} workspace",
                project_type, self.config.workspace_type
            )));
        }

        // Check data classification
        if !self.is_data_classification_allowed(data_classification) {
            return Err(LearningError::BoundaryViolation(format!(
                "Data classification {} is not allowed for learning",
                data_classification
            )));
        }

        // Check data types
        for data_type in data_types {
            if self.is_data_type_forbidden(data_type) {
                return Err(LearningError::BoundaryViolation(format!(
                    "Data type {} is forbidden for learning",
                    data_type
                )));
            }

            if !self.is_data_type_allowed(data_type) {
                return Err(LearningError::BoundaryViolation(format!(
                    "Data type {} is not allowed for learning",
                    data_type
                )));
            }
        }

        Ok(())
    }

    /// Anonymize sensitive data
    pub fn anonymize_data(&self, data: &str) -> String {
        if !self.config.anonymize_business_data {
            return data.to_string();
        }

        // Replace common sensitive patterns
        let mut result = data.to_string();

        // Replace email addresses
        result = regex::Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}")
            .ok()
            .and_then(|re| Some(re.replace_all(&result, "[EMAIL]").to_string()))
            .unwrap_or(result);

        // Replace phone numbers
        result = regex::Regex::new(r"\b\d{3}[-.]?\d{3}[-.]?\d{4}\b")
            .ok()
            .and_then(|re| Some(re.replace_all(&result, "[PHONE]").to_string()))
            .unwrap_or(result);

        // Replace URLs
        result = regex::Regex::new(r"https?://[^\s]+")
            .ok()
            .and_then(|re| Some(re.replace_all(&result, "[URL]").to_string()))
            .unwrap_or(result);

        // Replace IP addresses
        result = regex::Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")
            .ok()
            .and_then(|re| Some(re.replace_all(&result, "[IP]").to_string()))
            .unwrap_or(result);

        result
    }

    /// Extract PII patterns from data
    pub fn extract_pii_patterns(&self, data: &str) -> Vec<String> {
        let mut pii_patterns = Vec::new();

        // Extract email addresses
        if let Ok(re) = regex::Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}") {
            for cap in re.captures_iter(data) {
                if let Some(m) = cap.get(0) {
                    pii_patterns.push(m.as_str().to_string());
                }
            }
        }

        // Extract phone numbers
        if let Ok(re) = regex::Regex::new(r"\b\d{3}[-.]?\d{3}[-.]?\d{4}\b") {
            for cap in re.captures_iter(data) {
                if let Some(m) = cap.get(0) {
                    pii_patterns.push(m.as_str().to_string());
                }
            }
        }

        pii_patterns
    }

    /// Check if data contains PII
    pub fn contains_pii(&self, data: &str) -> bool {
        if !self.config.exclude_pii {
            return false;
        }

        !self.extract_pii_patterns(data).is_empty()
    }

    /// Get the configuration
    pub fn config(&self) -> &LearningBoundaryConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_personal_workspace_allows_all_projects() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Personal));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Commercial));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::OpenSource));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Private));
    }

    #[test]
    fn test_commercial_workspace_excludes_proprietary() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::commercial());

        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Personal));
        assert!(!enforcer.is_project_eligible_for_learning(ProjectType::Commercial));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::OpenSource));
        assert!(!enforcer.is_project_eligible_for_learning(ProjectType::Private));
    }

    #[test]
    fn test_open_source_workspace_excludes_private() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::open_source());

        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Personal));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Commercial));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::OpenSource));
        assert!(!enforcer.is_project_eligible_for_learning(ProjectType::Private));
    }

    #[test]
    fn test_data_classification_allowed() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        assert!(enforcer.is_data_classification_allowed(DataClassification::Public));
        assert!(enforcer.is_data_classification_allowed(DataClassification::Internal));
        assert!(enforcer.is_data_classification_allowed(DataClassification::Proprietary));
        assert!(!enforcer.is_data_classification_allowed(DataClassification::Sensitive));
    }

    #[test]
    fn test_anonymize_data() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        let data = "Contact john@example.com or call 555-123-4567";
        let anonymized = enforcer.anonymize_data(data);

        assert!(anonymized.contains("[EMAIL]"));
        assert!(anonymized.contains("[PHONE]"));
        assert!(!anonymized.contains("john@example.com"));
        assert!(!anonymized.contains("555-123-4567"));
    }

    #[test]
    fn test_contains_pii() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        assert!(enforcer.contains_pii("Contact john@example.com"));
        assert!(enforcer.contains_pii("Call 555-123-4567"));
        assert!(!enforcer.contains_pii("This is normal code"));
    }
}
