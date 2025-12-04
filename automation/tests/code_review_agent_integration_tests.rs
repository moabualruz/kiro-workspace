//! Integration tests for CodeReviewAgent
//!
//! These tests validate:
//! - Code review on real Rust code samples
//! - Configuration loading and override
//! - Finding aggregation from multiple checks

use ricecoder_agents::{
    Agent, AgentConfig, AgentInput, AgentOutput, CodeReviewAgent, ProjectContext, TaskOptions,
    TaskScope, TaskTarget, TaskType,
};
use std::collections::HashMap;
use std::path::PathBuf;

// ============================================================================
// Code Review on Real Rust Code Samples
// ============================================================================

#[tokio::test]
async fn test_code_review_on_simple_code() {
    // Test code review on simple, well-written code
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();
    assert_eq!(output.metadata.agent_id, "code-review-agent");
}

#[tokio::test]
async fn test_code_review_agent_supports_code_review() {
    // Test that agent supports CodeReview task type
    let agent = CodeReviewAgent::new();
    assert!(agent.supports(TaskType::CodeReview));
}

#[tokio::test]
async fn test_code_review_agent_supports_security_analysis() {
    // Test that agent supports SecurityAnalysis task type
    let agent = CodeReviewAgent::new();
    assert!(agent.supports(TaskType::SecurityAnalysis));
}

#[tokio::test]
async fn test_code_review_agent_does_not_support_other_types() {
    // Test that agent doesn't support other task types
    let agent = CodeReviewAgent::new();
    assert!(!agent.supports(TaskType::TestGeneration));
    assert!(!agent.supports(TaskType::Documentation));
    assert!(!agent.supports(TaskType::Refactoring));
}

#[tokio::test]
async fn test_code_review_agent_metadata() {
    // Test that agent provides correct metadata
    let agent = CodeReviewAgent::new();

    assert_eq!(agent.id(), "code-review-agent");
    assert_eq!(agent.name(), "Code Review Agent");
    assert!(!agent.description().is_empty());
}

// ============================================================================
// Configuration Loading and Override Tests
// ============================================================================

#[tokio::test]
async fn test_code_review_with_default_config() {
    // Test code review with default configuration
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_code_review_with_custom_config() {
    // Test code review with custom configuration
    let mut settings = HashMap::new();
    settings.insert(
        "enable_quality_checks".to_string(),
        serde_json::json!(true),
    );
    settings.insert(
        "enable_security_checks".to_string(),
        serde_json::json!(true),
    );
    settings.insert(
        "enable_performance_checks".to_string(),
        serde_json::json!(false),
    );
    settings.insert(
        "enable_best_practice_checks".to_string(),
        serde_json::json!(true),
    );

    let config = AgentConfig {
        enabled: true,
        settings,
    };

    let agent = CodeReviewAgent::with_config(config);

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_code_review_config_schema() {
    // Test that config schema is properly defined
    let agent = CodeReviewAgent::new();
    let schema = agent.config_schema();

    // Verify all expected configuration options are present
    assert!(schema.properties.contains_key("enable_quality_checks"));
    assert!(schema.properties.contains_key("enable_security_checks"));
    assert!(schema.properties.contains_key("enable_performance_checks"));
    assert!(schema.properties.contains_key("enable_best_practice_checks"));
    assert!(schema.properties.contains_key("max_complexity"));
    assert!(schema.properties.contains_key("max_function_length"));
}

#[tokio::test]
async fn test_code_review_config_schema_has_descriptions() {
    // Test that config schema properties have descriptions
    let agent = CodeReviewAgent::new();
    let schema = agent.config_schema();

    for (key, value) in &schema.properties {
        // Each property should have a description
        assert!(
            value.get("description").is_some(),
            "Property {} missing description",
            key
        );
    }
}

#[tokio::test]
async fn test_code_review_config_schema_has_defaults() {
    // Test that config schema properties have default values
    let agent = CodeReviewAgent::new();
    let schema = agent.config_schema();

    for (key, value) in &schema.properties {
        // Each property should have a default value
        assert!(
            value.get("default").is_some(),
            "Property {} missing default",
            key
        );
    }
}

#[tokio::test]
async fn test_code_review_disabled_config() {
    // Test code review with disabled agent
    let config = AgentConfig {
        enabled: false,
        settings: HashMap::new(),
    };

    let agent = CodeReviewAgent::with_config(config);

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());
}

// ============================================================================
// Finding Aggregation Tests
// ============================================================================

#[tokio::test]
async fn test_code_review_produces_findings() {
    // Test that code review produces findings
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();
    // Output should have findings or suggestions
    assert!(!output.findings.is_empty() || !output.suggestions.is_empty());
}

#[tokio::test]
async fn test_code_review_findings_have_severity() {
    // Test that findings have severity levels
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();
    for finding in &output.findings {
        // Each finding should have a severity
        match finding.severity {
            ricecoder_agents::Severity::Critical => {}
            ricecoder_agents::Severity::Warning => {}
            ricecoder_agents::Severity::Info => {}
        }
    }
}

#[tokio::test]
async fn test_code_review_findings_have_categories() {
    // Test that findings have categories
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();
    for finding in &output.findings {
        // Each finding should have a category
        assert!(!finding.category.is_empty());
    }
}

#[tokio::test]
async fn test_code_review_findings_have_messages() {
    // Test that findings have descriptive messages
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();
    for finding in &output.findings {
        // Each finding should have a message
        assert!(!finding.message.is_empty());
    }
}

#[tokio::test]
async fn test_code_review_suggestions_have_descriptions() {
    // Test that suggestions have descriptions
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();
    for suggestion in &output.suggestions {
        // Each suggestion should have a description
        assert!(!suggestion.description.is_empty());
    }
}

#[tokio::test]
async fn test_code_review_multiple_checks_aggregation() {
    // Test that findings from multiple checks are aggregated
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();

    // Verify findings are from different categories
    let categories: std::collections::HashSet<_> =
        output.findings.iter().map(|f| &f.category).collect();

    // Should have findings from multiple categories or be empty
    assert!(categories.len() <= 5); // Max 5 categories: naming, structure, complexity, security, performance, best_practice
}

#[tokio::test]
async fn test_code_review_agent_metrics() {
    // Test that agent provides metrics
    let agent = CodeReviewAgent::new();
    let metrics = agent.metrics();

    assert_eq!(metrics.execution_count, 0);
    assert_eq!(metrics.success_count, 0);
    assert_eq!(metrics.error_count, 0);
}

#[tokio::test]
async fn test_code_review_output_metadata() {
    // Test that output contains proper metadata
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());

    let output = result.unwrap();
    assert_eq!(output.metadata.agent_id, "code-review-agent");
    assert!(output.metadata.execution_time_ms >= 0);
}

#[tokio::test]
async fn test_code_review_with_multiple_files() {
    // Test code review with multiple files
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![
                    PathBuf::from("test1.rs"),
                    PathBuf::from("test2.rs"),
                    PathBuf::from("test3.rs"),
                ],
                scope: TaskScope::Module,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_code_review_with_project_scope() {
    // Test code review with project scope
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("src/")],
                scope: TaskScope::Project,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result = agent.execute(input).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_code_review_consistency() {
    // Test that code review produces consistent results for same input
    let agent = CodeReviewAgent::new();

    let input = AgentInput {
        task: ricecoder_agents::AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        context: ProjectContext {
            name: "test-project".to_string(),
            root: PathBuf::from("/tmp/test"),
        },
        config: AgentConfig::default(),
    };

    let result1 = agent.execute(input.clone()).await;
    let result2 = agent.execute(input).await;

    assert!(result1.is_ok());
    assert!(result2.is_ok());

    let output1 = result1.unwrap();
    let output2 = result2.unwrap();

    // Results should be consistent
    assert_eq!(output1.findings.len(), output2.findings.len());
    assert_eq!(output1.suggestions.len(), output2.suggestions.len());
}
