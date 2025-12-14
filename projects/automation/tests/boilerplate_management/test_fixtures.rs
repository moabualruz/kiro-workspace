#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_test_boilerplate() {
        let boilerplate = create_test_boilerplate();
        assert_eq!(boilerplate.id, "test-boilerplate");
        assert_eq!(boilerplate.technology_stack.language, "Rust");
        assert_eq!(boilerplate.enterprise_features.len(), 2);
    }

    #[test]
    fn test_create_test_generated_project() {
        let project = create_test_generated_project();
        assert_eq!(project.root_path, "./test-project");
        assert_eq!(project.structure.directories.len(), 4);
    }

    #[test]
    fn test_create_test_boilerplates() {
        let boilerplates = create_test_boilerplates(3);
        assert_eq!(boilerplates.len(), 3);
        assert_eq!(boilerplates[0].id, "boilerplate-0");
        assert_eq!(boilerplates[1].id, "boilerplate-1");
        assert_eq!(boilerplates[2].id, "boilerplate-2");
    }
}

