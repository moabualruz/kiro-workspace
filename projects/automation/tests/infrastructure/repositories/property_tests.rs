//! Property-based tests for repository implementations
//!
//! **Feature: f9-layered-architecture, Property 3: Repository Trait Implementation**
//! **Validates: Requirements F9-2**
//!
//! These tests verify that repository implementations correctly implement the repository trait
//! and maintain data integrity across all operations.

#[cfg(test)]
mod tests {
    use workspace_tools::domain::entities::{entity::AggregateRoot, Project, Template, Workspace};
    use workspace_tools::domain::repositories::{
        ProjectRepository, TemplateRepository, WorkspaceRepository,
    };
    use workspace_tools::infrastructure::repositories::{
        ProjectRepositoryImpl, TemplateRepositoryImpl, WorkspaceRepositoryImpl,
    };

    // ============================================================================
    // Property 3: Repository Trait Implementation - Workspace Repository
    // ============================================================================

    /// Property: Round-trip persistence for workspaces
    ///
    /// For any workspace, saving it and then retrieving it should return an equivalent workspace.
    /// This tests the round-trip property: save(ws) → find(ws.id) == ws
    #[test]
    fn test_workspace_round_trip_persistence() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let workspace = Workspace::new("ws-1".to_string(), "Test Workspace".to_string())?;

        // Save the workspace
        repo.save(&workspace)?;

        // Retrieve it
        let retrieved = repo.find_by_id("ws-1")?;

        // Verify they're equivalent
        assert_eq!(retrieved.id(), workspace.id());
        Ok(())
    }

    /// Property: Save operation creates retrievable entity
    ///
    /// For any workspace, after saving, it must be retrievable by ID.
    #[test]
    fn test_workspace_save_creates_retrievable_entity() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let workspace = Workspace::new("ws-2".to_string(), "Another Workspace".to_string())?;

        repo.save(&workspace)?;

        // Should be retrievable
        assert!(repo.exists("ws-2")?);
        let found = repo.find_by_id("ws-2")?;
        assert_eq!(found.id(), workspace.id());
        Ok(())
    }

    /// Property: Delete operation removes entity
    ///
    /// For any saved workspace, after deletion, it should not be retrievable.
    #[test]
    fn test_workspace_delete_removes_entity() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let workspace = Workspace::new("ws-3".to_string(), "Workspace to Delete".to_string())?;

        repo.save(&workspace)?;
        repo.delete("ws-3")?;

        // Should not exist anymore
        assert!(!repo.exists("ws-3")?);
        assert!(repo.find_by_id("ws-3").is_err());
        Ok(())
    }

    /// Property: List returns all saved workspaces
    ///
    /// For any set of saved workspaces, list() should return all of them.
    #[test]
    fn test_workspace_list_returns_all_saved() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let ws1 = Workspace::new("ws-4".to_string(), "Workspace 1".to_string())?;
        let ws2 = Workspace::new("ws-5".to_string(), "Workspace 2".to_string())?;
        let ws3 = Workspace::new("ws-6".to_string(), "Workspace 3".to_string())?;

        repo.save(&ws1)?;
        repo.save(&ws2)?;
        repo.save(&ws3)?;

        let list = repo.list()?;
        assert_eq!(list.len(), 3);
        Ok(())
    }

    // ============================================================================
    // Property 3: Repository Trait Implementation - Project Repository
    // ============================================================================

    /// Property: Round-trip persistence for projects
    ///
    /// For any project, saving it and then retrieving it should return an equivalent project.
    #[test]
    fn test_project_round_trip_persistence() -> Result<(), Box<dyn std::error::Error>> {
        let repo = ProjectRepositoryImpl::new();
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Test Project".to_string(),
        )?;

        repo.save(&project)?;
        let retrieved = repo.find_by_id("proj-1")?;

        assert_eq!(retrieved.id(), project.id());
        Ok(())
    }

    /// Property: List by workspace returns only projects in that workspace
    ///
    /// For any set of projects in different workspaces, list_by_workspace should return
    /// only projects belonging to that workspace.
    #[test]
    fn test_project_list_by_workspace_filters_correctly() -> Result<(), Box<dyn std::error::Error>>
    {
        let repo = ProjectRepositoryImpl::new();
        let proj1 = Project::new(
            "proj-2".to_string(),
            "ws-1".to_string(),
            "Project 1".to_string(),
        )?;
        let proj2 = Project::new(
            "proj-3".to_string(),
            "ws-1".to_string(),
            "Project 2".to_string(),
        )?;
        let proj3 = Project::new(
            "proj-4".to_string(),
            "ws-2".to_string(),
            "Project 3".to_string(),
        )?;

        repo.save(&proj1)?;
        repo.save(&proj2)?;
        repo.save(&proj3)?;

        let ws1_projects = repo.list_by_workspace("ws-1")?;
        let ws2_projects = repo.list_by_workspace("ws-2")?;

        assert_eq!(ws1_projects.len(), 2);
        assert_eq!(ws2_projects.len(), 1);
        Ok(())
    }

    /// Property: Delete operation removes project
    ///
    /// For any saved project, after deletion, it should not be retrievable.
    #[test]
    fn test_project_delete_removes_entity() -> Result<(), Box<dyn std::error::Error>> {
        let repo = ProjectRepositoryImpl::new();
        let project = Project::new(
            "proj-5".to_string(),
            "ws-1".to_string(),
            "Project to Delete".to_string(),
        )?;

        repo.save(&project)?;
        repo.delete("proj-5")?;

        assert!(!repo.exists("proj-5")?);
        assert!(repo.find_by_id("proj-5").is_err());
        Ok(())
    }

    // ============================================================================
    // Property 3: Repository Trait Implementation - Template Repository
    // ============================================================================

    /// Property: Round-trip persistence for templates
    ///
    /// For any template, saving it and then retrieving it should return an equivalent template.
    #[test]
    fn test_template_round_trip_persistence() -> Result<(), Box<dyn std::error::Error>> {
        let repo = TemplateRepositoryImpl::new();
        let template = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            "Test Template".to_string(),
        )?;

        repo.save(&template)?;
        let retrieved = repo.find_by_id("tmpl-1")?;

        assert_eq!(retrieved.id(), template.id());
        Ok(())
    }

    /// Property: List by project returns only templates in that project
    ///
    /// For any set of templates in different projects, list_by_project should return
    /// only templates belonging to that project.
    #[test]
    fn test_template_list_by_project_filters_correctly() -> Result<(), Box<dyn std::error::Error>> {
        let repo = TemplateRepositoryImpl::new();
        let tmpl1 = Template::new(
            "tmpl-2".to_string(),
            "proj-1".to_string(),
            "Template 1".to_string(),
        )?;
        let tmpl2 = Template::new(
            "tmpl-3".to_string(),
            "proj-1".to_string(),
            "Template 2".to_string(),
        )?;
        let tmpl3 = Template::new(
            "tmpl-4".to_string(),
            "proj-2".to_string(),
            "Template 3".to_string(),
        )?;

        repo.save(&tmpl1)?;
        repo.save(&tmpl2)?;
        repo.save(&tmpl3)?;

        let proj1_templates = repo.list_by_project("proj-1")?;
        let proj2_templates = repo.list_by_project("proj-2")?;

        assert_eq!(proj1_templates.len(), 2);
        assert_eq!(proj2_templates.len(), 1);
        Ok(())
    }

    /// Property: Delete operation removes template
    ///
    /// For any saved template, after deletion, it should not be retrievable.
    #[test]
    fn test_template_delete_removes_entity() -> Result<(), Box<dyn std::error::Error>> {
        let repo = TemplateRepositoryImpl::new();
        let template = Template::new(
            "tmpl-5".to_string(),
            "proj-1".to_string(),
            "Template to Delete".to_string(),
        )?;

        repo.save(&template)?;
        repo.delete("tmpl-5")?;

        assert!(!repo.exists("tmpl-5")?);
        assert!(repo.find_by_id("tmpl-5").is_err());
        Ok(())
    }

    // ============================================================================
    // Cross-Repository Properties
    // ============================================================================

    /// Property: Multiple repositories maintain independent state
    ///
    /// For any two repository instances, they should maintain independent state.
    /// Saving to one should not affect the other.
    #[test]
    fn test_repositories_maintain_independent_state() -> Result<(), Box<dyn std::error::Error>> {
        let repo1 = WorkspaceRepositoryImpl::new();
        let repo2 = WorkspaceRepositoryImpl::new();

        let ws = Workspace::new("ws-7".to_string(), "Test Workspace".to_string())?;
        repo1.save(&ws)?;

        // repo2 should not have the workspace
        assert!(!repo2.exists("ws-7")?);
        assert!(repo2.find_by_id("ws-7").is_err());
        Ok(())
    }

    /// Property: Exists returns correct boolean for all states
    ///
    /// For any entity, exists() should return true after save and false after delete.
    #[test]
    fn test_exists_returns_correct_state() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let ws = Workspace::new("ws-8".to_string(), "Test Workspace".to_string())?;

        // Before save
        assert!(!repo.exists("ws-8")?);

        // After save
        repo.save(&ws)?;
        assert!(repo.exists("ws-8")?);

        // After delete
        repo.delete("ws-8")?;
        assert!(!repo.exists("ws-8")?);
        Ok(())
    }

    // ============================================================================
    // Property 3: Heap Reduction Maintains Memory Safety (F14-4)
    // ============================================================================
    //
    // **Feature: f14-memory-optimization, Property 3: Heap Reduction Maintains Memory Safety**
    // **Validates: Requirements F14-4**
    //
    // These tests verify that heap reduction optimizations (pre-allocated vectors, stack allocation)
    // maintain memory safety and produce correct results. The optimizations should not change
    // the behavior of repository operations, only improve their memory efficiency.

    /// Property: Pre-allocated list_by_workspace returns correct results
    ///
    /// For any set of projects in different workspaces, the optimized list_by_workspace
    /// (using pre-allocated Vec) should return the same results as the original implementation.
    #[test]
    fn test_heap_reduction_list_by_workspace_correctness() -> Result<(), Box<dyn std::error::Error>>
    {
        let repo = ProjectRepositoryImpl::new();

        // Create projects in multiple workspaces
        let projects = vec![
            Project::new(
                "p1".to_string(),
                "ws-1".to_string(),
                "Project 1".to_string(),
            )?,
            Project::new(
                "p2".to_string(),
                "ws-1".to_string(),
                "Project 2".to_string(),
            )?,
            Project::new(
                "p3".to_string(),
                "ws-1".to_string(),
                "Project 3".to_string(),
            )?,
            Project::new(
                "p4".to_string(),
                "ws-2".to_string(),
                "Project 4".to_string(),
            )?,
            Project::new(
                "p5".to_string(),
                "ws-2".to_string(),
                "Project 5".to_string(),
            )?,
            Project::new(
                "p6".to_string(),
                "ws-3".to_string(),
                "Project 6".to_string(),
            )?,
        ];

        // Save all projects
        for project in &projects {
            repo.save(project)?;
        }

        // Verify list_by_workspace returns correct results
        let ws1_projects = repo.list_by_workspace("ws-1")?;
        let ws2_projects = repo.list_by_workspace("ws-2")?;
        let ws3_projects = repo.list_by_workspace("ws-3")?;

        // Verify counts
        assert_eq!(ws1_projects.len(), 3, "Workspace 1 should have 3 projects");
        assert_eq!(ws2_projects.len(), 2, "Workspace 2 should have 2 projects");
        assert_eq!(ws3_projects.len(), 1, "Workspace 3 should have 1 project");

        // Verify all projects are present
        assert!(ws1_projects.iter().any(|p| p.id() == "p1"));
        assert!(ws1_projects.iter().any(|p| p.id() == "p2"));
        assert!(ws1_projects.iter().any(|p| p.id() == "p3"));
        assert!(ws2_projects.iter().any(|p| p.id() == "p4"));
        assert!(ws2_projects.iter().any(|p| p.id() == "p5"));
        assert!(ws3_projects.iter().any(|p| p.id() == "p6"));

        Ok(())
    }

    /// Property: Pre-allocated list_by_project returns correct results
    ///
    /// For any set of templates in different projects, the optimized list_by_project
    /// (using pre-allocated Vec) should return the same results as the original implementation.
    #[test]
    fn test_heap_reduction_list_by_project_correctness() -> Result<(), Box<dyn std::error::Error>> {
        let repo = TemplateRepositoryImpl::new();

        // Create templates in multiple projects
        let templates = vec![
            Template::new(
                "t1".to_string(),
                "proj-1".to_string(),
                "Template 1".to_string(),
            )?,
            Template::new(
                "t2".to_string(),
                "proj-1".to_string(),
                "Template 2".to_string(),
            )?,
            Template::new(
                "t3".to_string(),
                "proj-2".to_string(),
                "Template 3".to_string(),
            )?,
            Template::new(
                "t4".to_string(),
                "proj-2".to_string(),
                "Template 4".to_string(),
            )?,
            Template::new(
                "t5".to_string(),
                "proj-2".to_string(),
                "Template 5".to_string(),
            )?,
        ];

        // Save all templates
        for template in &templates {
            repo.save(template)?;
        }

        // Verify list_by_project returns correct results
        let proj1_templates = repo.list_by_project("proj-1")?;
        let proj2_templates = repo.list_by_project("proj-2")?;

        // Verify counts
        assert_eq!(
            proj1_templates.len(),
            2,
            "Project 1 should have 2 templates"
        );
        assert_eq!(
            proj2_templates.len(),
            3,
            "Project 2 should have 3 templates"
        );

        // Verify all templates are present
        assert!(proj1_templates.iter().any(|t| t.id() == "t1"));
        assert!(proj1_templates.iter().any(|t| t.id() == "t2"));
        assert!(proj2_templates.iter().any(|t| t.id() == "t3"));
        assert!(proj2_templates.iter().any(|t| t.id() == "t4"));
        assert!(proj2_templates.iter().any(|t| t.id() == "t5"));

        Ok(())
    }

    /// Property: Pre-allocated list returns all workspaces
    ///
    /// For any set of saved workspaces, the optimized list() (using pre-allocated Vec with capacity)
    /// should return all workspaces without loss or duplication.
    #[test]
    fn test_heap_reduction_list_correctness() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();

        // Create multiple workspaces
        let workspaces = vec![
            Workspace::new("ws-a".to_string(), "Workspace A".to_string())?,
            Workspace::new("ws-b".to_string(), "Workspace B".to_string())?,
            Workspace::new("ws-c".to_string(), "Workspace C".to_string())?,
            Workspace::new("ws-d".to_string(), "Workspace D".to_string())?,
            Workspace::new("ws-e".to_string(), "Workspace E".to_string())?,
        ];

        // Save all workspaces
        for workspace in &workspaces {
            repo.save(workspace)?;
        }

        // Verify list returns all workspaces
        let list = repo.list()?;

        // Verify count
        assert_eq!(list.len(), 5, "List should contain all 5 workspaces");

        // Verify all workspaces are present
        assert!(list.iter().any(|w| w.id() == "ws-a"));
        assert!(list.iter().any(|w| w.id() == "ws-b"));
        assert!(list.iter().any(|w| w.id() == "ws-c"));
        assert!(list.iter().any(|w| w.id() == "ws-d"));
        assert!(list.iter().any(|w| w.id() == "ws-e"));

        Ok(())
    }

    /// Property: Heap reduction preserves filtering semantics
    ///
    /// For any workspace ID, list_by_workspace should return only projects with that workspace ID.
    /// This verifies that the optimization doesn't change the filtering logic.
    #[test]
    fn test_heap_reduction_preserves_filtering() -> Result<(), Box<dyn std::error::Error>> {
        let repo = ProjectRepositoryImpl::new();

        // Create projects with specific workspace IDs
        let proj1 = Project::new(
            "p1".to_string(),
            "target-ws".to_string(),
            "Project 1".to_string(),
        )?;
        let proj2 = Project::new(
            "p2".to_string(),
            "target-ws".to_string(),
            "Project 2".to_string(),
        )?;
        let proj3 = Project::new(
            "p3".to_string(),
            "other-ws".to_string(),
            "Project 3".to_string(),
        )?;

        repo.save(&proj1)?;
        repo.save(&proj2)?;
        repo.save(&proj3)?;

        // Query for target workspace
        let results = repo.list_by_workspace("target-ws")?;

        // Verify only projects with target workspace are returned
        assert_eq!(results.len(), 2, "Should return only 2 projects");
        for project in &results {
            assert_eq!(
                project.workspace_id(),
                "target-ws",
                "All returned projects should have target workspace ID"
            );
        }

        // Verify other workspace project is not included
        assert!(!results.iter().any(|p| p.id() == "p3"));

        Ok(())
    }
}
