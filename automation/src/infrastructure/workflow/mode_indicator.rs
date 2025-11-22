//! Mode Indication UI for Offline and Degraded Mode Support
//!
//! Provides CLI and dashboard indicators for displaying operational mode,
//! connectivity status, and queued operations.

use crate::infrastructure::workflow::connectivity_monitor::{
    ConnectivityStatus, OperationalMode, ServiceStatus,
};
use crate::infrastructure::workflow::operation_queue::QueueStatistics;
use serde::{Deserialize, Serialize};

/// Mode indicator for CLI display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeIndicator {
    /// Current operational mode
    pub mode: OperationalMode,
    /// Mode emoji/symbol
    pub symbol: String,
    /// Mode description
    pub description: String,
    /// Color code for terminal display
    pub color: String,
}

impl ModeIndicator {
    /// Create mode indicator from operational mode
    pub fn from_mode(mode: OperationalMode) -> Self {
        match mode {
            OperationalMode::Full => ModeIndicator {
                mode,
                symbol: "✓".to_string(),
                description: "FULL MODE - All features available".to_string(),
                color: "green".to_string(),
            },
            OperationalMode::Degraded => ModeIndicator {
                mode,
                symbol: "⚠".to_string(),
                description: "DEGRADED MODE - Limited connectivity".to_string(),
                color: "yellow".to_string(),
            },
            OperationalMode::Offline => ModeIndicator {
                mode,
                symbol: "✗".to_string(),
                description: "OFFLINE MODE - No network connectivity".to_string(),
                color: "red".to_string(),
            },
        }
    }

    /// Get CLI display string
    pub fn cli_display(&self) -> String {
        format!("{} {}", self.symbol, self.description)
    }
}

/// Service status indicator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceIndicator {
    /// Service name
    pub name: String,
    /// Service status
    pub status: ServiceStatus,
    /// Status symbol
    pub symbol: String,
    /// Status description
    pub description: String,
}

impl ServiceIndicator {
    /// Create service indicator
    pub fn new(name: String, status: ServiceStatus) -> Self {
        let (symbol, description) = match status {
            ServiceStatus::Available => ("✓".to_string(), "Available".to_string()),
            ServiceStatus::Unavailable => ("✗".to_string(), "Unavailable".to_string()),
            ServiceStatus::Unknown => ("?".to_string(), "Unknown".to_string()),
        };

        ServiceIndicator {
            name,
            status,
            symbol,
            description,
        }
    }

    /// Get CLI display string
    pub fn cli_display(&self) -> String {
        format!("{} {}: {}", self.symbol, self.name, self.description)
    }
}

/// Dashboard display for mode and status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardDisplay {
    /// Workspace name
    pub workspace_name: String,
    /// Mode indicator
    pub mode_indicator: ModeIndicator,
    /// Service indicators
    pub service_indicators: Vec<ServiceIndicator>,
    /// Queued operations count
    pub queued_operations: usize,
    /// Last sync timestamp
    pub last_sync: Option<String>,
    /// Sync status
    pub sync_status: String,
}

impl DashboardDisplay {
    /// Create dashboard display
    pub fn new(
        workspace_name: String,
        connectivity_status: &ConnectivityStatus,
        queue_stats: &QueueStatistics,
    ) -> Self {
        let mode_indicator = ModeIndicator::from_mode(connectivity_status.mode);

        let service_indicators = vec![
            ServiceIndicator::new(
                "Network".to_string(),
                if connectivity_status.network_available {
                    ServiceStatus::Available
                } else {
                    ServiceStatus::Unavailable
                },
            ),
            ServiceIndicator::new(
                "Metadata Service".to_string(),
                connectivity_status.metadata_service,
            ),
            ServiceIndicator::new("LLM Service".to_string(), connectivity_status.llm_service),
            ServiceIndicator::new(
                "Template Service".to_string(),
                connectivity_status.template_service,
            ),
        ];

        DashboardDisplay {
            workspace_name,
            mode_indicator,
            service_indicators,
            queued_operations: queue_stats.pending_count,
            last_sync: None,
            sync_status: "Ready".to_string(),
        }
    }

    /// Get CLI display string
    pub fn cli_display(&self) -> String {
        let mut output = String::new();
        output.push_str("┌─────────────────────────────────────┐\n");
        output.push_str(&format!("│ Workspace: {:<25} │\n", self.workspace_name));
        output.push_str(&format!(
            "│ Mode: {:<31} │\n",
            self.mode_indicator.cli_display()
        ));
        output.push_str(&format!("│ Status: {:<29} │\n", self.sync_status));
        output.push_str(&format!(
            "│ Queued Operations: {:<19} │\n",
            self.queued_operations
        ));

        if let Some(last_sync) = &self.last_sync {
            output.push_str(&format!("│ Last Sync: {:<26} │\n", last_sync));
        }

        output.push_str("└─────────────────────────────────────┘\n");

        // Add service status
        output.push_str("\nService Status:\n");
        for indicator in &self.service_indicators {
            output.push_str(&format!("  {}\n", indicator.cli_display()));
        }

        output
    }

    /// Get compact CLI display
    pub fn cli_display_compact(&self) -> String {
        format!(
            "{} {} | Queued: {} | Sync: {}",
            self.mode_indicator.symbol,
            self.mode_indicator.mode,
            self.queued_operations,
            self.sync_status
        )
    }

    /// Update sync status
    pub fn update_sync_status(&mut self, status: String, timestamp: String) {
        self.sync_status = status;
        self.last_sync = Some(timestamp);
    }
}

/// Queued operations display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedOperationsDisplay {
    /// Total queued operations
    pub total: usize,
    /// Pending operations
    pub pending: usize,
    /// Processing operations
    pub processing: usize,
    /// Failed operations
    pub failed: usize,
}

impl QueuedOperationsDisplay {
    /// Create from queue statistics
    pub fn from_statistics(stats: &QueueStatistics) -> Self {
        QueuedOperationsDisplay {
            total: stats.total_operations,
            pending: stats.pending_count,
            processing: stats.processing_count,
            failed: stats.failed_count,
        }
    }

    /// Get CLI display string
    pub fn cli_display(&self) -> String {
        format!(
            "Queued Operations: {} (Pending: {}, Processing: {}, Failed: {})",
            self.total, self.pending, self.processing, self.failed
        )
    }
}

/// Sync status display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatusDisplay {
    /// Is sync in progress
    pub in_progress: bool,
    /// Sync progress percentage
    pub progress: u32,
    /// Operations synced
    pub operations_synced: usize,
    /// Total operations to sync
    pub total_operations: usize,
    /// Conflicts detected
    pub conflicts: usize,
    /// Status message
    pub message: String,
}

impl SyncStatusDisplay {
    /// Create new sync status display
    pub fn new() -> Self {
        SyncStatusDisplay {
            in_progress: false,
            progress: 0,
            operations_synced: 0,
            total_operations: 0,
            conflicts: 0,
            message: "Ready".to_string(),
        }
    }

    /// Get CLI display string
    pub fn cli_display(&self) -> String {
        if self.in_progress {
            format!(
                "Syncing: {}/{} operations ({:3}%) | Conflicts: {} | {}",
                self.operations_synced,
                self.total_operations,
                self.progress,
                self.conflicts,
                self.message
            )
        } else {
            format!(
                "Sync Status: {} | Conflicts: {}",
                self.message, self.conflicts
            )
        }
    }

    /// Update progress
    pub fn update_progress(&mut self, synced: usize, total: usize, conflicts: usize) {
        self.operations_synced = synced;
        self.total_operations = total;
        self.conflicts = conflicts;
        self.progress = if total > 0 {
            ((synced as f32 / total as f32) * 100.0) as u32
        } else {
            0
        };
    }

    /// Mark sync complete
    pub fn mark_complete(&mut self, conflicts: usize) {
        self.in_progress = false;
        self.conflicts = conflicts;
        self.message = if conflicts == 0 {
            "Sync complete".to_string()
        } else {
            format!("Sync complete with {} conflicts", conflicts)
        };
    }

    /// Mark sync failed
    pub fn mark_failed(&mut self, error: String) {
        self.in_progress = false;
        self.message = format!("Sync failed: {}", error);
    }
}

impl Default for SyncStatusDisplay {
    fn default() -> Self {
        Self::new()
    }
}
