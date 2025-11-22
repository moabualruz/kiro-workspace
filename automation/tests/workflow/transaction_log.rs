#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_transaction_log_index() {
        let mut index = TransactionLogIndex::new();

        let entry = TransactionLogEntry {
            transaction_id: "tx-001".to_string(),
            timestamp: Utc::now(),
            project: "test-project".to_string(),
            operation_type: OperationType::Generation,
            file_path: "/tmp/tx-001.json".to_string(),
            status: TransactionStatus::Committed,
        };

        index.add_entry(entry);
        assert_eq!(index.len(), 1);
    }

    #[test]
    fn test_transaction_log_manager() -> WorkflowResult<()> {
        let temp_dir = TempDir::new().unwrap();
        let manager = TransactionLogManager::new(temp_dir.path().to_path_buf())?;

        assert_eq!(manager.get_transaction_count(), 0);
        Ok(())
    }

    #[test]
    fn test_transaction_log_statistics() {
        let stats = TransactionLogStatistics::new();
        assert_eq!(stats.total_transactions, 0);
        assert_eq!(stats.committed_transactions, 0);
    }
}

