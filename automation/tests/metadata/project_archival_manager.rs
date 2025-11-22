#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (ProjectArchivalManager, String) {
        let lifecycle_manager = Arc::new(ProjectLifecycleManager::new());
        let manager = ProjectArchivalManager::new(lifecycle_manager.clone());
        let project_id = "test-project".to_string();

        // Initialize and activate project
        lifecycle_manager.initialize_project(&project_id).unwrap();
        lifecycle_manager
            .activate_project(&project_id, true, "user")
            .unwrap();

        (manager, project_id)
    }

    #[test]
    fn test_archive_project() {
        let (manager, project_id) = setup();

        let result = manager.archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin");

        assert!(result.is_ok());
        assert!(manager.is_archived(&project_id).unwrap());
    }

    #[test]
    fn test_archive_project_invalid_state() {
        let lifecycle_manager = Arc::new(ProjectLifecycleManager::new());
        let manager = ProjectArchivalManager::new(lifecycle_manager.clone());
        let project_id = "test-project";

        // Initialize but don't activate
        lifecycle_manager.initialize_project(project_id).unwrap();

        let result = manager.archive_project(project_id, ArchivalReason::NoLongerNeeded, "admin");

        assert!(result.is_err());
    }

    #[test]
    fn test_get_archival_metadata() {
        let (manager, project_id) = setup();

        manager
            .archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin")
            .unwrap();

        let metadata = manager.get_archival_metadata(&project_id).unwrap();
        assert_eq!(metadata.reason, ArchivalReason::NoLongerNeeded);
        assert_eq!(metadata.archived_by, "admin");
    }

    #[test]
    #[ignore]
    fn test_unarchive_project() {
        let (manager, project_id) = setup();

        manager
            .archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin")
            .unwrap();

        assert!(manager.is_archived(&project_id).unwrap());

        let result = manager.unarchive_project(&project_id, "admin");
        assert!(result.is_ok());
        assert!(!manager.is_archived(&project_id).unwrap());
    }

    #[test]
    fn test_add_related_project() {
        let (manager, project_id) = setup();

        manager
            .archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin")
            .unwrap();

        manager
            .add_related_project(&project_id, "related-project")
            .unwrap();

        let metadata = manager.get_archival_metadata(&project_id).unwrap();
        assert!(metadata
            .related_projects
            .contains(&"related-project".to_string()));
    }

    #[test]
    fn test_set_archival_notes() {
        let (manager, project_id) = setup();

        manager
            .archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin")
            .unwrap();

        manager
            .set_archival_notes(&project_id, "This project is no longer maintained")
            .unwrap();

        let metadata = manager.get_archival_metadata(&project_id).unwrap();
        assert_eq!(
            metadata.notes,
            Some("This project is no longer maintained".to_string())
        );
    }

    #[test]
    fn test_get_archived_projects() {
        let lifecycle_manager = Arc::new(ProjectLifecycleManager::new());
        let manager = ProjectArchivalManager::new(lifecycle_manager.clone());

        // Create and archive multiple projects
        for i in 0..3 {
            let project_id = format!("project-{}", i);
            lifecycle_manager.initialize_project(&project_id).unwrap();
            lifecycle_manager
                .activate_project(&project_id, true, "user")
                .unwrap();
            manager
                .archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin")
                .unwrap();
        }

        let archived = manager.get_archived_projects();
        assert_eq!(archived.len(), 3);
    }

    #[test]
    fn test_preservation_status() {
        let (manager, project_id) = setup();

        manager
            .archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin")
            .unwrap();

        let preserved = manager.get_preservation_status(&project_id).unwrap();
        assert!(preserved);
    }

    #[test]
    fn test_projects_approaching_sunset() {
        let (manager, project_id) = setup();

        manager
            .archive_project(&project_id, ArchivalReason::NoLongerNeeded, "admin")
            .unwrap();

        // Set sunset date to 10 days from now
        let sunset = chrono::Utc::now() + chrono::Duration::days(10);
        manager
            .update_archival_metadata(&project_id, |metadata| {
                metadata.sunset_date = Some(sunset);
            })
            .unwrap();

        let approaching = manager.get_projects_approaching_sunset(15);
        assert_eq!(approaching.len(), 1);
        assert_eq!(approaching[0].0, project_id);
    }
}

