#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archival_reason_display() {
        let reason = ArchivalReason::Deprecated {
            replacement_project_id: Some("new-project".to_string()),
        };
        assert_eq!(reason.to_string(), "Deprecated (replaced by new-project)");

        let reason = ArchivalReason::NoLongerNeeded;
        assert_eq!(reason.to_string(), "No longer needed");

        let reason = ArchivalReason::Custom("Custom reason".to_string());
        assert_eq!(reason.to_string(), "Custom reason");
    }

    #[test]
    fn test_archival_metadata_creation() {
        let metadata = ArchivalMetadata::new(ArchivalReason::NoLongerNeeded, "admin");
        assert_eq!(metadata.archived_by, "admin");
        assert_eq!(metadata.reason, ArchivalReason::NoLongerNeeded);
        assert!(metadata.is_data_preserved());
    }

    #[test]
    fn test_archival_metadata_with_sunset() {
        let sunset = Utc::now() + chrono::Duration::days(30);
        let metadata =
            ArchivalMetadata::new(ArchivalReason::NoLongerNeeded, "admin").with_sunset_date(sunset);

        assert_eq!(metadata.sunset_date, Some(sunset));
        assert!(!metadata.is_past_sunset());
        assert!(metadata.days_until_sunset().unwrap() > 0);
    }

    #[test]
    fn test_archival_metadata_past_sunset() {
        let sunset = Utc::now() - chrono::Duration::days(1);
        let metadata =
            ArchivalMetadata::new(ArchivalReason::NoLongerNeeded, "admin").with_sunset_date(sunset);

        assert!(metadata.is_past_sunset());
        assert_eq!(metadata.days_until_sunset(), Some(0));
    }

    #[test]
    fn test_archival_metadata_related_projects() {
        let metadata = ArchivalMetadata::new(ArchivalReason::NoLongerNeeded, "admin")
            .add_related_project("project-1")
            .add_related_project("project-2");

        assert_eq!(metadata.related_projects.len(), 2);
        assert!(metadata.related_projects.contains(&"project-1".to_string()));
    }

    #[test]
    fn test_archival_validator_archival() {
        assert!(ArchivalValidator::validate_archival(true).is_ok());
        assert!(ArchivalValidator::validate_archival(false).is_err());
    }

    #[test]
    fn test_archival_validator_unarchival() {
        assert!(ArchivalValidator::validate_unarchival(true).is_ok());
        assert!(ArchivalValidator::validate_unarchival(false).is_err());
    }

    #[test]
    fn test_archival_validator_reason_deprecated() {
        let reason = ArchivalReason::Deprecated {
            replacement_project_id: Some("new-project".to_string()),
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_ok());

        let reason = ArchivalReason::Deprecated {
            replacement_project_id: None,
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_err());
    }

    #[test]
    fn test_archival_validator_reason_migrated() {
        let reason = ArchivalReason::Migrated {
            target_workspace: "new-workspace".to_string(),
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_ok());

        let reason = ArchivalReason::Migrated {
            target_workspace: "".to_string(),
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_err());
    }

    #[test]
    fn test_preservation_metadata_default() {
        let preservation = PreservationMetadata::default();
        assert!(preservation.data_preserved);
        assert!(preservation.last_preservation_check.is_some());
        assert!(!preservation.export_formats.is_empty());
    }
}

