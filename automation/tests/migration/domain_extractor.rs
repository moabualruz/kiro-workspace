#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_typescript_property() {
        let line = "name: string;";
        let field = DomainModelExtractor::parse_typescript_property(line);
        assert!(field.is_some());
        let field = field.unwrap();
        assert_eq!(field.name, "name");
        assert_eq!(field.field_type, "string");
    }

    #[test]
    fn test_find_class_definition() {
        let content = "class User { }";
        let class_name = DomainModelExtractor::find_class_definition(content);
        assert_eq!(class_name, Some("User"));
    }
}

