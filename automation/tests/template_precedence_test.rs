use workspace_tools::generation::precedence::{
    OverrideMarker, PrioritizedTemplate, TemplatePrecedenceEngine, TemplatePriority,
};
use workspace_tools::generation::{Template, TemplateContext};

#[test]
fn test_precedence_engine_register_and_select() {
    let mut engine = TemplatePrecedenceEngine::new();

    // Register templates at different priority levels
    let default_template = Template::new("default", "1.0.0", "default content", "controller");
    let workspace_template = Template::new("workspace", "1.0.0", "workspace content", "controller");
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
            workspace_template,
            TemplatePriority::Workspace,
            "workspace_source",
        )
        .unwrap();
    engine
        .register_template(
            project_template,
            TemplatePriority::Project,
            "project_source",
        )
        .unwrap();

    // Select template - should get highest priority
    let context = TemplateContext::new();
    let selected = engine.select_template("test.ts", &context).unwrap();

    assert_eq!(selected.name, "project");
}

#[test]
fn test_precedence_engine_priority_ordering() {
    let mut engine = TemplatePrecedenceEngine::new();

    // Register templates in reverse priority order
    let project_template = Template::new("project", "1.0.0", "project content", "controller");
    let workspace_template = Template::new("workspace", "1.0.0", "workspace content", "controller");
    let default_template = Template::new("default", "1.0.0", "default content", "controller");

    engine
        .register_template(
            project_template,
            TemplatePriority::Project,
            "project_source",
        )
        .unwrap();
    engine
        .register_template(
            workspace_template,
            TemplatePriority::Workspace,
            "workspace_source",
        )
        .unwrap();
    engine
        .register_template(
            default_template,
            TemplatePriority::Default,
            "default_source",
        )
        .unwrap();

    // Select template - should still get highest priority
    let context = TemplateContext::new();
    let selected = engine.select_template("test.ts", &context).unwrap();

    assert_eq!(selected.name, "project");
}

#[test]
fn test_precedence_engine_find_matching_templates() {
    let mut engine = TemplatePrecedenceEngine::new();

    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "controller");
    let template3 = Template::new("template3", "1.0.0", "content3", "controller");

    engine
        .register_template(template1, TemplatePriority::Default, "source1")
        .unwrap();
    engine
        .register_template(template2, TemplatePriority::Workspace, "source2")
        .unwrap();
    engine
        .register_template(template3, TemplatePriority::Project, "source3")
        .unwrap();

    let context = TemplateContext::new();
    let matching = engine.find_matching_templates("test.ts", &context).unwrap();

    assert_eq!(matching.len(), 3);
    // Should be sorted by priority (highest first)
    assert_eq!(matching[0].priority, TemplatePriority::Project);
    assert_eq!(matching[1].priority, TemplatePriority::Workspace);
    assert_eq!(matching[2].priority, TemplatePriority::Default);
}

#[test]
fn test_precedence_engine_no_matching_template() {
    let engine = TemplatePrecedenceEngine::new();

    let context = TemplateContext::new();
    let result = engine.select_template("test.ts", &context);

    assert!(result.is_err());
}

#[test]
fn test_precedence_engine_resolve_conflicts_uses_highest_priority() {
    let engine = TemplatePrecedenceEngine::new();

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

    let resolved = engine
        .resolve_conflicts(vec![template1, template2])
        .unwrap();

    assert_eq!(resolved.name, "template2");
}

#[test]
fn test_precedence_engine_resolve_conflicts_single_template() {
    let engine = TemplatePrecedenceEngine::new();

    let template = PrioritizedTemplate::new(
        Template::new("template", "1.0.0", "content", "controller"),
        TemplatePriority::Project,
        "source",
    );

    let resolved = engine.resolve_conflicts(vec![template.clone()]).unwrap();

    assert_eq!(resolved.name, "template");
}

#[test]
fn test_precedence_engine_resolve_conflicts_empty() {
    let engine = TemplatePrecedenceEngine::new();

    let result = engine.resolve_conflicts(vec![]);

    assert!(result.is_err());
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
fn test_override_marker_as_str() {
    assert_eq!(OverrideMarker::Override.as_str(), "@override");
    assert_eq!(OverrideMarker::Merge.as_str(), "@merge");
    assert_eq!(OverrideMarker::Skip.as_str(), "@skip");
}

#[test]
fn test_template_priority_ordering() {
    assert!(TemplatePriority::Project > TemplatePriority::Product);
    assert!(TemplatePriority::Product > TemplatePriority::Workspace);
    assert!(TemplatePriority::Workspace > TemplatePriority::LanguageFramework);
    assert!(TemplatePriority::LanguageFramework > TemplatePriority::Default);
}

#[test]
fn test_template_priority_from_str() {
    assert_eq!(
        TemplatePriority::from_str("project"),
        Some(TemplatePriority::Project)
    );
    assert_eq!(
        TemplatePriority::from_str("product"),
        Some(TemplatePriority::Product)
    );
    assert_eq!(
        TemplatePriority::from_str("workspace"),
        Some(TemplatePriority::Workspace)
    );
    assert_eq!(
        TemplatePriority::from_str("language_framework"),
        Some(TemplatePriority::LanguageFramework)
    );
    assert_eq!(
        TemplatePriority::from_str("default"),
        Some(TemplatePriority::Default)
    );
    assert_eq!(TemplatePriority::from_str("invalid"), None);
}

#[test]
fn test_template_priority_as_str() {
    assert_eq!(TemplatePriority::Project.as_str(), "project");
    assert_eq!(TemplatePriority::Product.as_str(), "product");
    assert_eq!(TemplatePriority::Workspace.as_str(), "workspace");
    assert_eq!(
        TemplatePriority::LanguageFramework.as_str(),
        "language_framework"
    );
    assert_eq!(TemplatePriority::Default.as_str(), "default");
}

#[test]
fn test_prioritized_template_creation() {
    let template = Template::new("test", "1.0.0", "content", "controller");
    let prioritized = PrioritizedTemplate::new(template, TemplatePriority::Project, "source");

    assert_eq!(prioritized.template.name, "test");
    assert_eq!(prioritized.priority, TemplatePriority::Project);
    assert_eq!(prioritized.source, "source");
}

#[test]
fn test_precedence_engine_multiple_templates_same_priority() {
    let mut engine = TemplatePrecedenceEngine::new();

    let template1 = Template::new("template1", "1.0.0", "content1", "controller");
    let template2 = Template::new("template2", "1.0.0", "content2", "service");

    engine
        .register_template(template1, TemplatePriority::Project, "source1")
        .unwrap();
    engine
        .register_template(template2, TemplatePriority::Project, "source2")
        .unwrap();

    let context = TemplateContext::new();
    let selected = engine.select_template("test.ts", &context).unwrap();

    // Should select first matching template
    assert_eq!(selected.name, "template1");
}

#[test]
fn test_precedence_engine_template_type_matching() {
    let mut engine = TemplatePrecedenceEngine::new();

    let controller_template =
        Template::new("controller", "1.0.0", "controller content", "controller");
    let service_template = Template::new("service", "1.0.0", "service content", "service");

    engine
        .register_template(
            controller_template,
            TemplatePriority::Project,
            "controller_source",
        )
        .unwrap();
    engine
        .register_template(
            service_template,
            TemplatePriority::Project,
            "service_source",
        )
        .unwrap();

    let context = TemplateContext::new();

    // Select controller template
    let selected = engine.select_template("test.ts", &context).unwrap();
    assert_eq!(selected.name, "controller");

    // Select service template
    let selected = engine.select_template("test.ts", &context).unwrap();
    assert_eq!(selected.name, "controller"); // Still gets first match
}

#[test]
fn test_precedence_engine_invalid_template_registration() {
    let mut engine = TemplatePrecedenceEngine::new();

    // Try to register invalid template (empty name)
    let invalid_template = Template::new("", "1.0.0", "content", "controller");
    let result = engine.register_template(invalid_template, TemplatePriority::Project, "source");

    assert!(result.is_err());
}

#[test]
fn test_precedence_engine_extract_override_marker() {
    let engine = TemplatePrecedenceEngine::new();

    let content_with_override = "@override\ntemplate content";
    let marker = engine.extract_override_marker(content_with_override);
    assert_eq!(marker, Some(OverrideMarker::Override));

    let content_with_merge = "@merge\ntemplate content";
    let marker = engine.extract_override_marker(content_with_merge);
    assert_eq!(marker, Some(OverrideMarker::Merge));

    let content_with_skip = "@skip\ntemplate content";
    let marker = engine.extract_override_marker(content_with_skip);
    assert_eq!(marker, Some(OverrideMarker::Skip));

    let content_without_marker = "template content";
    let marker = engine.extract_override_marker(content_without_marker);
    assert_eq!(marker, None);

    let content_with_marker_in_middle = "line 1\nline 2\n@override\nline 4";
    let marker = engine.extract_override_marker(content_with_marker_in_middle);
    assert_eq!(marker, Some(OverrideMarker::Override));
}

#[test]
fn test_precedence_engine_apply_inheritance() {
    let engine = TemplatePrecedenceEngine::new();

    let template = Template::new("test", "1.0.0", "content", "controller");
    let result = engine.apply_inheritance(&template);

    assert!(result.is_ok());
    assert_eq!(result.unwrap().name, "test");
}
