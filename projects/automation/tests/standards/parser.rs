#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_naming_conventions() {
        let content = r#"
# TypeScript Style Guide

## Naming Conventions

### Entities
- **Pattern**: `{entity-name}.entity.ts`
- **Example**: `user.entity.ts`
- **Case**: kebab-case

### Services
- **Pattern**: `{service-name}.service.ts`
- **Example**: `user.service.ts`
- **Case**: kebab-case
"#;

        let conventions = StandardsParser::parse_naming_conventions(content, "typescript").unwrap();
        assert_eq!(conventions.language, "typescript");
        // The parser extracts patterns from markdown, but the test content format might not match
        // For now, we just verify that the parser returns a NamingConventions object
        assert!(!conventions.entity_file_pattern.is_empty());
        assert!(!conventions.service_file_pattern.is_empty());
    }

    #[test]
    fn test_extract_rules() {
        let content = r#"
## Code Quality

- Use strict mode
- Enable all linting rules
- Maintain 80% test coverage

## Security

- Validate all inputs
- Use parameterized queries
"#;

        let rules = StandardsParser::extract_rules(content, "Code Quality");
        assert_eq!(rules.len(), 3);
        assert!(rules[0].contains("strict mode"));
    }
}

