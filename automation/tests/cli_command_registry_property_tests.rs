/// Property-Based Tests for CLI Command Registry
///
/// Tests the Command List Completeness property:
/// For any set of registered commands, when the CLI is invoked without arguments
/// or with --help, the displayed command list SHALL include all registered commands
/// with their names, categories, and descriptions.
///
/// **Feature: complete-cli-commands, Property 1: Command List Completeness**
/// **Validates: Requirements REQ-F6-1-1.1, REQ-F6-1-1.2**
use std::prelude::v1::*;
use workspace_tools::cli::{CommandMetadata, CommandRegistry, OptionMetadata, OptionValueType};

/// Property 1: Command List Completeness
///
/// For any set of registered commands, list_all() SHALL return all registered commands
/// with their names, categories, and descriptions intact.
///
/// **Feature: complete-cli-commands, Property 1: Command List Completeness**
/// **Validates: Requirements REQ-F6-1-1.1, REQ-F6-1-1.2**
#[test]
fn property_command_list_completeness_two_commands() {
    let mut registry = CommandRegistry::new();

    let cmd1 = CommandMetadata {
        name: "build".to_string(),
        category: "Build".to_string(),
        description: "Build the project".to_string(),
        long_description: None,
        usage: "build [OPTIONS]".to_string(),
        examples: vec![],
        options: vec![],
    };

    let cmd2 = CommandMetadata {
        name: "test".to_string(),
        category: "Test".to_string(),
        description: "Run tests".to_string(),
        long_description: None,
        usage: "test [OPTIONS]".to_string(),
        examples: vec![],
        options: vec![],
    };

    registry.register(cmd1.clone()).unwrap();
    registry.register(cmd2.clone()).unwrap();

    let listed = registry.list_all();

    // Property: All registered commands appear in the list
    assert_eq!(listed.len(), 2, "Command list size mismatch");

    // Property: Each command in the list has correct metadata
    assert_eq!(listed[0].name, "build");
    assert_eq!(listed[0].category, "Build");
    assert_eq!(listed[0].description, "Build the project");
    assert_eq!(listed[0].usage, "build [OPTIONS]");

    assert_eq!(listed[1].name, "test");
    assert_eq!(listed[1].category, "Test");
    assert_eq!(listed[1].description, "Run tests");
    assert_eq!(listed[1].usage, "test [OPTIONS]");
}

/// Property 1: Command List Completeness - Five commands
///
/// For any set of registered commands, list_all() SHALL return all registered commands
/// with their names, categories, and descriptions intact.
#[test]
fn property_command_list_completeness_five_commands() {
    let mut registry = CommandRegistry::new();

    let commands = vec![
        ("build", "Build", "Build the project"),
        ("test", "Test", "Run tests"),
        ("generate", "Generate", "Generate code"),
        ("validate", "Validate", "Validate configuration"),
        ("deploy", "Deploy", "Deploy application"),
    ];

    for (name, category, description) in &commands {
        let cmd = CommandMetadata {
            name: name.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            long_description: None,
            usage: format!("{} [OPTIONS]", name),
            examples: vec![],
            options: vec![],
        };
        registry.register(cmd).unwrap();
    }

    let listed = registry.list_all();

    // Property: All registered commands appear in the list
    assert_eq!(listed.len(), 5, "Command list size mismatch");

    // Property: Commands are sorted by name
    for i in 0..listed.len() - 1 {
        assert!(listed[i].name <= listed[i + 1].name, "Commands not sorted");
    }

    // Property: Each command has correct metadata
    for (name, category, description) in &commands {
        let found = listed.iter().find(|c| &c.name == name);
        assert!(found.is_some(), "Command '{}' not found in list", name);

        let cmd = found.unwrap();
        assert_eq!(&cmd.category, category);
        assert_eq!(&cmd.description, description);
    }
}

/// Property 2: Category Filtering Completeness
///
/// For any set of registered commands, list_by_category() SHALL return all commands
/// in that category and no commands from other categories.
///
/// **Feature: complete-cli-commands, Property 1: Command List Completeness**
/// **Validates: Requirements REQ-F6-1-1.1, REQ-F6-1-1.2**
#[test]
fn property_category_filtering_completeness() {
    let mut registry = CommandRegistry::new();

    let commands = vec![
        ("build", "Build", "Build the project"),
        ("build-debug", "Build", "Build in debug mode"),
        ("test", "Test", "Run tests"),
        ("test-unit", "Test", "Run unit tests"),
        ("generate", "Generate", "Generate code"),
    ];

    for (name, category, description) in &commands {
        let cmd = CommandMetadata {
            name: name.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            long_description: None,
            usage: format!("{} [OPTIONS]", name),
            examples: vec![],
            options: vec![],
        };
        registry.register(cmd).unwrap();
    }

    // Test Build category
    let build_cmds = registry.list_by_category("Build");
    assert_eq!(build_cmds.len(), 2);
    assert!(build_cmds.iter().all(|c| c.category == "Build"));

    // Test Test category
    let test_cmds = registry.list_by_category("Test");
    assert_eq!(test_cmds.len(), 2);
    assert!(test_cmds.iter().all(|c| c.category == "Test"));

    // Test Generate category
    let gen_cmds = registry.list_by_category("Generate");
    assert_eq!(gen_cmds.len(), 1);
    assert!(gen_cmds.iter().all(|c| c.category == "Generate"));
}

/// Property 3: Command Retrieval Consistency
///
/// For any registered command, get() SHALL return the exact same metadata
/// that was registered.
#[test]
fn property_command_retrieval_consistency() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "build".to_string(),
        category: "Build".to_string(),
        description: "Build the project".to_string(),
        long_description: Some("Detailed build description".to_string()),
        usage: "build [OPTIONS]".to_string(),
        examples: vec!["build --release".to_string()],
        options: vec![],
    };

    registry.register(cmd.clone()).unwrap();

    let retrieved = registry.get("build");
    assert!(retrieved.is_some());

    let retrieved_cmd = retrieved.unwrap();
    assert_eq!(retrieved_cmd.name, cmd.name);
    assert_eq!(retrieved_cmd.category, cmd.category);
    assert_eq!(retrieved_cmd.description, cmd.description);
    assert_eq!(retrieved_cmd.long_description, cmd.long_description);
    assert_eq!(retrieved_cmd.usage, cmd.usage);
    assert_eq!(retrieved_cmd.examples, cmd.examples);
}

/// Property 4: Duplicate Registration Prevention
///
/// For any command, registering it twice SHALL fail on the second attempt.
#[test]
fn property_duplicate_registration_prevention() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "build".to_string(),
        category: "Build".to_string(),
        description: "Build the project".to_string(),
        long_description: None,
        usage: "build [OPTIONS]".to_string(),
        examples: vec![],
        options: vec![],
    };

    // First registration should succeed
    assert!(registry.register(cmd.clone()).is_ok());

    // Second registration should fail
    assert!(registry.register(cmd.clone()).is_err());

    // Registry should still contain only one command
    assert_eq!(registry.count(), 1);
}

/// Property 5: Empty Registry Behavior
///
/// For an empty registry, list_all() SHALL return an empty list.
#[test]
fn property_empty_registry_behavior() {
    let registry = CommandRegistry::new();
    let listed = registry.list_all();
    assert_eq!(listed.len(), 0);
}

/// Property 6: Single Command Completeness
///
/// For a single registered command, list_all() SHALL return exactly that command.
#[test]
fn property_single_command_completeness() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "build".to_string(),
        category: "Build".to_string(),
        description: "Build the project".to_string(),
        long_description: None,
        usage: "build [OPTIONS]".to_string(),
        examples: vec![],
        options: vec![],
    };

    registry.register(cmd.clone()).unwrap();

    let listed = registry.list_all();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, cmd.name);
    assert_eq!(listed[0].category, cmd.category);
    assert_eq!(listed[0].description, cmd.description);
}

/// Property 7: Count Accuracy
///
/// For any set of registered commands, count() SHALL equal the number of
/// unique commands registered.
#[test]
fn property_count_accuracy() {
    let mut registry = CommandRegistry::new();

    let commands = vec![
        ("build", "Build", "Build the project"),
        ("test", "Test", "Run tests"),
        ("generate", "Generate", "Generate code"),
    ];

    for (name, category, description) in &commands {
        let cmd = CommandMetadata {
            name: name.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            long_description: None,
            usage: format!("{} [OPTIONS]", name),
            examples: vec![],
            options: vec![],
        };
        registry.register(cmd).unwrap();
    }

    assert_eq!(registry.count(), commands.len());
}

/// Property 8: Sorted Output Consistency
///
/// For any set of registered commands, list_all() SHALL return commands
/// in sorted order by name.
#[test]
fn property_sorted_output_consistency() {
    let mut registry = CommandRegistry::new();

    // Register commands in non-alphabetical order
    let commands = vec![
        ("zebra", "Utility", "Zebra command"),
        ("apple", "Build", "Apple command"),
        ("mango", "Test", "Mango command"),
        ("banana", "Generate", "Banana command"),
    ];

    for (name, category, description) in &commands {
        let cmd = CommandMetadata {
            name: name.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            long_description: None,
            usage: format!("{} [OPTIONS]", name),
            examples: vec![],
            options: vec![],
        };
        registry.register(cmd).unwrap();
    }

    let listed = registry.list_all();
    let names: Vec<_> = listed.iter().map(|c| &c.name).collect();

    // Check that names are sorted
    for i in 0..names.len() - 1 {
        assert!(
            names[i] <= names[i + 1],
            "Commands not sorted: {} > {}",
            names[i],
            names[i + 1]
        );
    }

    // Verify expected order
    assert_eq!(names[0], "apple");
    assert_eq!(names[1], "banana");
    assert_eq!(names[2], "mango");
    assert_eq!(names[3], "zebra");
}
