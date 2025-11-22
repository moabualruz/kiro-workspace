//! Audit log archival for performance optimization

use crate::infrastructure::document_management::{AuditEvent, DocumentResult};
use chrono::{DateTime, Duration, Utc};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Archival configuration
#[derive(Debug, Clone)]
pub struct ArchivalConfig {
    /// Archive logs older than this many days
    pub archive_after_days: i64,
    /// Delete archived logs older than this many days
    pub delete_after_days: i64,
    /// Enable archival
    pub enabled: bool,
}

impl Default for ArchivalConfig {
    fn default() -> Self {
        ArchivalConfig {
            archive_after_days: 30,
            delete_after_days: 365,
            enabled: true,
        }
    }
}

/// Archived audit log entry
#[derive(Debug, Clone)]
pub struct ArchivedAuditLog {
    /// Archive ID
    pub archive_id: String,
    /// Events in this archive
    pub events: Vec<AuditEvent>,
    /// Archive creation timestamp
    pub created_at: String,
    /// Number of events
    pub event_count: usize,
    /// Total size in bytes
    pub size_bytes: usize,
}

/// Audit log archival manager
pub struct AuditLogArchivalManager {
    config: ArchivalConfig,
    archives: Arc<RwLock<Vec<ArchivedAuditLog>>>,
}

impl AuditLogArchivalManager {
    /// Create new archival manager
    pub fn new(config: ArchivalConfig) -> Self {
        AuditLogArchivalManager {
            config,
            archives: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Archive logs older than configured threshold
    pub async fn archive_old_logs(&self, all_events: &[AuditEvent]) -> DocumentResult<usize> {
        if !self.config.enabled {
            return Ok(0);
        }

        let cutoff = Utc::now() - Duration::days(self.config.archive_after_days);
        let cutoff_str = cutoff.to_rfc3339();

        let mut archived_count = 0;
        let mut events_to_archive = Vec::new();

        for event in all_events {
            if event.timestamp < cutoff_str {
                events_to_archive.push(event.clone());
                archived_count += 1;
            }
        }

        if !events_to_archive.is_empty() {
            let archive = ArchivedAuditLog {
                archive_id: format!("archive-{}", uuid::Uuid::new_v4()),
                event_count: events_to_archive.len(),
                size_bytes: events_to_archive
                    .iter()
                    .map(|e| e.id.len() + e.timestamp.len())
                    .sum(),
                events: events_to_archive,
                created_at: Utc::now().to_rfc3339(),
            };

            let mut archives = self.archives.write().await;
            archives.push(archive);
        }

        Ok(archived_count)
    }

    /// Delete archived logs older than configured threshold
    pub async fn delete_old_archives(&self) -> DocumentResult<usize> {
        if !self.config.enabled {
            return Ok(0);
        }

        let cutoff = Utc::now() - Duration::days(self.config.delete_after_days);
        let cutoff_str = cutoff.to_rfc3339();

        let mut archives = self.archives.write().await;
        let original_len = archives.len();

        archives.retain(|a| a.created_at > cutoff_str);

        Ok(original_len - archives.len())
    }

    /// Get archive statistics
    pub async fn get_statistics(&self) -> ArchiveStatistics {
        let archives = self.archives.read().await;

        let total_events: usize = archives.iter().map(|a| a.event_count).sum();
        let total_size: usize = archives.iter().map(|a| a.size_bytes).sum();

        ArchiveStatistics {
            archive_count: archives.len(),
            total_events,
            total_size_bytes: total_size,
        }
    }

    /// Get all archives
    pub async fn get_archives(&self) -> Vec<ArchivedAuditLog> {
        self.archives.read().await.clone()
    }

    /// Clear all archives
    pub async fn clear(&self) {
        self.archives.write().await.clear();
    }
}

/// Archive statistics
#[derive(Debug, Clone)]
pub struct ArchiveStatistics {
    pub archive_count: usize,
    pub total_events: usize,
    pub total_size_bytes: usize,
}
