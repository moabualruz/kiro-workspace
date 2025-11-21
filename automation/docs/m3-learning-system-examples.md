# M3: Learning System — Usage Examples

## Overview

This document provides practical examples for using the M3 Learning System in real-world scenarios.

## Table of Contents

1. [Basic Pattern Extraction](#basic-pattern-extraction)
2. [Proposal Generation and Approval](#proposal-generation-and-approval)
3. [Improvement Application](#improvement-application)
4. [Audit Trail Review](#audit-trail-review)
5. [Configuration and Setup](#configuration-and-setup)
6. [Integration with Code Generation](#integration-with-code-generation)

---

## Basic Pattern Extraction

### Example 1: Extract Patterns from a Single File

Extract naming, architectural, domain, and style patterns from generated code.

```rust
use automation::learning::prelude::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize learning system
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    // Rust code to analyze
    let code = r#"
    pub struct UserEntity {
        pub user_id: String,
        pub user_name: String,
        pub user_email: String,
    }

    impl UserEntity {
        pub fn new(user_id: String, user_name: String, user_email: String) -> Self {
            UserEntity {
                user_id,
                user_name,
                user_email,
            }
        }

        pub fn get_user_id(&self) -> &str {
            &self.user_id
        }
    }
    "#;

    // Extract patterns
    let patterns_count = api.extract_patterns(
        code,
        "rust",
        "src/entities/user.rs"
    ).await?;

    println!("✓ Extracted {} patterns", patterns_count);
    println!("  - Naming patterns: user_* prefix convention");
    println!("  - Architectural patterns: Entity struct with impl block");
    println!("  - Domain patterns: User aggregate root");
    println!("  - Style patterns: Rust conventions (snake_case, pub visibility)");

    Ok(())
}
```

**Output**:

```
✓ Extracted 4 patterns
  - Naming patterns: user_* prefix convention
  - Architectural patterns: Entity struct with impl block
  - Domain patterns: User aggregate root
  - Style patterns: Rust conventions (snake_case, pub visibility)
```

### Example 2: Batch Pattern Extraction

Extract patterns from multiple files in a single operation.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    // Multiple files to analyze
    let files = vec![
        (
            r#"pub struct UserEntity { pub user_id: String }"#.to_string(),
            "rust".to_string(),
            "src/entities/user.rs".to_string(),
        ),
        (
            r#"pub struct OrderEntity { pub order_id: String }"#.to_string(),
            "rust".to_string(),
            "src/entities/order.rs".to_string(),
        ),
        (
            r#"pub struct ProductEntity { pub product_id: String }"#.to_string(),
            "rust".to_string(),
            "src/entities/product.rs".to_string(),
        ),
    ];

    // Extract patterns from all files
    let total_patterns = api.extract_patterns_batch(files).await?;

    println!("✓ Extracted {} patterns from 3 files", total_patterns);
    println!("  - Average: {} patterns per file", total_patterns / 3);

    Ok(())
}
```

**Output**:

```
✓ Extracted 12 patterns from 3 files
  - Average: 4 patterns per file
```

---

## Proposal Generation and Approval

### Example 3: Generate Proposals from Patterns

Generate improvement proposals based on extracted patterns.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig {
        enable_extraction: true,
        enable_proposals: true,
        enable_auto_apply: false,
        min_confidence: 0.8,
        min_frequency: 3,
        max_proposals_per_cycle: 10,
        enable_audit_logging: true,
    };
    let api = LearningSystemAPI::new(config, ...)?;

    // Extract patterns from multiple generations
    let patterns = api.extract_all_patterns().await?;

    // Generate proposals
    let proposals = api.generate_proposals(
        patterns,
        0.8,  // min_confidence
        3,    // min_frequency
    ).await?;

    println!("✓ Generated {} proposals", proposals.len());
    println!();

    for (i, proposal) in proposals.iter().enumerate() {
        println!("Proposal {}:", i + 1);
        println!("  Description: {}", proposal.description);
        println!("  Rationale: {}", proposal.rationale);
        println!("  Affected: {} ({})", proposal.affected_resource, proposal.resource_type);
        println!("  Expected Impact: {}", proposal.expected_impact);
        println!("  Status: {:?}", proposal.status);
        println!();
    }

    Ok(())
}
```

**Output**:

```
✓ Generated 3 proposals

Proposal 1:
  Description: Standardize entity naming with _entity suffix
  Rationale: All generated entities use _entity suffix (confidence: 0.95, frequency: 12)
  Affected: entity-boilerplate (Boilerplate)
  Expected Impact: Improved consistency across all generated entities
  Status: Pending

Proposal 2:
  Description: Add validation methods to all entities
  Rationale: 8 out of 10 entities include validation (confidence: 0.80, frequency: 8)
  Affected: entity-template (Template)
  Expected Impact: Better data integrity and error handling
  Status: Pending

Proposal 3:
  Description: Standardize repository pattern
  Rationale: All repositories follow CRUD pattern (confidence: 0.92, frequency: 15)
  Affected: repository-standard (Standard)
  Expected Impact: Consistent data access layer across projects
  Status: Pending
```

### Example 4: Approve and Reject Proposals

Manage proposal approvals with audit trail.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    // Get pending proposals
    let proposals = api.get_pending_proposals().await?;

    for proposal in proposals {
        println!("Reviewing: {}", proposal.description);

        if proposal.confidence >= 0.9 {
            // Approve high-confidence proposals
            let record = api.approve_proposal(
                &proposal.id,
                "admin-user-1"
            ).await?;

            println!("✓ Approved at {}", record.timestamp);
        } else if proposal.confidence < 0.7 {
            // Reject low-confidence proposals
            let record = api.reject_proposal(
                &proposal.id,
                "admin-user-1",
                "Confidence below threshold"
            ).await?;

            println!("✗ Rejected: {}", record.reason);
        } else {
            // Review medium-confidence proposals manually
            println!("⚠ Requires manual review (confidence: {})", proposal.confidence);
        }
    }

    Ok(())
}
```

**Output**:

```
Reviewing: Standardize entity naming with _entity suffix
✓ Approved at 2024-11-19 10:30:00 UTC

Reviewing: Add validation methods to all entities
⚠ Requires manual review (confidence: 0.80)

Reviewing: Standardize repository pattern
✓ Approved at 2024-11-19 10:30:15 UTC
```

---

## Improvement Application

### Example 5: Apply Approved Improvements

Validate and apply approved improvements to boilerplates/templates/standards.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    // Get approved proposals
    let approved = api.get_approved_proposals().await?;

    for proposal in approved {
        println!("Applying: {}", proposal.description);

        // Validate improvement
        let validation = api.validate_improvement(&proposal.id).await?;

        if validation.valid {
            // Apply the improvement
            match api.apply_improvement(&proposal.id).await {
                Ok(result) => {
                    println!("✓ Applied {} changes to {}", 
                        result.changes_applied, 
                        result.resource_path
                    );
                    println!("  Timestamp: {}", result.timestamp);
                }
                Err(e) => {
                    println!("✗ Application failed: {}", e);
                    // Attempt rollback
                    api.rollback_improvement(&proposal.id).await?;
                    println!("  Rolled back changes");
                }
            }
        } else {
            println!("✗ Validation failed:");
            for error in validation.errors {
                println!("  - {}", error);
            }
        }

        println!();
    }

    Ok(())
}
```

**Output**:

```
Applying: Standardize entity naming with _entity suffix
✓ Applied 3 changes to boilerplates/entity-boilerplate/src/entity.rs
  Timestamp: 2024-11-19 10:31:00 UTC

Applying: Standardize repository pattern
✓ Applied 5 changes to standards/repository-standard.md
  Timestamp: 2024-11-19 10:31:15 UTC
```

### Example 6: Handle Application Failures

Gracefully handle and recover from application failures.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    let proposal_id = "proposal-123";

    // Attempt to apply improvement
    match api.apply_improvement(proposal_id).await {
        Ok(result) => {
            println!("✓ Successfully applied improvement");
        }
        Err(e) => {
            println!("✗ Application failed: {}", e);

            // Attempt rollback
            match api.rollback_improvement(proposal_id).await {
                Ok(_) => {
                    println!("✓ Successfully rolled back changes");
                    println!("  System is in consistent state");
                }
                Err(rollback_err) => {
                    println!("✗ Rollback failed: {}", rollback_err);
                    println!("  CRITICAL: Manual intervention required!");
                    println!("  Contact system administrator");
                }
            }
        }
    }

    Ok(())
}
```

**Output**:

```
✗ Application failed: Syntax validation failed in boilerplate
✓ Successfully rolled back changes
  System is in consistent state
```

---

## Audit Trail Review

### Example 7: Review Audit Trail

Retrieve and review the complete audit trail for a proposal.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    let proposal_id = "proposal-123";

    // Get audit trail
    let entries = api.get_audit_trail(proposal_id).await?;

    println!("Audit Trail for Proposal: {}", proposal_id);
    println!("Total Events: {}", entries.len());
    println!();

    for entry in entries {
        println!("[{}] {}", entry.timestamp, entry.event_type);
        println!("  Actor: {}", entry.actor_id);
        println!("  Details: {}", entry.details);
        println!("  Immutable: {}", if entry.immutable { "Yes" } else { "No" });
        println!();
    }

    // Verify integrity
    let is_valid = api.verify_audit_trail(proposal_id).await?;
    println!("Audit Trail Integrity: {}", if is_valid { "✓ Valid" } else { "✗ Invalid" });

    Ok(())
}
```

**Output**:

```
Audit Trail for Proposal: proposal-123
Total Events: 4

[2024-11-19 10:30:00 UTC] ProposalCreated
  Actor: system
  Details: {"pattern_id": "pattern-456", "confidence": 0.95}
  Immutable: Yes

[2024-11-19 10:30:30 UTC] ProposalApproved
  Actor: admin-user-1
  Details: {"notes": "High confidence pattern"}
  Immutable: Yes

[2024-11-19 10:31:00 UTC] ImprovementApplied
  Actor: system
  Details: {"changes_applied": 3, "resource_path": "boilerplates/entity-boilerplate"}
  Immutable: Yes

[2024-11-19 10:31:15 UTC] ValidationFailed
  Actor: system
  Details: {"error": "Schema validation failed"}
  Immutable: Yes

Audit Trail Integrity: ✓ Valid
```

### Example 8: Export Audit Trail

Export audit trail for compliance and reporting.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    // Get all audit entries for a date range
    let entries = api.get_audit_trail_range(
        "2024-11-01",
        "2024-11-30"
    ).await?;

    // Export to JSON
    let json = serde_json::to_string_pretty(&entries)?;
    std::fs::write("audit-trail-november.json", json)?;

    println!("✓ Exported {} audit entries to audit-trail-november.json", entries.len());

    // Generate summary
    let approved_count = entries.iter()
        .filter(|e| matches!(e.event_type, AuditEventType::ProposalApproved))
        .count();

    let applied_count = entries.iter()
        .filter(|e| matches!(e.event_type, AuditEventType::ImprovementApplied))
        .count();

    println!("Summary:");
    println!("  Proposals Approved: {}", approved_count);
    println!("  Improvements Applied: {}", applied_count);
    println!("  Success Rate: {:.1}%", (applied_count as f64 / approved_count as f64) * 100.0);

    Ok(())
}
```

**Output**:

```
✓ Exported 47 audit entries to audit-trail-november.json
Summary:
  Proposals Approved: 12
  Improvements Applied: 11
  Success Rate: 91.7%
```

---

## Configuration and Setup

### Example 9: Configure Learning System

Set up the learning system with custom configuration.

```rust
use automation::learning::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    // Custom configuration
    let config = LearningSystemConfig {
        enable_extraction: true,
        enable_proposals: true,
        enable_auto_apply: false,           // Require manual approval
        min_confidence: 0.85,               // 85% confidence threshold
        min_frequency: 5,                   // At least 5 occurrences
        max_proposals_per_cycle: 20,        // Up to 20 proposals per cycle
        enable_audit_logging: true,
    };

    println!("Learning System Configuration:");
    println!("  Pattern Extraction: {}", if config.enable_extraction { "Enabled" } else { "Disabled" });
    println!("  Proposal Generation: {}", if config.enable_proposals { "Enabled" } else { "Disabled" });
    println!("  Auto-Apply: {}", if config.enable_auto_apply { "Enabled" } else { "Disabled" });
    println!("  Min Confidence: {}", config.min_confidence);
    println!("  Min Frequency: {}", config.min_frequency);
    println!("  Max Proposals/Cycle: {}", config.max_proposals_per_cycle);
    println!("  Audit Logging: {}", if config.enable_audit_logging { "Enabled" } else { "Disabled" });

    let api = LearningSystemAPI::new(config, ...)?;

    Ok(())
}
```

**Output**:

```
Learning System Configuration:
  Pattern Extraction: Enabled
  Proposal Generation: Enabled
  Auto-Apply: Disabled
  Min Confidence: 0.85
  Min Frequency: 5
  Max Proposals/Cycle: 20
  Audit Logging: Enabled
```

### Example 10: Load Configuration from Environment

Load configuration from environment variables.

```rust
use automation::learning::LearningSystemConfigLoader;

#[tokio::main]
async fn main() -> Result<()> {
    // Set environment variables
    std::env::set_var("LEARNING_ENABLE_EXTRACTION", "true");
    std::env::set_var("LEARNING_ENABLE_PROPOSALS", "true");
    std::env::set_var("LEARNING_MIN_CONFIDENCE", "0.8");
    std::env::set_var("LEARNING_MIN_FREQUENCY", "3");

    // Load from environment
    let config = LearningSystemConfigLoader::from_env()?;

    println!("✓ Loaded configuration from environment");
    println!("  Min Confidence: {}", config.min_confidence);
    println!("  Min Frequency: {}", config.min_frequency);

    let api = LearningSystemAPI::new(config, ...)?;

    Ok(())
}
```

---

## Integration with Code Generation

### Example 11: Automatic Pattern Extraction After Generation

Integrate pattern extraction into the code generation workflow.

```rust
use automation::generation::CodeGenerator;
use automation::learning::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let generator = CodeGenerator::new(...)?;
    let learning_api = LearningSystemAPI::new(LearningSystemConfig::default(), ...)?;

    // Generate code
    let generated_code = generator.generate_entity("User").await?;

    // Automatically extract patterns
    let patterns_count = learning_api.extract_patterns(
        &generated_code.content,
        &generated_code.language,
        &generated_code.file_path
    ).await?;

    println!("✓ Generated code at: {}", generated_code.file_path);
    println!("✓ Extracted {} patterns", patterns_count);

    Ok(())
}
```

### Example 12: Continuous Learning Loop

Implement a continuous learning loop that improves over time.

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let config = LearningSystemConfig::default();
    let api = LearningSystemAPI::new(config, ...)?;

    loop {
        println!("=== Learning Cycle ===");

        // 1. Extract patterns from recent generations
        let patterns = api.extract_recent_patterns().await?;
        println!("✓ Extracted {} patterns", patterns.len());

        // 2. Generate proposals
        let proposals = api.generate_proposals(patterns, 0.8, 3).await?;
        println!("✓ Generated {} proposals", proposals.len());

        // 3. Auto-approve high-confidence proposals
        for proposal in proposals {
            if proposal.confidence >= 0.95 {
                api.approve_proposal(&proposal.id, "system").await?;
                println!("✓ Auto-approved: {}", proposal.description);
            }
        }

        // 4. Apply approved improvements
        let approved = api.get_approved_proposals().await?;
        for proposal in approved {
            match api.apply_improvement(&proposal.id).await {
                Ok(result) => {
                    println!("✓ Applied: {} changes", result.changes_applied);
                }
                Err(e) => {
                    println!("✗ Failed to apply: {}", e);
                }
            }
        }

        println!();

        // Wait before next cycle
        tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
    }
}
```

---

## Summary

These examples demonstrate:

1. **Pattern Extraction** - Automatically identify patterns in generated code
2. **Proposal Generation** - Create improvement recommendations
3. **Approval Workflow** - Human-in-the-loop decision making
4. **Improvement Application** - Safe application of changes
5. **Audit Trail** - Complete tracking of all decisions
6. **Configuration** - Flexible setup for different scenarios
7. **Integration** - Seamless integration with code generation

For more information, see the [API Documentation](./m3-learning-system-api.md).
