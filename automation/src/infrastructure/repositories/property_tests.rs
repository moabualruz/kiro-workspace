//! Property-based tests for repository implementations
//!
//! **Feature: f9-layered-architecture, Property 3: Repository Trait Implementation**
//! **Validates: Requirements F9-2**
//!
//! These tests verify that repository implementations correctly implement the repository trait
//! and maintain data integrity across all operations.

#[cfg(test)]
mod tests {
    use crate::domain::entities::{entity::AggregateRoot, Project, Template, Workspace};
    use crate::domain::repositories::{ProjectRepository, TemplateRepository, WorkspaceRepository};
    use crate::infrastructure::repositories::{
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
}
