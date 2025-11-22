#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_typescript_conventions() {
        let conventions = FallbackProvider::default_naming_conventions("typescript");
        assert_eq!(conventions.language, "typescript");
        assert_eq!(conventions.entity_file_pattern, "{name}.entity.ts");
        assert_eq!(conventions.variable_case, "camelCase");
    }

    #[test]
    fn test_default_python_conventions() {
        let conventions = FallbackProvider::default_naming_conventions("python");
        assert_eq!(conventions.language, "python");
        assert_eq!(conventions.entity_file_pattern, "{name}_entity.py");
        assert_eq!(conventions.variable_case, "snake_case");
    }

    #[test]
    fn test_default_folder_structures() {
        let structures = FallbackProvider::default_folder_structures("typescript", None);
        assert_eq!(structures.language, "typescript");
        assert_eq!(structures.entity_folder, "src/entities");
    }

    #[test]
    fn test_default_coding_standards() {
        let standards = FallbackProvider::default_coding_standards("typescript");
        assert_eq!(standards.language, "typescript");
        assert!(!standards.quality_rules.is_empty());
        assert!(!standards.security_rules.is_empty());
    }
}

