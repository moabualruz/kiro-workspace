#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_format_display() {
        assert_eq!(StandardExportFormat::Yaml.to_string(), "yaml");
        assert_eq!(StandardExportFormat::Json.to_string(), "json");
    }

    #[tokio::test]
    async fn test_export_standard_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec!["test".to_string()],
            documentation_url: None,
        };

        let result = engine
            .export_standard(&standard, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("id: test-standard"));
        assert!(yaml.contains("name: Test Standard"));
    }

    #[tokio::test]
    async fn test_export_standard_json() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec!["test".to_string()],
            documentation_url: None,
        };

        let result = engine
            .export_standard(&standard, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(json_obj["id"], "test-standard");
        assert_eq!(json_obj["name"], "Test Standard");
    }

    #[tokio::test]
    async fn test_export_standard_with_metadata_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec!["test".to_string()],
            documentation_url: Some("https://example.com".to_string()),
        };

        let result = engine
            .export_standard_with_metadata(&standard, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("metadata:"));
        assert!(yaml.contains("version: 1.0.0"));
        assert!(yaml.contains("author: Test Author"));
        assert!(yaml.contains("license: MIT"));
        assert!(yaml.contains("exported_at:"));
        assert!(yaml.contains("documentation_url: https://example.com"));
    }

    #[tokio::test]
    async fn test_export_standard_with_metadata_json() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "2.0.0".to_string(),
            author: "Security Team".to_string(),
            license: "Apache-2.0".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let result = engine
            .export_standard_with_metadata(&standard, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        
        // Check metadata is present
        assert!(json_obj.get("metadata").is_some());
        let metadata = json_obj.get("metadata").unwrap();
        assert_eq!(metadata["version"], "2.0.0");
        assert_eq!(metadata["author"], "Security Team");
        assert_eq!(metadata["license"], "Apache-2.0");
        assert!(metadata.get("exported_at").is_some());
        
        // Check standard is present
        assert!(json_obj.get("standard").is_some());
        let standard_obj = json_obj.get("standard").unwrap();
        assert_eq!(standard_obj["id"], "test-standard");
    }

    #[tokio::test]
    async fn test_export_profile_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "test-profile".to_string(),
            name: "Test Profile".to_string(),
            description: "A test profile".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile(&profile, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("id: test-profile"));
        assert!(yaml.contains("name: Test Profile"));
    }

    #[tokio::test]
    async fn test_export_profile_json() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "test-profile".to_string(),
            name: "Test Profile".to_string(),
            description: "A test profile".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile(&profile, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(json_obj["id"], "test-profile");
        assert_eq!(json_obj["name"], "Test Profile");
    }

    #[tokio::test]
    async fn test_export_profile_with_metadata_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "typescript-strict".to_string(),
            name: "TypeScript Strict Profile".to_string(),
            description: "Strict standards for TypeScript".to_string(),
            technology_stack: vec!["TypeScript".to_string(), "Node.js".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile_with_metadata(&profile, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("metadata:"));
        assert!(yaml.contains("description: Strict standards for TypeScript"));
        assert!(yaml.contains("exported_at:"));
    }

    #[tokio::test]
    async fn test_export_profile_with_metadata_json() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "python-strict".to_string(),
            name: "Python Strict Profile".to_string(),
            description: "Strict standards for Python".to_string(),
            technology_stack: vec!["Python".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile_with_metadata(&profile, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        
        // Check metadata is present
        assert!(json_obj.get("metadata").is_some());
        let metadata = json_obj.get("metadata").unwrap();
        assert_eq!(metadata["description"], "Strict standards for Python");
        assert!(metadata.get("exported_at").is_some());
        
        // Check profile is present
        assert!(json_obj.get("profile").is_some());
        let profile_obj = json_obj.get("profile").unwrap();
        assert_eq!(profile_obj["id"], "python-strict");
    }

    #[tokio::test]
    async fn test_export_standard_with_documentation_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "doc-test".to_string(),
            name: "Documentation Test".to_string(),
            description: "Testing documentation export".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Class Naming".to_string(),
                description: "Classes should use PascalCase".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: true,
                fix_template: Some("pascalCase".to_string()),
                examples: vec![RuleExample {
                    valid: "MyClass".to_string(),
                    invalid: "myClass".to_string(),
                    explanation: "Must start with uppercase".to_string(),
                }],
            }],
            tags: vec![],
            documentation_url: Some("https://example.com/docs".to_string()),
        };

        let result = engine
            .export_standard_with_documentation(&standard, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("documentation:"));
        assert!(yaml.contains("url: https://example.com/docs"));
        assert!(yaml.contains("examples:"));
        assert!(yaml.contains("rule_id: rule-1"));
        assert!(yaml.contains("valid_example: MyClass"));
        assert!(yaml.contains("invalid_example: myClass"));
    }

    #[tokio::test]
    async fn test_export_standard_with_documentation_json() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "doc-test-json".to_string(),
            name: "Documentation Test JSON".to_string(),
            description: "Testing documentation export in JSON".to_string(),
            category: StandardCategory::Security,
            version: "1.0.0".to_string(),
            author: "Security Team".to_string(),
            license: "MIT".to_string(),
            rules: vec![
                StandardRuleDefinition {
                    id: "sec-rule-1".to_string(),
                    name: "No Hardcoded Secrets".to_string(),
                    description: "Secrets should not be hardcoded".to_string(),
                    pattern: "password|secret".to_string(),
                    severity: Severity::Critical,
                    auto_fixable: false,
                    fix_template: None,
                    examples: vec![
                        RuleExample {
                            valid: "const key = process.env.API_KEY;".to_string(),
                            invalid: "const key = 'secret123';".to_string(),
                            explanation: "Use environment variables".to_string(),
                        },
                    ],
                },
            ],
            tags: vec!["security".to_string()],
            documentation_url: Some("https://security.example.com".to_string()),
        };

        let result = engine
            .export_standard_with_documentation(&standard, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

        // Check documentation is present
        assert!(json_obj.get("documentation").is_some());
        let doc = json_obj.get("documentation").unwrap();
        assert_eq!(doc["url"], "https://security.example.com");

        // Check examples are present
        assert!(doc.get("examples").is_some());
        let examples = doc.get("examples").unwrap();
        assert!(examples.is_array());
        assert!(examples.as_array().unwrap().len() > 0);

        let first_example = &examples[0];
        assert_eq!(first_example["rule_id"], "sec-rule-1");
        assert_eq!(first_example["valid_example"], "const key = process.env.API_KEY;");
        assert_eq!(first_example["invalid_example"], "const key = 'secret123';");
    }

    #[tokio::test]
    async fn test_publish_standard_success() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "publish-test".to_string(),
            name: "Publish Test".to_string(),
            description: "Testing standard publishing".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: Some("test-token-123".to_string()),
        };

        let result = engine.publish_standard(&standard, &publisher).await;

        assert!(result.is_ok());
        let publish_result = result.unwrap();
        assert!(publish_result.success);
        assert_eq!(publish_result.standard_id, "publish-test");
        assert_eq!(publish_result.version, "1.0.0");
        assert!(publish_result.url.is_some());
        assert!(publish_result
            .url
            .unwrap()
            .contains("https://registry.example.com"));
    }

    #[tokio::test]
    async fn test_publish_standard_missing_auth_token() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "publish-test".to_string(),
            name: "Publish Test".to_string(),
            description: "Testing standard publishing".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: None, // Missing token
        };

        let result = engine.publish_standard(&standard, &publisher).await;

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Authentication token is required"));
    }

    #[tokio::test]
    async fn test_validate_publish_permissions_success() {
        let engine = DefaultStandardsExportEngine::new();
        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: Some("test-token".to_string()),
        };

        let result = engine
            .validate_publish_permissions(&publisher, "test-standard")
            .await;

        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[tokio::test]
    async fn test_validate_publish_permissions_empty_standard_id() {
        let engine = DefaultStandardsExportEngine::new();
        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: Some("test-token".to_string()),
        };

        let result = engine
            .validate_publish_permissions(&publisher, "")
            .await;

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Standard ID cannot be empty"));
    }

    #[tokio::test]
    async fn test_validate_publish_permissions_missing_auth() {
        let engine = DefaultStandardsExportEngine::new();
        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: None,
        };

        let result = engine
            .validate_publish_permissions(&publisher, "test-standard")
            .await;

        assert!(result.is_err());
    }
}

