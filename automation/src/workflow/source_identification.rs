//! Source Identification System
//!
//! Implements source identification for generated code issues.
//! Traces issues back to their source templates, boilerplates, or workspace rules.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Source type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceType {
    /// Source is a template
    Template,
    /// Source is a boilerplate
    Boilerplate,
    /// Source is a workspace rule
    WorkspaceRule,
    /// Source is project configuration
    ProjectConfig,
}

impl std::fmt::Display for SourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SourceType::Template => write!(f, "Template"),
            SourceType::Boilerplate => write!(f, "Boilerplate"),
            SourceType::WorkspaceRule => write!(f, "Workspace Rule"),
            SourceType::ProjectConfig => write!(f, "Project Config"),
        }
    }
}

/// Source identification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceIdentification {
    /// Unique identifier for this identification
    pub id: String,
    /// Issue ID being identified
    pub issue_id: String,
    /// Type of source
    pub source_type: SourceType,
    /// Path to the source file
    pub source_path: String,
    /// Version of the source
    pub source_version: String,
    /// Confidence score (0.0-1.0)
    pub confidence: f32,
    /// Method used for identification
    pub analysis_method: String,
    /// Whether identification has been verified
    pub verified: bool,
    /// Timestamp of identification
    pub identified_at: DateTime<Utc>,
    /// Who performed the identification
    pub identified_by: String,
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl SourceIdentification {
    /// Create a new source identification
    pub fn new(
        issue_id: String,
        source_type: SourceType,
        source_path: String,
        source_version: String,
        confidence: f32,
        analysis_method: String,
        identified_by: String,
    ) -> Self {
        SourceIdentification {
            id: uuid::Uuid::new_v4().to_string(),
            issue_id,
            source_type,
            source_path,
            source_version,
            confidence,
            analysis_method,
            verified: false,
            identified_at: Utc::now(),
            identified_by,
            metadata: HashMap::new(),
        }
    }

    /// Mark as verified
    pub fn mark_verified(mut self) -> Self {
        self.verified = true;
        self
    }

    /// Add metadata
    pub fn add_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Check if identification is high confidence
    pub fn is_high_confidence(&self) -> bool {
        self.confidence >= 0.8
    }
}

/// Source identification method
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdentificationMethod {
    /// Pattern matching against templates
    PatternMatching,
    /// Code fingerprinting
    Fingerprinting,
    /// Metadata correlation
    MetadataCorrelation,
    /// Reverse engineering
    ReverseEngineering,
    /// Manual identification
    Manual,
}

impl std::fmt::Display for IdentificationMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IdentificationMethod::PatternMatching => write!(f, "Pattern Matching"),
            IdentificationMethod::Fingerprinting => write!(f, "Fingerprinting"),
            IdentificationMethod::MetadataCorrelation => write!(f, "Metadata Correlation"),
            IdentificationMethod::ReverseEngineering => write!(f, "Reverse Engineering"),
            IdentificationMethod::Manual => write!(f, "Manual"),
        }
    }
}

/// Source identification candidate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentificationCandidate {
    /// Source type
    pub source_type: SourceType,
    /// Source path
    pub source_path: String,
    /// Source version
    pub source_version: String,
    /// Confidence score
    pub confidence: f32,
    /// Identification method
    pub method: IdentificationMethod,
}

impl IdentificationCandidate {
    /// Create a new identification candidate
    pub fn new(
        source_type: SourceType,
        source_path: String,
        source_version: String,
        confidence: f32,
        method: IdentificationMethod,
    ) -> Self {
        IdentificationCandidate {
            source_type,
            source_path,
            source_version,
            confidence,
            method,
        }
    }
}

/// Source identification engine
pub struct SourceIdentificationEngine {
    /// Template registry
    templates: HashMap<String, TemplateInfo>,
    /// Boilerplate registry
    boilerplates: HashMap<String, BoilerplateInfo>,
    /// Identification history
    identifications: Vec<SourceIdentification>,
}

/// Template information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateInfo {
    /// Template path
    pub path: String,
    /// Template version
    pub version: String,
    /// Template content hash
    pub content_hash: String,
    /// Template patterns
    pub patterns: Vec<String>,
}

/// Boilerplate information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateInfo {
    /// Boilerplate path
    pub path: String,
    /// Boilerplate version
    pub version: String,
    /// Boilerplate content hash
    pub content_hash: String,
    /// Boilerplate patterns
    pub patterns: Vec<String>,
}

impl SourceIdentificationEngine {
    /// Create a new source identification engine
    pub fn new() -> Self {
        SourceIdentificationEngine {
            templates: HashMap::new(),
            boilerplates: HashMap::new(),
            identifications: Vec::new(),
        }
    }

    /// Register a template
    pub fn register_template(&mut self, info: TemplateInfo) {
        self.templates.insert(info.path.clone(), info);
    }

    /// Register a boilerplate
    pub fn register_boilerplate(&mut self, info: BoilerplateInfo) {
        self.boilerplates.insert(info.path.clone(), info);
    }

    /// Identify source for an issue
    pub fn identify_source(
        &mut self,
        issue_id: String,
        code_pattern: String,
        identified_by: String,
    ) -> Result<SourceIdentification, String> {
        // Try pattern matching against templates
        let mut candidates = Vec::new();

        for (_, template) in &self.templates {
            for pattern in &template.patterns {
                if code_pattern.contains(pattern) {
                    candidates.push(IdentificationCandidate::new(
                        SourceType::Template,
                        template.path.clone(),
                        template.version.clone(),
                        0.9,
                        IdentificationMethod::PatternMatching,
                    ));
                }
            }
        }

        for (_, boilerplate) in &self.boilerplates {
            for pattern in &boilerplate.patterns {
                if code_pattern.contains(pattern) {
                    candidates.push(IdentificationCandidate::new(
                        SourceType::Boilerplate,
                        boilerplate.path.clone(),
                        boilerplate.version.clone(),
                        0.85,
                        IdentificationMethod::PatternMatching,
                    ));
                }
            }
        }

        if candidates.is_empty() {
            return Err("No source identified for issue".to_string());
        }

        // Sort by confidence (highest first)
        candidates.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());

        let best = &candidates[0];
        let identification = SourceIdentification::new(
            issue_id,
            best.source_type,
            best.source_path.clone(),
            best.source_version.clone(),
            best.confidence,
            best.method.to_string(),
            identified_by,
        );

        self.identifications.push(identification.clone());
        Ok(identification)
    }

    /// Get all candidates for an issue
    pub fn get_candidates(
        &self,
        code_pattern: String,
    ) -> Vec<IdentificationCandidate> {
        let mut candidates = Vec::new();

        for (_, template) in &self.templates {
            for pattern in &template.patterns {
                if code_pattern.contains(pattern) {
                    candidates.push(IdentificationCandidate::new(
                        SourceType::Template,
                        template.path.clone(),
                        template.version.clone(),
                        0.9,
                        IdentificationMethod::PatternMatching,
                    ));
                }
            }
        }

        for (_, boilerplate) in &self.boilerplates {
            for pattern in &boilerplate.patterns {
                if code_pattern.contains(pattern) {
                    candidates.push(IdentificationCandidate::new(
                        SourceType::Boilerplate,
                        boilerplate.path.clone(),
                        boilerplate.version.clone(),
                        0.85,
                        IdentificationMethod::PatternMatching,
                    ));
                }
            }
        }

        // Sort by confidence (highest first)
        candidates.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());
        candidates
    }

    /// Get identification history
    pub fn identification_history(&self) -> &[SourceIdentification] {
        &self.identifications
    }

    /// Get identification by issue ID
    pub fn get_identification(&self, issue_id: &str) -> Option<&SourceIdentification> {
        self.identifications
            .iter()
            .find(|i| i.issue_id == issue_id)
    }

    /// Get high confidence identifications
    pub fn high_confidence_identifications(&self) -> Vec<&SourceIdentification> {
        self.identifications
            .iter()
            .filter(|i| i.is_high_confidence())
            .collect()
    }

    /// Get statistics
    pub fn statistics(&self) -> SourceIdentificationStatistics {
        let total_identifications = self.identifications.len();
        let verified_count = self
            .identifications
            .iter()
            .filter(|i| i.verified)
            .count();
        let high_confidence_count = self
            .identifications
            .iter()
            .filter(|i| i.is_high_confidence())
            .count();

        let mut by_source_type = HashMap::new();
        for identification in &self.identifications {
            *by_source_type
                .entry(identification.source_type.to_string())
                .or_insert(0) += 1;
        }

        SourceIdentificationStatistics {
            total_identifications,
            verified_count,
            high_confidence_count,
            by_source_type,
        }
    }
}

impl Default for SourceIdentificationEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Source identification statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceIdentificationStatistics {
    /// Total identifications performed
    pub total_identifications: usize,
    /// Verified identifications
    pub verified_count: usize,
    /// High confidence identifications
    pub high_confidence_count: usize,
    /// Identifications by source type
    pub by_source_type: HashMap<String, usize>,
}

impl SourceIdentificationStatistics {
    /// Get verification rate
    pub fn verification_rate(&self) -> f32 {
        if self.total_identifications == 0 {
            1.0
        } else {
            self.verified_count as f32 / self.total_identifications as f32
        }
    }

    /// Get high confidence rate
    pub fn high_confidence_rate(&self) -> f32 {
        if self.total_identifications == 0 {
            1.0
        } else {
            self.high_confidence_count as f32 / self.total_identifications as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_source_identification_creation() {
        let identification = SourceIdentification::new(
            "issue-001".to_string(),
            SourceType::Template,
            "templates/service.template.rs".to_string(),
            "1.0.0".to_string(),
            0.95,
            "Pattern Matching".to_string(),
            "analyzer@example.com".to_string(),
        );

        assert_eq!(identification.issue_id, "issue-001");
        assert_eq!(identification.source_type, SourceType::Template);
        assert!(!identification.verified);
    }

    #[test]
    fn test_source_identification_verification() {
        let identification = SourceIdentification::new(
            "issue-001".to_string(),
            SourceType::Template,
            "templates/service.template.rs".to_string(),
            "1.0.0".to_string(),
            0.95,
            "Pattern Matching".to_string(),
            "analyzer@example.com".to_string(),
        )
        .mark_verified();

        assert!(identification.verified);
    }

    #[test]
    fn test_identification_engine() {
        let mut engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/service.template.rs".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["pub struct Service".to_string()],
        };

        engine.register_template(template);

        let code_pattern = "pub struct Service { }".to_string();
        let result = engine.identify_source(
            "issue-001".to_string(),
            code_pattern,
            "analyzer@example.com".to_string(),
        );

        assert!(result.is_ok());
        let identification = result.unwrap();
        assert_eq!(identification.source_type, SourceType::Template);
    }

    #[test]
    fn test_identification_candidates() {
        let mut engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/service.template.rs".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["pub struct Service".to_string()],
        };

        engine.register_template(template);

        let code_pattern = "pub struct Service { }".to_string();
        let candidates = engine.get_candidates(code_pattern);

        assert!(!candidates.is_empty());
        assert_eq!(candidates[0].source_type, SourceType::Template);
    }

    #[test]
    fn test_identification_statistics() {
        let mut engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/service.template.rs".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["pub struct Service".to_string()],
        };

        engine.register_template(template);

        for i in 0..3 {
            let code_pattern = "pub struct Service { }".to_string();
            let _ = engine.identify_source(
                format!("issue-{:03}", i),
                code_pattern,
                "analyzer@example.com".to_string(),
            );
        }

        let stats = engine.statistics();
        assert_eq!(stats.total_identifications, 3);
    }
}

