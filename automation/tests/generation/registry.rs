#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_template() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        assert_eq!(registry.size(), 1);
    }

    #[test]
    fn test_get_template() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        let entry = registry.get("test", "1.0.0");
        assert!(entry.is_some());
        assert_eq!(entry.unwrap().name, "test");
    }

    #[test]
    fn test_get_latest() {
        let mut registry = TemplateRegistry::new();
        registry
            .register(&Template::new("test", "1.0.0", "v1", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test", "2.0.0", "v2", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test", "1.5.0", "v1.5", "greeting"))
            .unwrap();

        let latest = registry.get_latest("test");
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().version, "2.0.0");
    }

    #[test]
    fn test_find_by_type() {
        let mut registry = TemplateRegistry::new();
        registry
            .register(&Template::new("test1", "1.0.0", "v1", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test2", "1.0.0", "v2", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test3", "1.0.0", "v3", "service"))
            .unwrap();

        let greetings = registry.find_by_type("greeting");
        assert_eq!(greetings.len(), 2);
    }

    #[test]
    fn test_unregister_template() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        registry.unregister("test", "1.0.0").unwrap();
        assert_eq!(registry.size(), 0);
    }

    #[test]
    fn test_record_usage() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        registry.record_usage("test", "1.0.0").unwrap();

        let entry = registry.get("test", "1.0.0").unwrap();
        assert_eq!(entry.usage_count, 1);
    }
}

