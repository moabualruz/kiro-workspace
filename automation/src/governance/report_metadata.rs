//! Report Metadata Management
//!
//! This module provides management of compliance report metadata including
//! timestamp, generated-by information, and immutability guarantees.

use super::compliance_reporting::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Error type for metadata operations
#[derive(Debug, Clone)]
pub enum MetadataError {
    /// Metadata is immutable
    ImmutableMetadata,
    /// Invalid metadata
    InvalidMetadata(String),
    /// Serialization error
    SerializationError(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for MetadataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MetadataError::ImmutableMetadata => write!(f, "Metadata is immutable"),
            MetadataError::InvalidMetadata(msg) => write!(f, "Invalid metadata: {}", msg),
            MetadataError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            MetadataError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for MetadataError {}

pub type MetadataResult<T> = Result<T, MetadataError>;

/// Immutable report metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImmutableReportMetadata {
    /// Report ID
    pub report_id: String,
    /// When the report was generated
    pub generated_at: DateTime<Utc>,
    /// User who generated the report
    pub generated_by: String,
    /// Standards version used
    pub standards_version: String,
    /// Report format version
    pub format_version: String,
    /// SHA256 hash of the report content
    pub content_hash: String,
    /// Metadata hash (for integrity verification)
    pub metadata_hash: String,
    /// Whether metadata is locked (immutable)
    pub is_locked: bool,
}

impl ImmutableReportMetadata {
    /// Create new report metadata
    pub fn new(
        report_id: String,
        generated_by: String,
        standards_version: String,
    ) -> Self {
        ImmutableReportMetadata {
            report_id,
            generated_at: Utc::now(),
            generated_by,
            standards_version,
            format_version: "1.0.0".to_string(),
            content_hash: String::new(),
            metadata_hash: String::new(),
            is_locked: false,
        }
    }

    /// Calculate content hash
    pub fn calculate_content_hash(&mut self, content: &str) -> MetadataResult<()> {
        if self.is_locked {
            return Err(MetadataError::ImmutableMetadata);
        }

        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        self.content_hash = format!("{:x}", hasher.finalize());

        Ok(())
    }

    /// Calculate metadata hash
    pub fn calculate_metadata_hash(&mut self) -> MetadataResult<()> {
        if self.is_locked {
            return Err(MetadataError::ImmutableMetadata);
        }

        let mut hasher = Sha256::new();
        hasher.update(self.report_id.as_bytes());
        hasher.update(self.generated_at.to_rfc3339().as_bytes());
        hasher.update(self.generated_by.as_bytes());
        hasher.update(self.standards_version.as_bytes());
        hasher.update(self.format_version.as_bytes());
        hasher.update(self.content_hash.as_bytes());

        self.metadata_hash = format!("{:x}", hasher.finalize());

        Ok(())
    }

    /// Lock metadata (make immutable)
    pub fn lock(&mut self) -> MetadataResult<()> {
        if self.content_hash.is_empty() {
            return Err(MetadataError::InvalidMetadata(
                "Content hash must be calculated before locking".to_string(),
            ));
        }

        if self.metadata_hash.is_empty() {
            return Err(MetadataError::InvalidMetadata(
                "Metadata hash must be calculated before locking".to_string(),
            ));
        }

        self.is_locked = true;
        Ok(())
    }

    /// Verify metadata integrity
    pub fn verify_integrity(&self) -> MetadataResult<bool> {
        if !self.is_locked {
            return Err(MetadataError::InvalidMetadata(
                "Metadata must be locked before verification".to_string(),
            ));
        }

        // Recalculate metadata hash and compare
        let mut hasher = Sha256::new();
        hasher.update(self.report_id.as_bytes());
        hasher.update(self.generated_at.to_rfc3339().as_bytes());
        hasher.update(self.generated_by.as_bytes());
        hasher.update(self.standards_version.as_bytes());
        hasher.update(self.format_version.as_bytes());
        hasher.update(self.content_hash.as_bytes());

        let calculated_hash = format!("{:x}", hasher.finalize());
        Ok(calculated_hash == self.metadata_hash)
    }
}

/// Report metadata manager
pub struct ReportMetadataManager;

impl ReportMetadataManager {
    /// Create new metadata for a report
    pub fn create_metadata(
        report_id: String,
        generated_by: String,
        standards_version: String,
    ) -> ImmutableReportMetadata {
        ImmutableReportMetadata::new(report_id, generated_by, standards_version)
    }

    /// Prepare metadata for a report
    pub fn prepare_metadata(
        report: &ComplianceReport,
        standards_version: String,
    ) -> MetadataResult<ImmutableReportMetadata> {
        let mut metadata = ImmutableReportMetadata::new(
            report.id.clone(),
            report.generated_by.clone(),
            standards_version,
        );

        // Calculate content hash from report
        let report_json = serde_json::to_string(report)
            .map_err(|e| MetadataError::SerializationError(e.to_string()))?;
        metadata.calculate_content_hash(&report_json)?;

        // Calculate metadata hash
        metadata.calculate_metadata_hash()?;

        // Lock metadata
        metadata.lock()?;

        Ok(metadata)
    }

    /// Verify report metadata
    pub fn verify_metadata(metadata: &ImmutableReportMetadata) -> MetadataResult<bool> {
        metadata.verify_integrity()
    }

    /// Get metadata summary
    pub fn get_summary(metadata: &ImmutableReportMetadata) -> MetadataSummary {
        MetadataSummary {
            report_id: metadata.report_id.clone(),
            generated_at: metadata.generated_at,
            generated_by: metadata.generated_by.clone(),
            standards_version: metadata.standards_version.clone(),
            is_locked: metadata.is_locked,
            content_hash: metadata.content_hash.clone(),
        }
    }
}

/// Summary of report metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataSummary {
    /// Report ID
    pub report_id: String,
    /// When the report was generated
    pub generated_at: DateTime<Utc>,
    /// User who generated the report
    pub generated_by: String,
    /// Standards version
    pub standards_version: String,
    /// Whether metadata is locked
    pub is_locked: bool,
    /// Content hash
    pub content_hash: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_immutable_metadata_creation() {
        let metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        assert_eq!(metadata.report_id, "report-001");
        assert_eq!(metadata.generated_by, "admin");
        assert_eq!(metadata.standards_version, "1.0.0");
        assert!(!metadata.is_locked);
    }

    #[test]
    fn test_calculate_content_hash() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        let result = metadata.calculate_content_hash("test content");
        assert!(result.is_ok());
        assert!(!metadata.content_hash.is_empty());
        assert_eq!(metadata.content_hash.len(), 64); // SHA256 hex is 64 chars
    }

    #[test]
    fn test_calculate_metadata_hash() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        let result = metadata.calculate_metadata_hash();

        assert!(result.is_ok());
        assert!(!metadata.metadata_hash.is_empty());
        assert_eq!(metadata.metadata_hash.len(), 64);
    }

    #[test]
    fn test_lock_metadata() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        // Should fail without hashes
        assert!(metadata.lock().is_err());

        // Calculate hashes
        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();

        // Should succeed now
        assert!(metadata.lock().is_ok());
        assert!(metadata.is_locked);
    }

    #[test]
    fn test_immutable_after_lock() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        // Should not be able to calculate hash after lock
        let result = metadata.calculate_content_hash("new content");
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_integrity_success() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        let result = metadata.verify_integrity();
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_verify_integrity_not_locked() {
        let metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        let result = metadata.verify_integrity();
        assert!(result.is_err());
    }

    #[test]
    fn test_metadata_manager_create() {
        let metadata = ReportMetadataManager::create_metadata(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        assert_eq!(metadata.report_id, "report-001");
        assert_eq!(metadata.generated_by, "admin");
    }

    #[test]
    fn test_metadata_manager_prepare() {
        let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());

        let result = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string());

        assert!(result.is_ok());
        let metadata = result.unwrap();
        assert!(metadata.is_locked);
        assert!(!metadata.content_hash.is_empty());
        assert!(!metadata.metadata_hash.is_empty());
    }

    #[test]
    fn test_metadata_manager_verify() {
        let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
        let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
            .unwrap();

        let result = ReportMetadataManager::verify_metadata(&metadata);
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_metadata_summary() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        let summary = ReportMetadataManager::get_summary(&metadata);

        assert_eq!(summary.report_id, "report-001");
        assert_eq!(summary.generated_by, "admin");
        assert!(summary.is_locked);
    }

    #[test]
    fn test_metadata_serialization() {
        let mut metadata = ImmutableReportMetadata::new(
            "report-001".to_string(),
            "admin".to_string(),
            "1.0.0".to_string(),
        );

        metadata.calculate_content_hash("test").unwrap();
        metadata.calculate_metadata_hash().unwrap();
        metadata.lock().unwrap();

        let json = serde_json::to_string(&metadata).unwrap();
        let deserialized: ImmutableReportMetadata = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.report_id, metadata.report_id);
        assert_eq!(deserialized.metadata_hash, metadata.metadata_hash);
    }
}
