#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_ordering() {
        assert!(TemplatePriority::Project > TemplatePriority::Product);
        assert!(TemplatePriority::Product > TemplatePriority::Workspace);
        assert!(TemplatePriority::Workspace > TemplatePriority::LanguageFramework);
        assert!(TemplatePriority::LanguageFramework > TemplatePriority::Default);
    }

    #[test]
    fn test_priority_from_str() {
        assert_eq!(
            TemplatePriority::from_str("project"),
            Some(TemplatePriority::Project)
        );
        assert_eq!(
            TemplatePriority::from_str("workspace"),
            Some(TemplatePriority::Workspace)
        );
        assert_eq!(TemplatePriority::from_str("invalid"), None);
    }

    #[test]
    fn test_override_marker_parsing() {
        assert_eq!(
            OverrideMarker::from_str("@override"),
            Some(OverrideMarker::Override)
        );
        assert_eq!(
            OverrideMarker::from_str("@merge"),
            Some(OverrideMarker::Merge)
        );
        assert_eq!(
            OverrideMarker::from_str("@skip"),
            Some(OverrideMarker::Skip)
        );
        assert_eq!(OverrideMarker::from_str("invalid"), None);
    }

    #[test]
    fn test_precedence_engine_creation() {
        let engine = TemplatePrecedenceEngine::new();
        assert_eq!(engine.templates_by_priority.len(), 0);
    }

    #[test]
    fn test_register_template() {
        let mut engine = TemplatePrecedenceEngine::new();
        let template = Template::new("test", "1.0.0", "content", "controller");

        let result = engine.register_template(template, TemplatePriority::Project, "test_source");

        assert!(result.is_ok());
        assert_eq!(engine.templates_by_priority.len(), 1);
    }

    #[test]
    fn test_select_template_highest_priority() {
        let mut engine = TemplatePrecedenceEngine::new();

        let default_template = Template::new("default", "1.0.0", "default content", "controller");
        let project_template = Template::new("project", "1.0.0", "project content", "controller");

        engine
            .register_template(
                default_template,
                TemplatePriority::Default,
                "default_source",
            )
            .unwrap();
        engine
            .register_template(
                project_template,
                TemplatePriority::Project,
                "project_source",
            )
            .unwrap();

        let context = TemplateContext::new();
        let selected = engine.select_template("test.ts", &context).unwrap();

        assert_eq!(selected.name, "project");
    }

    #[test]
    fn test_find_matching_templates() {
        let mut engine = TemplatePrecedenceEngine::new();

        let template1 = Template::new("template1", "1.0.0", "content1", "controller");
        let template2 = Template::new("template2", "1.0.0", "content2", "controller");

        engine
            .register_template(template1, TemplatePriority::Workspace, "source1")
            .unwrap();
        engine
            .register_template(template2, TemplatePriority::Project, "source2")
            .unwrap();

        let context = TemplateContext::new();
        let matching = engine.find_matching_templates("test.ts", &context).unwrap();

        assert_eq!(matching.len(), 2);
        // Should be sorted by priority (highest first)
        assert_eq!(matching[0].priority, TemplatePriority::Project);
        assert_eq!(matching[1].priority, TemplatePriority::Workspace);
    }

    #[test]
    fn test_resolve_conflicts_uses_highest_priority() {
        let template1 = PrioritizedTemplate::new(
            Template::new("template1", "1.0.0", "content1", "controller"),
            TemplatePriority::Workspace,
            "source1",
        );
        let template2 = PrioritizedTemplate::new(
            Template::new("template2", "1.0.0", "content2", "controller"),
            TemplatePriority::Project,
            "source2",
        );

        let engine = TemplatePrecedenceEngine::new();
        let resolved = engine
            .resolve_conflicts(vec![template1, template2])
            .unwrap();

        assert_eq!(resolved.name, "template2");
    }

    #[test]
    fn test_extract_override_marker() {
        let engine = TemplatePrecedenceEngine::new();

        let content_with_override = "@override\ntemplate content";
        let marker = engine.extract_override_marker(content_with_override);
        assert_eq!(marker, Some(OverrideMarker::Override));

        let content_with_merge = "@merge\ntemplate content";
        let marker = engine.extract_override_marker(content_with_merge);
        assert_eq!(marker, Some(OverrideMarker::Merge));

        let content_without_marker = "template content";
        let marker = engine.extract_override_marker(content_without_marker);
        assert_eq!(marker, None);
    }
}

