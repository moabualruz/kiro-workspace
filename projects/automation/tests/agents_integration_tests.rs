//! Integration tests for multi-agent workflows
//!
//! These tests validate:
//! - Sequential agent execution
//! - Parallel agent execution
//! - Conditional workflows
//! - Error handling and recovery

use ricecoder_agents::{
    Agent, AgentCoordinator, AgentInput, AgentOrchestrator, AgentOutput, AgentRegistry,
    AgentScheduler, AgentTask, CodeReviewAgent, ProjectContext, Severity, TaskOptions, TaskScope,
    TaskTarget, TaskType,
};
use std::path::PathBuf;
use std::sync::Arc;

/// Test agent that always succeeds
struct SuccessAgent {
    id: String,
    task_type: TaskType,
}

#[async_trait::async_trait]
impl Agent for SuccessAgent {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Success Agent"
    }

    fn description(&self) -> &str {
        "A test agent that always succeeds"
    }

    fn supports(&self, task_type: TaskType) -> bool {
        task_type == self.task_type
    }

    async fn execute(&self, input: AgentInput) -> ricecoder_agents::Result<AgentOutput> {
        Ok(AgentOutput {
            findings: vec![],
            suggestions: vec![],
            generated: vec![],
            metadata: ricecoder_agents::AgentMetadata {
                agent_id: self.id.clone(),
                execution_time_ms: 10,
                tokens_used: 0,
            },
        })
    }

    fn config_schema(&self) -> ricecoder_agents::ConfigSchema {
        ricecoder_agents::ConfigSchema {
            properties: std::collections::HashMap::new(),
        }
    }

    fn metrics(&self) -> ricecoder_agents::AgentMetrics {
        ricecoder_agents::AgentMetrics::default()
    }
}

/// Test agent that produces findings
struct FindingAgent {
    id: String,
    task_type: TaskType,
    finding_count: usize,
}

#[async_trait::async_trait]
impl Agent for FindingAgent {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Finding Agent"
    }

    fn description(&self) -> &str {
        "A test agent that produces findings"
    }

    fn supports(&self, task_type: TaskType) -> bool {
        task_type == self.task_type
    }

    async fn execute(&self, _input: AgentInput) -> ricecoder_agents::Result<AgentOutput> {
        let findings = (0..self.finding_count)
            .map(|i| ricecoder_agents::Finding {
                id: format!("finding-{}", i),
                severity: Severity::Warning,
                category: "test".to_string(),
                message: format!("Test finding {}", i),
                location: None,
                suggestion: Some(format!("Fix finding {}", i)),
            })
            .collect();

        Ok(AgentOutput {
            findings,
            suggestions: vec![],
            generated: vec![],
            metadata: ricecoder_agents::AgentMetadata {
                agent_id: self.id.clone(),
                execution_time_ms: 10,
                tokens_used: 0,
            },
        })
    }

    fn config_schema(&self) -> ricecoder_agents::ConfigSchema {
        ricecoder_agents::ConfigSchema {
            properties: std::collections::HashMap::new(),
        }
    }

    fn metrics(&self) -> ricecoder_agents::AgentMetrics {
        ricecoder_agents::AgentMetrics::default()
    }
}

// ============================================================================
// Sequential Execution Tests
// ============================================================================

#[tokio::test]
async fn test_sequential_agent_execution() {
    // Test that agents execute sequentially when they have dependencies
    let mut registry = AgentRegistry::new();

    // Register agents
    let agent1 = Arc::new(SuccessAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
    });
    let agent2 = Arc::new(SuccessAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    // Create tasks with dependencies
    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    let results = orchestrator.execute(tasks).await.unwrap();

    // Both tasks should complete
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].metadata.agent_id, "agent-1");
    assert_eq!(results[1].metadata.agent_id, "agent-2");
}

#[tokio::test]
async fn test_sequential_execution_with_findings() {
    // Test that findings are preserved through sequential execution
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(FindingAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
        finding_count: 3,
    });
    let agent2 = Arc::new(FindingAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
        finding_count: 2,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    let results = orchestrator.execute(tasks).await.unwrap();

    // Verify findings are preserved
    assert_eq!(results[0].findings.len(), 3);
    assert_eq!(results[1].findings.len(), 2);
}

// ============================================================================
// Parallel Execution Tests
// ============================================================================

#[tokio::test]
async fn test_parallel_agent_execution() {
    // Test that agents execute in parallel when they have no dependencies
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(SuccessAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
    });
    let agent2 = Arc::new(SuccessAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    // Create tasks that can execute in parallel (same phase)
    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    let results = orchestrator.execute(tasks).await.unwrap();

    // Both tasks should complete
    assert_eq!(results.len(), 2);
}

#[tokio::test]
async fn test_parallel_execution_with_multiple_agents() {
    // Test parallel execution with multiple agents of different types
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(FindingAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
        finding_count: 2,
    });
    let agent2 = Arc::new(FindingAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
        finding_count: 3,
    });
    let agent3 = Arc::new(FindingAgent {
        id: "agent-3".to_string(),
        task_type: TaskType::Refactoring,
        finding_count: 1,
    });

    registry.register(agent1);
    registry.register(agent2);
    registry.register(agent3);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-3".to_string(),
            task_type: TaskType::Refactoring,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    let results = orchestrator.execute(tasks).await.unwrap();

    // All tasks should complete
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].findings.len(), 2);
    assert_eq!(results[1].findings.len(), 3);
    assert_eq!(results[2].findings.len(), 1);
}

#[tokio::test]
async fn test_parallel_execution_determinism() {
    // Test that parallel execution produces deterministic results
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(FindingAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
        finding_count: 5,
    });
    let agent2 = Arc::new(FindingAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
        finding_count: 3,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    // Execute multiple times and verify results are identical
    let results1 = orchestrator.execute(tasks.clone()).await.unwrap();
    let results2 = orchestrator.execute(tasks).await.unwrap();

    assert_eq!(results1.len(), results2.len());
    assert_eq!(results1[0].findings.len(), results2[0].findings.len());
    assert_eq!(results1[1].findings.len(), results2[1].findings.len());
}

// ============================================================================
// Conditional Workflow Tests
// ============================================================================

#[tokio::test]
async fn test_conditional_workflow_continue() {
    // Test conditional workflow that continues execution
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(SuccessAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
    });
    let agent2 = Arc::new(SuccessAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    // Condition: continue if we have less than 2 outputs
    let results = orchestrator
        .execute_conditional(tasks, |outputs| outputs.len() < 2)
        .await
        .unwrap();

    // Both tasks should execute
    assert_eq!(results.len(), 2);
}

#[tokio::test]
async fn test_conditional_workflow_stop() {
    // Test conditional workflow that stops execution
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(SuccessAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
    });
    let agent2 = Arc::new(SuccessAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    // Condition: stop immediately (always false)
    let results = orchestrator
        .execute_conditional(tasks, |_| false)
        .await
        .unwrap();

    // No tasks should execute
    assert_eq!(results.len(), 0);
}

#[tokio::test]
async fn test_conditional_workflow_based_on_findings() {
    // Test conditional workflow that checks for findings
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(FindingAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
        finding_count: 2,
    });
    let agent2 = Arc::new(SuccessAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    // Condition: continue if first agent found issues
    let results = orchestrator
        .execute_conditional(tasks, |outputs| {
            outputs.is_empty() || !outputs[0].findings.is_empty()
        })
        .await
        .unwrap();

    // Both tasks should execute because first agent found findings
    assert_eq!(results.len(), 2);
}

// ============================================================================
// Error Handling and Recovery Tests
// ============================================================================

#[tokio::test]
async fn test_empty_task_list() {
    // Test that empty task list is handled gracefully
    let registry = Arc::new(AgentRegistry::new());
    let orchestrator = AgentOrchestrator::new(registry);

    let results = orchestrator.execute(vec![]).await.unwrap();
    assert_eq!(results.len(), 0);
}

#[tokio::test]
async fn test_no_agent_found_error() {
    // Test that error is returned when no agent is found for a task
    let registry = Arc::new(AgentRegistry::new());
    let orchestrator = AgentOrchestrator::new(registry);

    let tasks = vec![AgentTask {
        id: "task-1".to_string(),
        task_type: TaskType::CodeReview,
        target: TaskTarget {
            files: vec![PathBuf::from("test.rs")],
            scope: TaskScope::File,
        },
        options: TaskOptions::default(),
    }];

    let result = orchestrator.execute(tasks).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_result_aggregation() {
    // Test that results from multiple agents are properly aggregated
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(FindingAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
        finding_count: 3,
    });
    let agent2 = Arc::new(FindingAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
        finding_count: 2,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    let results = orchestrator.execute(tasks).await.unwrap();

    // Verify all findings are present
    let total_findings: usize = results.iter().map(|r| r.findings.len()).sum();
    assert_eq!(total_findings, 5);
}

#[tokio::test]
async fn test_execute_and_aggregate() {
    // Test execute_and_aggregate method
    let mut registry = AgentRegistry::new();

    let agent1 = Arc::new(FindingAgent {
        id: "agent-1".to_string(),
        task_type: TaskType::CodeReview,
        finding_count: 2,
    });
    let agent2 = Arc::new(FindingAgent {
        id: "agent-2".to_string(),
        task_type: TaskType::SecurityAnalysis,
        finding_count: 3,
    });

    registry.register(agent1);
    registry.register(agent2);

    let orchestrator = AgentOrchestrator::new(Arc::new(registry));

    let tasks = vec![
        AgentTask {
            id: "task-1".to_string(),
            task_type: TaskType::CodeReview,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
        AgentTask {
            id: "task-2".to_string(),
            task_type: TaskType::SecurityAnalysis,
            target: TaskTarget {
                files: vec![PathBuf::from("test.rs")],
                scope: TaskScope::File,
            },
            options: TaskOptions::default(),
        },
    ];

    let aggregated = orchestrator.execute_and_aggregate(tasks).await.unwrap();

    // Aggregated output should contain all findings
    assert_eq!(aggregated.findings.len(), 5);
}
