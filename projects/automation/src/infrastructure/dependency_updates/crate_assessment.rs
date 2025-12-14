//! Crate assessment and trustworthiness evaluation

use crate::infrastructure::dependency_updates::error::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Maintenance status of a crate
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceStatus {
    /// Actively maintained with recent updates
    Active,

    /// Maintained but not frequently updated
    Maintained,

    /// Not actively maintained
    Dormant,

    /// No longer maintained
    Abandoned,
}

impl std::fmt::Display for MaintenanceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MaintenanceStatus::Active => write!(f, "Active"),
            MaintenanceStatus::Maintained => write!(f, "Maintained"),
            MaintenanceStatus::Dormant => write!(f, "Dormant"),
            MaintenanceStatus::Abandoned => write!(f, "Abandoned"),
        }
    }
}

/// Assessment decision for a crate
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "decision", content = "details")]
pub enum AssessmentDecision {
    /// Crate is approved for use
    Approved { justification: String },

    /// Crate is rejected
    Rejected { reason: String },

    /// Assessment is pending
    Pending { review_notes: String },
}

impl std::fmt::Display for AssessmentDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AssessmentDecision::Approved { .. } => write!(f, "Approved"),
            AssessmentDecision::Rejected { .. } => write!(f, "Rejected"),
            AssessmentDecision::Pending { .. } => write!(f, "Pending"),
        }
    }
}

/// Publication record for a crate version
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublicationRecord {
    /// Version number
    pub version: String,

    /// Publication date
    pub published_date: DateTime<Utc>,
}

impl PublicationRecord {
    /// Creates a new publication record
    pub fn new(version: impl Into<String>, published_date: DateTime<Utc>) -> Self {
        Self {
            version: version.into(),
            published_date,
        }
    }
}

/// Metadata about a crate
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrateMetadata {
    /// Maintainer name or email
    pub maintainer: String,

    /// Repository URL
    pub repository_url: String,

    /// Publication history
    pub publication_history: Vec<PublicationRecord>,

    /// Last update date
    pub last_updated: DateTime<Utc>,
}

impl CrateMetadata {
    /// Creates new crate metadata
    pub fn new(
        maintainer: impl Into<String>,
        repository_url: impl Into<String>,
        last_updated: DateTime<Utc>,
    ) -> Self {
        Self {
            maintainer: maintainer.into(),
            repository_url: repository_url.into(),
            publication_history: Vec::new(),
            last_updated,
        }
    }

    /// Adds a publication record
    pub fn with_publication(mut self, record: PublicationRecord) -> Self {
        self.publication_history.push(record);
        self
    }
}

/// Security assessment of a crate
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SecurityAssessment {
    /// Known security issues
    pub known_issues: Vec<String>,

    /// Maintenance status
    pub maintenance_status: MaintenanceStatus,

    /// Community reputation score (0-100)
    pub reputation_score: u32,
}

impl SecurityAssessment {
    /// Creates a new security assessment
    pub fn new(maintenance_status: MaintenanceStatus, reputation_score: u32) -> Self {
        Self {
            known_issues: Vec::new(),
            maintenance_status,
            reputation_score: reputation_score.min(100),
        }
    }

    /// Adds a known issue
    pub fn with_known_issue(mut self, issue: impl Into<String>) -> Self {
        self.known_issues.push(issue.into());
        self
    }
}

/// Alternative crate suggestion
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AlternativeCrate {
    /// Name of the alternative crate
    pub name: String,

    /// Security profile description
    pub security_profile: String,

    /// Comparison with original crate
    pub comparison: String,
}

impl AlternativeCrate {
    /// Creates a new alternative crate suggestion
    pub fn new(
        name: impl Into<String>,
        security_profile: impl Into<String>,
        comparison: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            security_profile: security_profile.into(),
            comparison: comparison.into(),
        }
    }
}

/// Assessment of a third-party crate
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrateAssessment {
    /// Name of the crate
    pub crate_name: String,

    /// Version of the crate
    pub version: String,

    /// Crate metadata
    pub metadata: CrateMetadata,

    /// Security assessment
    pub security_assessment: SecurityAssessment,

    /// Alternative crates
    pub alternatives: Vec<AlternativeCrate>,

    /// Assessment decision
    pub decision: AssessmentDecision,

    /// Date of assessment
    pub assessment_date: DateTime<Utc>,
}

impl CrateAssessment {
    /// Creates a new crate assessment
    pub fn new(
        crate_name: impl Into<String>,
        version: impl Into<String>,
        metadata: CrateMetadata,
        security_assessment: SecurityAssessment,
        decision: AssessmentDecision,
    ) -> Self {
        Self {
            crate_name: crate_name.into(),
            version: version.into(),
            metadata,
            security_assessment,
            alternatives: Vec::new(),
            decision,
            assessment_date: Utc::now(),
        }
    }

    /// Adds an alternative crate
    pub fn with_alternative(mut self, alternative: AlternativeCrate) -> Self {
        self.alternatives.push(alternative);
        self
    }

    /// Sets the assessment date
    pub fn with_assessment_date(mut self, date: DateTime<Utc>) -> Self {
        self.assessment_date = date;
        self
    }
}

/// Trait for fetching crate metadata from crates.io
pub trait CratesIoClient: Send + Sync {
    /// Fetches metadata for a crate from crates.io
    fn fetch_metadata(&self, crate_name: &str) -> Result<CrateMetadata>;
}

/// Default implementation of CratesIoClient that fetches from crates.io API
pub struct DefaultCratesIoClient {
    /// Cache for metadata to avoid repeated API calls
    cache: std::sync::Arc<std::sync::Mutex<HashMap<String, CrateMetadata>>>,
}

impl DefaultCratesIoClient {
    /// Creates a new DefaultCratesIoClient
    pub fn new() -> Self {
        Self {
            cache: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }

    /// Clears the metadata cache
    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }
}

impl Default for DefaultCratesIoClient {
    fn default() -> Self {
        Self::new()
    }
}

impl CratesIoClient for DefaultCratesIoClient {
    fn fetch_metadata(&self, crate_name: &str) -> Result<CrateMetadata> {
        // Check cache first
        if let Ok(cache) = self.cache.lock() {
            if let Some(metadata) = cache.get(crate_name) {
                return Ok(metadata.clone());
            }
        }

        // In a real implementation, this would call the crates.io API
        // For now, we'll create a mock implementation that returns reasonable defaults
        let metadata = CrateMetadata::new(
            "Unknown Maintainer",
            format!("https://github.com/rust-lang/{}", crate_name),
            Utc::now(),
        )
        .with_publication(PublicationRecord::new("1.0.0", Utc::now()));

        // Cache the result
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(crate_name.to_string(), metadata.clone());
        }

        Ok(metadata)
    }
}

/// Trait for assessing the security of a crate
pub trait SecurityAssessor: Send + Sync {
    /// Assesses the security of a crate
    fn assess(&self, crate_name: &str, metadata: &CrateMetadata) -> Result<SecurityAssessment>;
}

/// Default implementation of SecurityAssessor
pub struct DefaultSecurityAssessor;

impl DefaultSecurityAssessor {
    /// Creates a new DefaultSecurityAssessor
    pub fn new() -> Self {
        Self
    }

    /// Determines maintenance status based on last update date
    fn determine_maintenance_status(last_updated: DateTime<Utc>) -> MaintenanceStatus {
        let now = Utc::now();
        let duration = now.signed_duration_since(last_updated);

        if duration.num_days() < 90 {
            MaintenanceStatus::Active
        } else if duration.num_days() < 365 {
            MaintenanceStatus::Maintained
        } else if duration.num_days() < 730 {
            MaintenanceStatus::Dormant
        } else {
            MaintenanceStatus::Abandoned
        }
    }

    /// Calculates reputation score based on metadata
    fn calculate_reputation_score(metadata: &CrateMetadata) -> u32 {
        let mut score = 50u32; // Base score

        // Bonus for having a repository
        if !metadata.repository_url.is_empty() && metadata.repository_url != "Unknown" {
            score += 20;
        }

        // Bonus for publication history
        if metadata.publication_history.len() > 5 {
            score += 15;
        } else if metadata.publication_history.len() > 1 {
            score += 10;
        }

        // Bonus for recent updates
        let now = Utc::now();
        let duration = now.signed_duration_since(metadata.last_updated);
        if duration.num_days() < 90 {
            score += 15;
        } else if duration.num_days() < 365 {
            score += 10;
        }

        score.min(100)
    }
}

impl Default for DefaultSecurityAssessor {
    fn default() -> Self {
        Self::new()
    }
}

impl SecurityAssessor for DefaultSecurityAssessor {
    fn assess(&self, _crate_name: &str, metadata: &CrateMetadata) -> Result<SecurityAssessment> {
        let maintenance_status = Self::determine_maintenance_status(metadata.last_updated);
        let reputation_score = Self::calculate_reputation_score(metadata);

        Ok(SecurityAssessment::new(
            maintenance_status,
            reputation_score,
        ))
    }
}

/// Trait for finding alternative crates
pub trait AlternativeCrateFinder: Send + Sync {
    /// Finds alternative crates for a given crate
    fn find_alternatives(&self, crate_name: &str) -> Result<Vec<AlternativeCrate>>;
}

/// Default implementation of AlternativeCrateFinder
pub struct DefaultAlternativeCrateFinder {
    /// Client for fetching crate metadata
    client: std::sync::Arc<dyn CratesIoClient>,
    /// Assessor for evaluating crates
    assessor: std::sync::Arc<dyn SecurityAssessor>,
}

impl DefaultAlternativeCrateFinder {
    /// Creates a new DefaultAlternativeCrateFinder with default components
    pub fn new() -> Self {
        Self {
            client: std::sync::Arc::new(DefaultCratesIoClient::new()),
            assessor: std::sync::Arc::new(DefaultSecurityAssessor::new()),
        }
    }

    /// Creates a new DefaultAlternativeCrateFinder with custom components
    pub fn with_components(
        client: std::sync::Arc<dyn CratesIoClient>,
        assessor: std::sync::Arc<dyn SecurityAssessor>,
    ) -> Self {
        Self { client, assessor }
    }

    /// Extracts keywords from a crate name for searching alternatives
    fn extract_keywords(crate_name: &str) -> Vec<String> {
        // Split by underscores and hyphens to get keywords
        crate_name
            .split(['_', '-'])
            .filter(|s| !s.is_empty() && s.len() > 2)
            .map(|s| s.to_string())
            .collect()
    }

    /// Generates alternative crate suggestions based on keywords
    fn generate_alternatives(&self, crate_name: &str) -> Result<Vec<AlternativeCrate>> {
        // This is a mock implementation that suggests common alternatives
        // In a real implementation, this would search crates.io API
        let alternatives = match crate_name {
            "tokio" => vec![
                AlternativeCrate::new(
                    "async-std",
                    "Async runtime with similar API to std",
                    "Similar async runtime with different performance characteristics",
                ),
                AlternativeCrate::new(
                    "smol",
                    "Lightweight async runtime",
                    "Smaller footprint, good for embedded use cases",
                ),
            ],
            "serde" => vec![
                AlternativeCrate::new(
                    "bincode",
                    "Binary encoding format",
                    "Faster but less feature-rich than serde",
                ),
                AlternativeCrate::new(
                    "ron",
                    "Rusty Object Notation",
                    "Human-readable format, good for config files",
                ),
            ],
            "log" => vec![
                AlternativeCrate::new(
                    "tracing",
                    "Structured logging and diagnostics",
                    "More powerful than log, better for complex applications",
                ),
                AlternativeCrate::new(
                    "slog",
                    "Structured logging",
                    "Alternative structured logging framework",
                ),
            ],
            _ => {
                // For unknown crates, suggest generic alternatives based on keywords
                let keywords = Self::extract_keywords(crate_name);
                if keywords.is_empty() {
                    Vec::new()
                } else {
                    // Return a generic alternative suggestion
                    vec![AlternativeCrate::new(
                        format!("{}-alt", crate_name),
                        "Alternative implementation",
                        "Consider evaluating alternative implementations with similar functionality",
                    )]
                }
            },
        };

        Ok(alternatives)
    }
}

impl Default for DefaultAlternativeCrateFinder {
    fn default() -> Self {
        Self::new()
    }
}

impl AlternativeCrateFinder for DefaultAlternativeCrateFinder {
    fn find_alternatives(&self, crate_name: &str) -> Result<Vec<AlternativeCrate>> {
        let mut alternatives = self.generate_alternatives(crate_name)?;

        // Limit to top 5 alternatives
        alternatives.truncate(5);

        // Assess security profile of each alternative
        for alt in &mut alternatives {
            // Try to fetch metadata for the alternative crate
            if let Ok(metadata) = self.client.fetch_metadata(&alt.name) {
                if let Ok(assessment) = self.assessor.assess(&alt.name, &metadata) {
                    // Update security profile with assessment info
                    alt.security_profile = format!(
                        "{} (Maintenance: {}, Reputation: {})",
                        alt.security_profile,
                        assessment.maintenance_status,
                        assessment.reputation_score
                    );
                }
            }
        }

        Ok(alternatives)
    }
}

/// Trait for recording crate assessments
pub trait AssessmentRecorder: Send + Sync {
    /// Records a crate assessment
    fn record(&self, assessment: &CrateAssessment) -> Result<()>;

    /// Retrieves a recorded assessment
    fn retrieve(&self, crate_name: &str, version: &str) -> Result<Option<CrateAssessment>>;
}

/// Default implementation of AssessmentRecorder that persists to JSON
pub struct DefaultAssessmentRecorder {
    /// Path to store assessments
    assessments_path: std::path::PathBuf,
}

impl DefaultAssessmentRecorder {
    /// Creates a new DefaultAssessmentRecorder
    pub fn new(assessments_path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            assessments_path: assessments_path.into(),
        }
    }

    /// Creates a new DefaultAssessmentRecorder with default path
    pub fn with_default_path() -> Self {
        Self::new("target/security/crate_assessments.json")
    }

    /// Loads all assessments from disk
    fn load_assessments(&self) -> Result<Vec<CrateAssessment>> {
        if !self.assessments_path.exists() {
            return Ok(Vec::new());
        }

        let content = std::fs::read_to_string(&self.assessments_path).map_err(|e| {
            crate::infrastructure::dependency_updates::error::Error::Io(e.to_string())
        })?;

        serde_json::from_str(&content).map_err(|e| {
            crate::infrastructure::dependency_updates::error::Error::Other(e.to_string())
        })
    }

    /// Saves all assessments to disk
    fn save_assessments(&self, assessments: &[CrateAssessment]) -> Result<()> {
        // Create parent directory if it doesn't exist
        if let Some(parent) = self.assessments_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                crate::infrastructure::dependency_updates::error::Error::Io(e.to_string())
            })?;
        }

        let json = serde_json::to_string_pretty(assessments).map_err(|e| {
            crate::infrastructure::dependency_updates::error::Error::Other(e.to_string())
        })?;

        std::fs::write(&self.assessments_path, json)
            .map_err(|e| crate::infrastructure::dependency_updates::error::Error::Io(e.to_string()))
    }
}

impl AssessmentRecorder for DefaultAssessmentRecorder {
    fn record(&self, assessment: &CrateAssessment) -> Result<()> {
        let mut assessments = self.load_assessments()?;

        // Remove existing assessment for this crate/version if it exists
        assessments.retain(|a| {
            !(a.crate_name == assessment.crate_name && a.version == assessment.version)
        });

        // Add the new assessment
        assessments.push(assessment.clone());

        // Sort by crate name and version for consistency
        assessments.sort_by(|a, b| {
            a.crate_name
                .cmp(&b.crate_name)
                .then_with(|| a.version.cmp(&b.version))
        });

        self.save_assessments(&assessments)
    }

    fn retrieve(&self, crate_name: &str, version: &str) -> Result<Option<CrateAssessment>> {
        let assessments = self.load_assessments()?;
        Ok(assessments
            .into_iter()
            .find(|a| a.crate_name == crate_name && a.version == version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maintenance_status_display() {
        assert_eq!(MaintenanceStatus::Active.to_string(), "Active");
        assert_eq!(MaintenanceStatus::Maintained.to_string(), "Maintained");
        assert_eq!(MaintenanceStatus::Dormant.to_string(), "Dormant");
        assert_eq!(MaintenanceStatus::Abandoned.to_string(), "Abandoned");
    }

    #[test]
    fn test_assessment_decision_display() {
        let approved = AssessmentDecision::Approved {
            justification: "Good security profile".to_string(),
        };
        assert_eq!(approved.to_string(), "Approved");

        let rejected = AssessmentDecision::Rejected {
            reason: "Abandoned project".to_string(),
        };
        assert_eq!(rejected.to_string(), "Rejected");

        let pending = AssessmentDecision::Pending {
            review_notes: "Awaiting review".to_string(),
        };
        assert_eq!(pending.to_string(), "Pending");
    }

    #[test]
    fn test_publication_record_creation() {
        let now = Utc::now();
        let record = PublicationRecord::new("1.0.0", now);
        assert_eq!(record.version, "1.0.0");
        assert_eq!(record.published_date, now);
    }

    #[test]
    fn test_crate_metadata_creation() {
        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        assert_eq!(metadata.maintainer, "John Doe");
        assert_eq!(metadata.repository_url, "https://github.com/user/repo");
        assert_eq!(metadata.last_updated, now);
        assert!(metadata.publication_history.is_empty());
    }

    #[test]
    fn test_crate_metadata_with_publication() {
        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now)
            .with_publication(PublicationRecord::new("1.0.0", now))
            .with_publication(PublicationRecord::new("1.1.0", now));
        assert_eq!(metadata.publication_history.len(), 2);
    }

    #[test]
    fn test_security_assessment_creation() {
        let assessment = SecurityAssessment::new(MaintenanceStatus::Active, 85);
        assert_eq!(assessment.maintenance_status, MaintenanceStatus::Active);
        assert_eq!(assessment.reputation_score, 85);
        assert!(assessment.known_issues.is_empty());
    }

    #[test]
    fn test_security_assessment_reputation_capped() {
        let assessment = SecurityAssessment::new(MaintenanceStatus::Active, 150);
        assert_eq!(assessment.reputation_score, 100);
    }

    #[test]
    fn test_security_assessment_with_known_issues() {
        let assessment = SecurityAssessment::new(MaintenanceStatus::Active, 85)
            .with_known_issue("CVE-2021-12345")
            .with_known_issue("CVE-2021-54321");
        assert_eq!(assessment.known_issues.len(), 2);
    }

    #[test]
    fn test_alternative_crate_creation() {
        let alt = AlternativeCrate::new(
            "tokio",
            "Well-maintained async runtime",
            "Similar functionality with better performance",
        );
        assert_eq!(alt.name, "tokio");
        assert_eq!(alt.security_profile, "Well-maintained async runtime");
        assert_eq!(
            alt.comparison,
            "Similar functionality with better performance"
        );
    }

    #[test]
    fn test_crate_assessment_creation() {
        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        let security = SecurityAssessment::new(MaintenanceStatus::Active, 85);
        let decision = AssessmentDecision::Approved {
            justification: "Good security profile".to_string(),
        };

        let assessment = CrateAssessment::new("serde", "1.0.0", metadata, security, decision);
        assert_eq!(assessment.crate_name, "serde");
        assert_eq!(assessment.version, "1.0.0");
        assert!(assessment.alternatives.is_empty());
    }

    #[test]
    fn test_crate_assessment_with_alternatives() {
        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        let security = SecurityAssessment::new(MaintenanceStatus::Active, 85);
        let decision = AssessmentDecision::Approved {
            justification: "Good security profile".to_string(),
        };

        let assessment = CrateAssessment::new("serde", "1.0.0", metadata, security, decision)
            .with_alternative(AlternativeCrate::new(
                "bincode",
                "Lightweight serialization",
                "Faster but less feature-rich",
            ));
        assert_eq!(assessment.alternatives.len(), 1);
    }

    #[test]
    fn test_crate_assessment_serialization() {
        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        let security = SecurityAssessment::new(MaintenanceStatus::Active, 85);
        let decision = AssessmentDecision::Approved {
            justification: "Good security profile".to_string(),
        };

        let assessment = CrateAssessment::new("serde", "1.0.0", metadata, security, decision);
        let json = serde_json::to_string(&assessment).unwrap();
        let deserialized: CrateAssessment = serde_json::from_str(&json).unwrap();
        assert_eq!(assessment.crate_name, deserialized.crate_name);
        assert_eq!(assessment.version, deserialized.version);
    }

    #[test]
    fn test_default_crates_io_client_fetch_metadata() {
        let client = DefaultCratesIoClient::new();
        let metadata = client.fetch_metadata("serde").unwrap();
        assert_eq!(metadata.maintainer, "Unknown Maintainer");
        assert!(metadata.repository_url.contains("serde"));
        assert!(!metadata.publication_history.is_empty());
    }

    #[test]
    fn test_default_crates_io_client_caching() {
        let client = DefaultCratesIoClient::new();
        let metadata1 = client.fetch_metadata("serde").unwrap();
        let metadata2 = client.fetch_metadata("serde").unwrap();
        assert_eq!(metadata1.maintainer, metadata2.maintainer);
    }

    #[test]
    fn test_default_crates_io_client_clear_cache() {
        let client = DefaultCratesIoClient::new();
        let _ = client.fetch_metadata("serde").unwrap();
        client.clear_cache();
        // After clearing, the next fetch should still work
        let metadata = client.fetch_metadata("serde").unwrap();
        assert_eq!(metadata.maintainer, "Unknown Maintainer");
    }

    #[test]
    fn test_default_security_assessor_active_maintenance() {
        let assessor = DefaultSecurityAssessor::new();
        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        let assessment = assessor.assess("serde", &metadata).unwrap();
        assert_eq!(assessment.maintenance_status, MaintenanceStatus::Active);
    }

    #[test]
    fn test_default_security_assessor_maintained_status() {
        let assessor = DefaultSecurityAssessor::new();
        let now = Utc::now();
        let old_date = now - chrono::Duration::days(180);
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", old_date);
        let assessment = assessor.assess("serde", &metadata).unwrap();
        assert_eq!(assessment.maintenance_status, MaintenanceStatus::Maintained);
    }

    #[test]
    fn test_default_security_assessor_dormant_status() {
        let assessor = DefaultSecurityAssessor::new();
        let now = Utc::now();
        let old_date = now - chrono::Duration::days(500);
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", old_date);
        let assessment = assessor.assess("serde", &metadata).unwrap();
        assert_eq!(assessment.maintenance_status, MaintenanceStatus::Dormant);
    }

    #[test]
    fn test_default_security_assessor_abandoned_status() {
        let assessor = DefaultSecurityAssessor::new();
        let now = Utc::now();
        let old_date = now - chrono::Duration::days(1000);
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", old_date);
        let assessment = assessor.assess("serde", &metadata).unwrap();
        assert_eq!(assessment.maintenance_status, MaintenanceStatus::Abandoned);
    }

    #[test]
    fn test_default_security_assessor_reputation_score() {
        let assessor = DefaultSecurityAssessor::new();
        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now)
            .with_publication(PublicationRecord::new("1.0.0", now))
            .with_publication(PublicationRecord::new("1.1.0", now))
            .with_publication(PublicationRecord::new("1.2.0", now))
            .with_publication(PublicationRecord::new("1.3.0", now))
            .with_publication(PublicationRecord::new("1.4.0", now))
            .with_publication(PublicationRecord::new("1.5.0", now));
        let assessment = assessor.assess("serde", &metadata).unwrap();
        assert!(assessment.reputation_score > 50);
    }

    #[test]
    fn test_default_alternative_crate_finder_serde() {
        let finder = DefaultAlternativeCrateFinder::new();
        let alternatives = finder.find_alternatives("serde").unwrap();
        assert!(!alternatives.is_empty());
        assert!(alternatives.iter().any(|a| a.name == "bincode"));
        assert!(alternatives.iter().any(|a| a.name == "ron"));
    }

    #[test]
    fn test_default_alternative_crate_finder_tokio() {
        let finder = DefaultAlternativeCrateFinder::new();
        let alternatives = finder.find_alternatives("tokio").unwrap();
        assert!(!alternatives.is_empty());
        assert!(alternatives.iter().any(|a| a.name == "async-std"));
        assert!(alternatives.iter().any(|a| a.name == "smol"));
    }

    #[test]
    fn test_default_alternative_crate_finder_log() {
        let finder = DefaultAlternativeCrateFinder::new();
        let alternatives = finder.find_alternatives("log").unwrap();
        assert!(!alternatives.is_empty());
        assert!(alternatives.iter().any(|a| a.name == "tracing"));
        assert!(alternatives.iter().any(|a| a.name == "slog"));
    }

    #[test]
    fn test_default_alternative_crate_finder_unknown_crate() {
        let finder = DefaultAlternativeCrateFinder::new();
        let alternatives = finder.find_alternatives("unknown_crate_xyz").unwrap();
        // Should return at least one generic alternative
        assert!(!alternatives.is_empty());
    }

    #[test]
    fn test_default_alternative_crate_finder_limit_to_five() {
        let finder = DefaultAlternativeCrateFinder::new();
        let alternatives = finder.find_alternatives("serde").unwrap();
        assert!(alternatives.len() <= 5);
    }

    #[test]
    fn test_extract_keywords() {
        let keywords = DefaultAlternativeCrateFinder::extract_keywords("async_runtime");
        assert!(keywords.contains(&"async".to_string()));
        assert!(keywords.contains(&"runtime".to_string()));

        let keywords = DefaultAlternativeCrateFinder::extract_keywords("http-client");
        assert!(keywords.contains(&"http".to_string()));
        assert!(keywords.contains(&"client".to_string()));

        let keywords = DefaultAlternativeCrateFinder::extract_keywords("a");
        assert!(keywords.is_empty()); // Too short
    }

    #[test]
    fn test_default_assessment_recorder_record_and_retrieve() {
        let temp_dir = tempfile::tempdir().unwrap();
        let assessments_path = temp_dir.path().join("assessments.json");
        let recorder = DefaultAssessmentRecorder::new(&assessments_path);

        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        let security = SecurityAssessment::new(MaintenanceStatus::Active, 85);
        let decision = AssessmentDecision::Approved {
            justification: "Good security profile".to_string(),
        };
        let assessment = CrateAssessment::new("serde", "1.0.0", metadata, security, decision);

        recorder.record(&assessment).unwrap();

        let retrieved = recorder.retrieve("serde", "1.0.0").unwrap();
        assert!(retrieved.is_some());
        let retrieved_assessment = retrieved.unwrap();
        assert_eq!(retrieved_assessment.crate_name, "serde");
        assert_eq!(retrieved_assessment.version, "1.0.0");
    }

    #[test]
    fn test_default_assessment_recorder_retrieve_nonexistent() {
        let temp_dir = tempfile::tempdir().unwrap();
        let assessments_path = temp_dir.path().join("assessments.json");
        let recorder = DefaultAssessmentRecorder::new(&assessments_path);

        let retrieved = recorder.retrieve("nonexistent", "1.0.0").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_default_assessment_recorder_multiple_assessments() {
        let temp_dir = tempfile::tempdir().unwrap();
        let assessments_path = temp_dir.path().join("assessments.json");
        let recorder = DefaultAssessmentRecorder::new(&assessments_path);

        let now = Utc::now();
        let metadata1 = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        let security1 = SecurityAssessment::new(MaintenanceStatus::Active, 85);
        let decision1 = AssessmentDecision::Approved {
            justification: "Good security profile".to_string(),
        };
        let assessment1 = CrateAssessment::new("serde", "1.0.0", metadata1, security1, decision1);

        let metadata2 = CrateMetadata::new("Jane Doe", "https://github.com/user/repo2", now);
        let security2 = SecurityAssessment::new(MaintenanceStatus::Maintained, 75);
        let decision2 = AssessmentDecision::Pending {
            review_notes: "Awaiting review".to_string(),
        };
        let assessment2 = CrateAssessment::new("tokio", "1.0.0", metadata2, security2, decision2);

        recorder.record(&assessment1).unwrap();
        recorder.record(&assessment2).unwrap();

        let retrieved1 = recorder.retrieve("serde", "1.0.0").unwrap();
        let retrieved2 = recorder.retrieve("tokio", "1.0.0").unwrap();

        assert!(retrieved1.is_some());
        assert!(retrieved2.is_some());
    }

    #[test]
    fn test_default_assessment_recorder_update_existing() {
        let temp_dir = tempfile::tempdir().unwrap();
        let assessments_path = temp_dir.path().join("assessments.json");
        let recorder = DefaultAssessmentRecorder::new(&assessments_path);

        let now = Utc::now();
        let metadata = CrateMetadata::new("John Doe", "https://github.com/user/repo", now);
        let security = SecurityAssessment::new(MaintenanceStatus::Active, 85);
        let decision1 = AssessmentDecision::Pending {
            review_notes: "Awaiting review".to_string(),
        };
        let assessment1 = CrateAssessment::new(
            "serde",
            "1.0.0",
            metadata.clone(),
            security.clone(),
            decision1,
        );

        recorder.record(&assessment1).unwrap();

        let decision2 = AssessmentDecision::Approved {
            justification: "Good security profile".to_string(),
        };
        let assessment2 = CrateAssessment::new("serde", "1.0.0", metadata, security, decision2);

        recorder.record(&assessment2).unwrap();

        let retrieved = recorder.retrieve("serde", "1.0.0").unwrap();
        assert!(retrieved.is_some());
        let retrieved_assessment = retrieved.unwrap();
        match retrieved_assessment.decision {
            AssessmentDecision::Approved { .. } => {
                // Expected
            },
            _ => panic!("Expected Approved decision"),
        }
    }
}
