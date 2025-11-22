#[cfg(test)]
mod tests {
    use super::*;
    use crate::boilerplate_management::{ConfigurationFile, ProjectStructure, SourceFile};

    fn create_test_project() -> GeneratedProject {
        GeneratedProject {
            root_path: "./test-project".to_string(),
            structure: ProjectStructure {
                root: "test-project".to_string(),
                directories: vec!["src".to_string()],
            },
            configuration_files: vec![],
            source_files: vec![],
            documentation_files: vec![],
            cicd_files: vec![],
            applied_standards: vec![],
            compliance_status: crate::boilerplate_management::ComplianceStatus::Compliant,
        }
    }

    #[test]
    fn test_create_enforcer() {
        let enforcer = ArchitecturalPatternEnforcer::new();
        assert_eq!(enforcer.get_patterns().len(), 0);
    }

    #[test]
    fn test_register_pattern() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();

        enforcer.register_pattern(pattern);
        assert_eq!(enforcer.get_patterns().len(), 1);
    }

    #[test]
    fn test_apply_pattern() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();
        enforcer.register_pattern(pattern);

        let mut project = create_test_project();
        enforcer.apply_pattern(&mut project, "layered").unwrap();

        assert!(project.structure.directories.contains(&"src/presentation".to_string()));
        assert!(project.structure.directories.contains(&"src/application".to_string()));
        assert!(project.structure.directories.contains(&"src/domain".to_string()));
        assert!(project.structure.directories.contains(&"src/infrastructure".to_string()));
    }

    #[test]
    fn test_apply_nonexistent_pattern() {
        let enforcer = ArchitecturalPatternEnforcer::new();
        let mut project = create_test_project();

        let result = enforcer.apply_pattern(&mut project, "nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_pattern_documentation() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();
        enforcer.register_pattern(pattern);

        let doc = enforcer
            .generate_pattern_documentation("layered")
            .unwrap();

        assert!(doc.contains("Layered Architecture"));
        assert!(doc.contains("presentation"));
        assert!(doc.contains("application"));
        assert!(doc.contains("domain"));
        assert!(doc.contains("infrastructure"));
        assert!(doc.contains("Best Practices"));
        assert!(doc.contains("Anti-patterns"));
    }

    #[test]
    fn test_validate_dependencies() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();
        enforcer.register_pattern(pattern);

        let mut project = create_test_project();
        project.source_files.push(SourceFile {
            path: "src/presentation/controller.rs".to_string(),
            content: "use crate::application::service;".to_string(),
        });

        let violations = enforcer.validate_dependencies(&project, "layered").unwrap();
        // Should not have violations for valid dependency
        assert!(violations.is_empty());
    }

    #[test]
    fn test_extract_module_path() {
        let enforcer = ArchitecturalPatternEnforcer::new();

        let path = enforcer.extract_module_path("use crate::application::service;");
        assert_eq!(path, Some("crate::application::service".to_string()));

        let path = enforcer.extract_module_path("import { Service } from './application';");
        assert_eq!(path, Some("./application".to_string()));
    }

    #[test]
    fn test_hexagonal_pattern() {
        let pattern = create_hexagonal_pattern();
        assert_eq!(pattern.id, "hexagonal");
        assert_eq!(pattern.layers.len(), 2);
        assert_eq!(pattern.constraints.len(), 1);
    }
}

