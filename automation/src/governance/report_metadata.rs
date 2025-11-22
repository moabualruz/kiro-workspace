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
