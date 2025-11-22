#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_config_defaults() {
        let config = ExportConfig::default();
        assert!(config.include_audit_trail);
        assert!(config.include_metadata);
        assert!(config.include_templates);
        assert!(config.include_boilerplates);
        assert!(config.include_steering_rules);
        assert!(config.include_governance_rules);
        assert_eq!(config.compression_level, 6);
    }

    #[test]
    fn test_import_config_defaults() {
        let config = ImportConfig::default();
        assert_eq!(config.merge_strategy, MergeStrategy::Merge);
        assert!(config.validate_before_import);
        assert!(config.create_backup);
    }

    #[test]
    fn test_merge_strategy_equality() {
        assert_eq!(MergeStrategy::Replace, MergeStrategy::Replace);
        assert_ne!(MergeStrategy::Replace, MergeStrategy::Merge);
    }

    #[test]
    fn test_conflict_type_equality() {
        assert_eq!(ConflictType::Template, ConflictType::Template);
        assert_ne!(ConflictType::Template, ConflictType::Project);
    }

    #[test]
    fn test_export_manifest_creation() {
        let manifest = ExportManifest {
            format_version: "1.0.0".to_string(),
            workspace_version: "1.0.0".to_string(),
            autohelper_version: "1.0.0".to_string(),
            workspace_identity: WorkspaceIdentity {
                name: "test".to_string(),
                workspace_type: "personal".to_string(),
                organization: None,
                community: None,
            },
            export_timestamp: chrono::Utc::now().to_rfc3339(),
            archive_checksum: String::new(),
            contents: ExportContents {
                templates_count: 0,
                boilerplates_count: 0,
                steering_rules_count: 0,
                governance_rules_count: 0,
                projects_count: 0,
                include_audit_trail: true,
                include_metadata: true,
            },
            file_checksums: HashMap::new(),
        };

        assert_eq!(manifest.format_version, "1.0.0");
        assert_eq!(manifest.workspace_identity.name, "test");
    }

    #[test]
    fn test_import_report_creation() {
        let report = ImportReport {
            success: true,
            items_imported: 10,
            conflicts_resolved: 2,
            errors: Vec::new(),
            warnings: vec!["Warning 1".to_string()],
        };

        assert!(report.success);
        assert_eq!(report.items_imported, 10);
        assert_eq!(report.conflicts_resolved, 2);
        assert_eq!(report.warnings.len(), 1);
    }

    #[test]
    fn test_merge_report_creation() {
        let report = MergeReport {
            total_conflicts: 5,
            resolved_conflicts: 3,
            unresolved_conflicts: Vec::new(),
            merge_summary: "Test merge".to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        assert_eq!(report.total_conflicts, 5);
        assert_eq!(report.resolved_conflicts, 3);
    }
}

