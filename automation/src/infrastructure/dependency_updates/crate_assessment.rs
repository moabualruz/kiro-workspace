//! Crate assessment and trustworthiness evaluation

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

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
        let assessment =
            SecurityAssessment::new(MaintenanceStatus::Active, 85);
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
        assert_eq!(alt.comparison, "Similar functionality with better performance");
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
}
