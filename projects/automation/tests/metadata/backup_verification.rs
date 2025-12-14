#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_verifier() {
        let verifier = BackupVerifier::default();
        assert!(verifier.config.enabled);
    }

    #[test]
    fn test_verify_backup_success() {
        let mut verifier = BackupVerifier::default();
        let result = verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "abc123".to_string(),
                100,
                100,
                1024000,
                1024000,
            )
            .unwrap();

        assert_eq!(result.status, VerificationStatus::Passed);
        assert!(result.checksum_verification.matches);
    }

    #[test]
    fn test_verify_backup_checksum_mismatch() {
        let mut verifier = BackupVerifier::default();
        let result = verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "def456".to_string(),
                100,
                100,
                1024000,
                1024000,
            )
            .unwrap();

        assert_eq!(result.status, VerificationStatus::Failed);
        assert!(!result.checksum_verification.matches);
    }

    #[test]
    fn test_verify_backup_file_count_mismatch() {
        let mut verifier = BackupVerifier::default();
        let result = verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "abc123".to_string(),
                100,
                95,
                1024000,
                1024000,
            )
            .unwrap();

        assert_eq!(result.status, VerificationStatus::PassedWithWarnings);
    }

    #[test]
    fn test_verification_statistics() {
        let mut verifier = BackupVerifier::default();
        verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "abc123".to_string(),
                100,
                100,
                1024000,
                1024000,
            )
            .unwrap();

        let stats = verifier.get_statistics();
        assert_eq!(stats.total_verifications, 1);
        assert_eq!(stats.passed, 1);
    }
}

