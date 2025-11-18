//! Backup and recovery system
//!
//! Provides comprehensive backup and recovery capabilities including:
//! - Full and incremental backups
//! - Retention policies
//! - Backup verification
//! - Point-in-time recovery

#![allow(dead_code)]

use crate::storage::{FileSystem, StorageError, StorageResult};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Backup identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BackupId(String);

impl BackupId {
    /// Create a new backup ID
    pub fn new() -> Self {
        BackupId(uuid::Uuid::new_v4().to_string())
    }

    /// Create backup ID from string
    pub fn from_str(s: impl Into<String>) -> Self {
        BackupId(s.into())
    }
}

impl std::str::FromStr for BackupId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(BackupId(s.to_string()))
    }
}

impl Default for BackupId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for BackupId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Backup type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BackupType {
    /// Full backup of all data
    Full,
    /// Incremental backup since last backup
    Incremental,
}

/// Backup information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    /// Backup ID
    pub id: BackupId,
    /// Backup type
    pub backup_type: BackupType,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Size in bytes
    pub size: u64,
    /// Number of files
    pub file_count: u64,
    /// Checksum for verification
    pub checksum: String,
    /// Description
    pub description: Option<String>,
}

/// Retention policy
#[derive(Debug, Clone)]
pub struct RetentionPolicy {
    /// Keep full backups for this many days
    pub full_backup_retention_days: i64,
    /// Keep incremental backups for this many days
    pub incremental_backup_retention_days: i64,
    /// Minimum number of full backups to keep
    pub min_full_backups: usize,
}

impl Default for RetentionPolicy {
    fn default() -> Self {
        RetentionPolicy {
            full_backup_retention_days: 365,
            incremental_backup_retention_days: 30,
            min_full_backups: 4,
        }
    }
}

/// Backup manager
pub struct BackupManager {
    fs: std::sync::Arc<dyn FileSystem>,
    backup_dir: PathBuf,
    retention_policy: RetentionPolicy,
    backups: std::sync::Arc<tokio::sync::Mutex<HashMap<BackupId, BackupInfo>>>,
}

impl BackupManager {
    /// Create a new backup manager
    pub fn new(
        fs: std::sync::Arc<dyn FileSystem>,
        backup_dir: PathBuf,
        retention_policy: RetentionPolicy,
    ) -> Self {
        BackupManager {
            fs,
            backup_dir,
            retention_policy,
            backups: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        }
    }

    /// Create a full backup
    pub async fn create_full_backup(&self, source_dir: &Path) -> StorageResult<BackupId> {
        let backup_id = BackupId::new();
        let backup_path = self.backup_dir.join(backup_id.to_string());

        // Create backup directory
        self.fs.create_dir(&backup_path).await?;

        // Copy all files
        let file_count = self.copy_recursive(source_dir, &backup_path).await?;

        // Calculate checksum
        let checksum = self.calculate_checksum(&backup_path).await?;

        // Get backup size
        let size = self.calculate_size(&backup_path).await?;

        // Store backup info
        let info = BackupInfo {
            id: backup_id.clone(),
            backup_type: BackupType::Full,
            created_at: Utc::now(),
            size,
            file_count,
            checksum,
            description: None,
        };

        let mut backups = self.backups.lock().await;
        backups.insert(backup_id.clone(), info);

        Ok(backup_id)
    }

    /// Create an incremental backup
    pub async fn create_incremental_backup(
        &self,
        source_dir: &Path,
        since: DateTime<Utc>,
    ) -> StorageResult<BackupId> {
        let backup_id = BackupId::new();
        let backup_path = self.backup_dir.join(backup_id.to_string());

        // Create backup directory
        self.fs.create_dir(&backup_path).await?;

        // Copy only modified files
        let file_count = self
            .copy_modified_files(source_dir, &backup_path, since)
            .await?;

        // Calculate checksum
        let checksum = self.calculate_checksum(&backup_path).await?;

        // Get backup size
        let size = self.calculate_size(&backup_path).await?;

        // Store backup info
        let info = BackupInfo {
            id: backup_id.clone(),
            backup_type: BackupType::Incremental,
            created_at: Utc::now(),
            size,
            file_count,
            checksum,
            description: None,
        };

        let mut backups = self.backups.lock().await;
        backups.insert(backup_id.clone(), info);

        Ok(backup_id)
    }

    /// List all backups
    pub async fn list_backups(&self) -> StorageResult<Vec<BackupInfo>> {
        let backups = self.backups.lock().await;
        let mut list: Vec<_> = backups.values().cloned().collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(list)
    }

    /// Restore from backup
    pub async fn restore_backup(
        &self,
        backup_id: &BackupId,
        target_dir: &Path,
    ) -> StorageResult<()> {
        let backups = self.backups.lock().await;
        let _info = backups.get(backup_id).ok_or_else(|| {
            StorageError::restore_failed(format!("Backup {} not found", backup_id))
        })?;

        let backup_path = self.backup_dir.join(backup_id.to_string());

        // Verify backup exists
        if !self.fs.exists(&backup_path).await? {
            return Err(StorageError::restore_failed(format!(
                "Backup path not found: {}",
                backup_path.display()
            )));
        }

        // Create target directory
        self.fs.create_dir(target_dir).await?;

        // Copy backup contents to target
        self.copy_recursive(&backup_path, target_dir).await?;

        Ok(())
    }

    /// Verify backup integrity
    pub async fn verify_backup(&self, backup_id: &BackupId) -> StorageResult<bool> {
        let backups = self.backups.lock().await;
        let info = backups
            .get(backup_id)
            .ok_or_else(|| StorageError::internal(format!("Backup {} not found", backup_id)))?;

        let backup_path = self.backup_dir.join(backup_id.to_string());

        // Recalculate checksum
        let current_checksum = self.calculate_checksum(&backup_path).await?;

        Ok(current_checksum == info.checksum)
    }

    /// Clean up old backups according to retention policy
    pub async fn cleanup_old_backups(&self) -> StorageResult<()> {
        let mut backups = self.backups.lock().await;
        let now = Utc::now();

        // Separate full and incremental backups
        let mut full_backups: Vec<_> = backups
            .values()
            .filter(|b| b.backup_type == BackupType::Full)
            .cloned()
            .collect();
        let mut incremental_backups: Vec<_> = backups
            .values()
            .filter(|b| b.backup_type == BackupType::Incremental)
            .cloned()
            .collect();

        // Sort by creation time (newest first)
        full_backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        incremental_backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        // Remove old full backups (keep minimum)
        for (idx, backup) in full_backups.iter().enumerate() {
            if idx >= self.retention_policy.min_full_backups {
                let age = now.signed_duration_since(backup.created_at);
                if age > Duration::days(self.retention_policy.full_backup_retention_days) {
                    let backup_path = self.backup_dir.join(backup.id.to_string());
                    self.fs.delete_dir(&backup_path).await?;
                    backups.remove(&backup.id);
                }
            }
        }

        // Remove old incremental backups
        for backup in incremental_backups.iter() {
            let age = now.signed_duration_since(backup.created_at);
            if age > Duration::days(self.retention_policy.incremental_backup_retention_days) {
                let backup_path = self.backup_dir.join(backup.id.to_string());
                self.fs.delete_dir(&backup_path).await?;
                backups.remove(&backup.id);
            }
        }

        Ok(())
    }

    // Helper methods

    async fn copy_recursive(&self, from: &Path, to: &Path) -> StorageResult<u64> {
        let mut count = 0;
        let mut stack = vec![(from.to_path_buf(), to.to_path_buf())];

        while let Some((src, dst)) = stack.pop() {
            if !self.fs.exists(&src).await? {
                continue;
            }

            let meta = self.fs.metadata(&src).await?;

            if meta.is_dir {
                self.fs.create_dir(&dst).await?;
                let entries = self.fs.list_dir(&src).await?;

                for entry in entries {
                    let file_name = entry
                        .file_name()
                        .ok_or_else(|| StorageError::internal("Invalid file name"))?;
                    let target = dst.join(file_name);
                    stack.push((entry, target));
                }
            } else {
                let content = self.fs.read(&src).await?;
                self.fs.write(&dst, &content).await?;
                count += 1;
            }
        }

        Ok(count)
    }

    async fn copy_modified_files(
        &self,
        from: &Path,
        to: &Path,
        since: DateTime<Utc>,
    ) -> StorageResult<u64> {
        let mut count = 0;
        let mut stack = vec![(from.to_path_buf(), to.to_path_buf())];

        while let Some((src, dst)) = stack.pop() {
            if !self.fs.exists(&src).await? {
                continue;
            }

            let meta = self.fs.metadata(&src).await?;

            if meta.is_dir {
                self.fs.create_dir(&dst).await?;
                let entries = self.fs.list_dir(&src).await?;

                for entry in entries {
                    let file_name = entry
                        .file_name()
                        .ok_or_else(|| StorageError::internal("Invalid file name"))?;
                    let target = dst.join(file_name);
                    stack.push((entry, target));
                }
            } else {
                let file_meta = self.fs.metadata(&src).await?;
                let modified = DateTime::<Utc>::from(
                    std::time::UNIX_EPOCH + std::time::Duration::from_secs(file_meta.modified),
                );

                if modified > since {
                    let content = self.fs.read(&src).await?;
                    self.fs.write(&dst, &content).await?;
                    count += 1;
                }
            }
        }

        Ok(count)
    }

    async fn calculate_checksum(&self, path: &Path) -> StorageResult<String> {
        use sha2::{Digest, Sha256};

        let mut hasher = Sha256::new();
        let mut stack = vec![path.to_path_buf()];

        while let Some(current) = stack.pop() {
            if !self.fs.exists(&current).await? {
                continue;
            }

            let meta = self.fs.metadata(&current).await?;

            if meta.is_dir {
                let entries = self.fs.list_dir(&current).await?;
                for entry in entries {
                    stack.push(entry);
                }
            } else {
                let content = self.fs.read(&current).await?;
                hasher.update(&content);
            }
        }

        Ok(format!("{:x}", hasher.finalize()))
    }

    async fn calculate_size(&self, path: &Path) -> StorageResult<u64> {
        let mut total = 0;
        let mut stack = vec![path.to_path_buf()];

        while let Some(current) = stack.pop() {
            if !self.fs.exists(&current).await? {
                continue;
            }

            let meta = self.fs.metadata(&current).await?;

            if meta.is_dir {
                let entries = self.fs.list_dir(&current).await?;
                for entry in entries {
                    stack.push(entry);
                }
            } else {
                total += meta.size;
            }
        }

        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::filesystem::LocalFileSystem;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_create_full_backup() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let backup_dir = temp_dir.path().join("backups");

        let fs = std::sync::Arc::new(LocalFileSystem);
        fs.create_dir(&source_dir).await.unwrap();
        fs.write(&source_dir.join("file.txt"), b"test")
            .await
            .unwrap();

        let manager = BackupManager::new(fs, backup_dir, RetentionPolicy::default());
        let backup_id = manager.create_full_backup(&source_dir).await.unwrap();

        let backups = manager.list_backups().await.unwrap();
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].id, backup_id);
        assert_eq!(backups[0].backup_type, BackupType::Full);
    }

    #[tokio::test]
    async fn test_restore_backup() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let backup_dir = temp_dir.path().join("backups");
        let restore_dir = temp_dir.path().join("restore");

        let fs = std::sync::Arc::new(LocalFileSystem);
        fs.create_dir(&source_dir).await.unwrap();
        fs.write(&source_dir.join("file.txt"), b"test content")
            .await
            .unwrap();

        let manager = BackupManager::new(fs.clone(), backup_dir, RetentionPolicy::default());
        let backup_id = manager.create_full_backup(&source_dir).await.unwrap();

        manager
            .restore_backup(&backup_id, &restore_dir)
            .await
            .unwrap();

        let restored_content = fs.read(&restore_dir.join("file.txt")).await.unwrap();
        assert_eq!(restored_content, b"test content");
    }

    #[tokio::test]
    async fn test_verify_backup() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let backup_dir = temp_dir.path().join("backups");

        let fs = std::sync::Arc::new(LocalFileSystem);
        fs.create_dir(&source_dir).await.unwrap();
        fs.write(&source_dir.join("file.txt"), b"test")
            .await
            .unwrap();

        let manager = BackupManager::new(fs, backup_dir, RetentionPolicy::default());
        let backup_id = manager.create_full_backup(&source_dir).await.unwrap();

        let is_valid = manager.verify_backup(&backup_id).await.unwrap();
        assert!(is_valid);
    }
}
