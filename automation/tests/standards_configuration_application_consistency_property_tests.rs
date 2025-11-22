use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use workspace_tools::standards::validation_config_manager::{
    LanguageStandards, SeverityLevel, StandardRule, StandardsConfig, StandardsConfigurationManager,
};

/// Property 10: Standards Configuration Application Consistency
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_single_update() {
    let manager = Arc::new(StandardsConfigurationManager::new());

    // Load initial configuration
    let initial_json = r#"{
        "version": "1.0.0",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "ts-naming-v1",
                        "name": "Naming Convention V1",
                        "description": "Check naming conventions",
                        "pattern": "^[a-z]",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(initial_json).is_ok());
    let initial_version = manager.get_version();

    // Verify initial configuration is applied
    let config1 = manager.get_config().unwrap();
    assert_eq!(config1.standards["typescript"].rules[0].id, "ts-naming-v1");

    // Update configuration
    let updated_json = r#"{
        "version": "1.0.1",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "ts-naming-v2",
                        "name": "Naming Convention V2",
                        "description": "Check naming conventions",
                        "pattern": "^[a-z]",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(updated_json).is_ok());
    let updated_version = manager.get_version();

    // Verify version changed
    assert_ne!(initial_version, updated_version);

    // Verify new configuration is applied immediately
    let config2 = manager.get_config().unwrap();
    assert_eq!(config2.standards["typescript"].rules[0].id, "ts-naming-v2");
    assert_eq!(config2.version, "1.0.1");
}

/// Property 10: Standards Configuration Application Consistency (Multiple updates)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_multiple_updates() {
    let manager = Arc::new(StandardsConfigurationManager::new());

    // Perform multiple configuration updates
    for i in 0..5 {
        let json = format!(
            r#"{{
            "version": "1.0.{}",
            "standards": {{
                "typescript": {{
                    "enabled": true,
                    "rules": [
                        {{
                            "id": "ts-rule-{}",
                            "name": "Rule {}",
                            "description": "Test rule",
                            "pattern": ".*",
                            "severity": "warning",
                            "enabled": true,
                            "parameters": {{}}
                        }}
                    ]
                }}
            }},
            "severity_levels": {{}},
            "critical_rules": []
        }}"#,
            i, i, i
        );

        assert!(manager.load_from_json(&json).is_ok());

        // Verify each update is immediately applied
        let config = manager.get_config().unwrap();
        assert_eq!(
            config.standards["typescript"].rules[0].id,
            format!("ts-rule-{}", i)
        );
        assert_eq!(config.version, format!("1.0.{}", i));
    }
}

/// Property 10: Standards Configuration Application Consistency (Version tracking)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_version_tracking() {
    let manager = StandardsConfigurationManager::new();

    // Initial version should be 0
    let initial_version = manager.get_version();
    assert_eq!(initial_version, 0);

    // Load configuration - version should increment
    let json1 = r#"{
        "version": "1.0.0",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": []
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json1).is_ok());
    let version_after_first_load = manager.get_version();
    assert_eq!(version_after_first_load, 1);

    // Update configuration - version should increment again
    let json2 = r#"{
        "version": "1.0.1",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": []
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json2).is_ok());
    let version_after_second_load = manager.get_version();
    assert_eq!(version_after_second_load, 2);

    // Verify version increments monotonically
    assert!(version_after_second_load > version_after_first_load);
}

/// Property 10: Standards Configuration Application Consistency (Cache invalidation)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_cache_invalidation() {
    let manager = StandardsConfigurationManager::new();

    // Load initial configuration
    let json1 = r#"{
        "version": "1.0.0",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "rule-1",
                        "name": "Rule 1",
                        "description": "Test",
                        "pattern": ".*",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json1).is_ok());
    let version1 = manager.get_version();

    // Get configuration and cache it
    let config1 = manager.get_config().unwrap();
    assert_eq!(config1.standards["typescript"].rules[0].id, "rule-1");

    // Check if configuration has been updated (should be false)
    assert!(!manager.has_been_updated_since(version1));

    // Update configuration
    let json2 = r#"{
        "version": "1.0.1",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "rule-2",
                        "name": "Rule 2",
                        "description": "Test",
                        "pattern": ".*",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json2).is_ok());
    let version2 = manager.get_version();

    // Check if configuration has been updated (should be true)
    assert!(manager.has_been_updated_since(version1));
    assert!(!manager.has_been_updated_since(version2));

    // Get new configuration
    let config2 = manager.get_config().unwrap();
    assert_eq!(config2.standards["typescript"].rules[0].id, "rule-2");
}

/// Property 10: Standards Configuration Application Consistency (No restart required)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_no_restart_required() {
    let manager = Arc::new(StandardsConfigurationManager::new());

    // Load initial configuration
    let json1 = r#"{
        "version": "1.0.0",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "rule-1",
                        "name": "Rule 1",
                        "description": "Test",
                        "pattern": ".*",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json1).is_ok());

    // Thread 1: Read configuration before update
    let manager_clone1 = Arc::clone(&manager);
    let handle1 = thread::spawn(move || {
        let config = manager_clone1.get_config().unwrap();
        assert_eq!(config.standards["typescript"].rules[0].id, "rule-1");
    });

    // Wait for first thread to complete
    handle1.join().unwrap();

    // Update configuration
    let json2 = r#"{
        "version": "1.0.1",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "rule-2",
                        "name": "Rule 2",
                        "description": "Test",
                        "pattern": ".*",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json2).is_ok());

    // Thread 2: Read updated configuration (no restart needed)
    let manager_clone2 = Arc::clone(&manager);
    let handle2 = thread::spawn(move || {
        let config = manager_clone2.get_config().unwrap();
        assert_eq!(config.standards["typescript"].rules[0].id, "rule-2");
    });

    // Wait for second thread
    handle2.join().unwrap();
}

/// Property 10: Standards Configuration Application Consistency (Update via update_config)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_update_config_method() {
    let manager = StandardsConfigurationManager::new();

    // Create initial configuration
    let mut standards = HashMap::new();
    let mut rules = vec![];

    rules.push(StandardRule {
        id: "rule-1".to_string(),
        name: "Rule 1".to_string(),
        description: "Test".to_string(),
        pattern: ".*".to_string(),
        severity: SeverityLevel::Warning,
        enabled: true,
        parameters: HashMap::new(),
    });

    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules,
            enabled: true,
        },
    );

    let config1 = StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Load initial configuration
    assert!(manager.update_config(config1).is_ok());
    let version1 = manager.get_version();

    // Verify initial configuration
    let loaded_config1 = manager.get_config().unwrap();
    assert_eq!(loaded_config1.standards["typescript"].rules[0].id, "rule-1");

    // Create updated configuration
    let mut standards2 = HashMap::new();
    let mut rules2 = vec![];

    rules2.push(StandardRule {
        id: "rule-2".to_string(),
        name: "Rule 2".to_string(),
        description: "Test".to_string(),
        pattern: ".*".to_string(),
        severity: SeverityLevel::Error,
        enabled: true,
        parameters: HashMap::new(),
    });

    standards2.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules: rules2,
            enabled: true,
        },
    );

    let config2 = StandardsConfig {
        version: "1.0.1".to_string(),
        standards: standards2,
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Update configuration
    assert!(manager.update_config(config2).is_ok());
    let version2 = manager.get_version();

    // Verify version changed
    assert_ne!(version1, version2);

    // Verify new configuration is applied
    let loaded_config2 = manager.get_config().unwrap();
    assert_eq!(loaded_config2.standards["typescript"].rules[0].id, "rule-2");
    assert_eq!(loaded_config2.version, "1.0.1");
}

/// Property 10: Standards Configuration Application Consistency (Concurrent access)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_concurrent_access() {
    let manager = Arc::new(StandardsConfigurationManager::new());

    // Load initial configuration
    let json1 = r#"{
        "version": "1.0.0",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "rule-1",
                        "name": "Rule 1",
                        "description": "Test",
                        "pattern": ".*",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json1).is_ok());

    // Spawn multiple reader threads
    let mut handles = vec![];

    for _ in 0..5 {
        let manager_clone = Arc::clone(&manager);
        let handle = thread::spawn(move || {
            // Each thread reads the configuration multiple times
            for _ in 0..10 {
                let config = manager_clone.get_config().unwrap();
                // Verify configuration is consistent
                assert!(!config.standards.is_empty());
                assert!(config.standards.contains_key("typescript"));
            }
        });
        handles.push(handle);
    }

    // Update configuration while readers are active
    thread::sleep(std::time::Duration::from_millis(10));

    let json2 = r#"{
        "version": "1.0.1",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "rule-2",
                        "name": "Rule 2",
                        "description": "Test",
                        "pattern": ".*",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json2).is_ok());

    // Wait for all reader threads to complete
    for handle in handles {
        handle.join().unwrap();
    }

    // Verify final configuration
    let final_config = manager.get_config().unwrap();
    assert_eq!(final_config.version, "1.0.1");
}

/// Property 10: Standards Configuration Application Consistency (Invalid update rejection)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_invalid_update_rejection() {
    let manager = StandardsConfigurationManager::new();

    // Load valid initial configuration
    let json1 = r#"{
        "version": "1.0.0",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "rule-1",
                        "name": "Rule 1",
                        "description": "Test",
                        "pattern": ".*",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    assert!(manager.load_from_json(json1).is_ok());
    let version_after_valid = manager.get_version();

    // Try to load invalid configuration (empty version)
    let json2 = r#"{
        "version": "",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": []
            }
        },
        "severity_levels": {},
        "critical_rules": []
    }"#;

    // Invalid configuration should be rejected
    assert!(manager.load_from_json(json2).is_err());

    // Version should not have changed
    let version_after_invalid = manager.get_version();
    assert_eq!(version_after_valid, version_after_invalid);

    // Original configuration should still be in place
    let config = manager.get_config().unwrap();
    assert_eq!(config.version, "1.0.0");
    assert_eq!(config.standards["typescript"].rules[0].id, "rule-1");
}

/// Property 10: Standards Configuration Application Consistency (YAML format update)
/// For any standards configuration update, all subsequent code generation operations SHALL apply
/// the new standards consistently without requiring system restart.
/// **Feature: standards-validation, Property 10: Standards Configuration Application Consistency**
/// **Validates: Requirements F4-1-1.3**
#[test]
fn test_configuration_application_consistency_yaml_format_update() {
    let manager = StandardsConfigurationManager::new();

    // Load initial configuration from YAML
    let yaml1 = r#"
version: 1.0.0
standards:
  typescript:
    enabled: true
    rules:
      - id: rule-1
        name: Rule 1
        description: Test
        pattern: .*
        severity: warning
        enabled: true
        parameters: {}
severity_levels: {}
critical_rules: []
"#;

    assert!(manager.load_from_yaml(yaml1).is_ok());
    let version1 = manager.get_version();

    // Verify initial configuration
    let config1 = manager.get_config().unwrap();
    assert_eq!(config1.standards["typescript"].rules[0].id, "rule-1");

    // Update configuration from YAML
    let yaml2 = r#"
version: 1.0.1
standards:
  typescript:
    enabled: true
    rules:
      - id: rule-2
        name: Rule 2
        description: Test
        pattern: .*
        severity: error
        enabled: true
        parameters: {}
severity_levels: {}
critical_rules: []
"#;

    assert!(manager.load_from_yaml(yaml2).is_ok());
    let version2 = manager.get_version();

    // Verify version changed
    assert_ne!(version1, version2);

    // Verify new configuration is applied
    let config2 = manager.get_config().unwrap();
    assert_eq!(config2.standards["typescript"].rules[0].id, "rule-2");
    assert_eq!(config2.version, "1.0.1");
}
