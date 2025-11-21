# M3: Learning System — Best Practices Guide

## Overview

This guide provides best practices for effectively using the M3 Learning System to continuously improve your workspace.

## Table of Contents

1. [When to Use Pattern Extraction](#when-to-use-pattern-extraction)
2. [Configuration Best Practices](#configuration-best-practices)
3. [Handling Edge Cases](#handling-edge-cases)
4. [Extending with Custom Implementations](#extending-with-custom-implementations)
5. [Governance Best Practices](#governance-best-practices)
6. [Performance Best Practices](#performance-best-practices)
7. [Security Best Practices](#security-best-practices)

---

## When to Use Pattern Extraction

### Ideal Use Cases

Pattern extraction is most effective when:

1. **High-Volume Code Generation**
   - Generating 10+ files per cycle
   - Multiple projects using same boilerplates
   - Consistent generation patterns

   ```rust
   // Good: Extract from multiple generations
   for project in projects {
       let generated = generator.generate_entity(&project).await?;
       api.extract_patterns(&generated.code, "rust", &generated.path).await?;
   }
   ```

2. **Standardization Opportunities**
   - Similar code patterns across projects
   - Inconsistent naming conventions
   - Repeated architectural patterns

   ```rust
   // Good: Identify standardization opportunities
   let patterns = api.extract_all_patterns().await?;
   let naming_patterns: Vec<_> = patterns.iter()
       .filter(|p| matches!(p.pattern_type, PatternType::Naming))
       .collect();
   
   if naming_patterns.len() > 5 {
       println!("Standardization opportunity: {} naming patterns", naming_patterns.len());
   }
   ```

3. **Continuous Improvement**
   - Regular code generation cycles
   - Feedback loop from developers
   - Iterative refinement

   ```rust
   // Good: Continuous improvement loop
   loop {
       // Generate code
       let code = generator.generate(...).await?;
       
       // Extract patterns
       api.extract_patterns(&code, "rust", &path).await?;
       
       // Generate proposals
       let proposals = api.generate_proposals(...).await?;
       
       // Apply improvements
       for proposal in proposals {
           if proposal.confidence >= 0.9 {
               api.apply_improvement(&proposal.id).await?;
           }
       }
       
       // Wait for next cycle
       tokio::time::sleep(Duration::from_secs(3600)).await;
   }
   ```

### When NOT to Use Pattern Extraction

Avoid pattern extraction when:

1. **One-Off Code Generation**
   - Single file generation
   - Unique, non-repeating patterns
   - No standardization needed

   ```rust
   // Bad: Extracting from single file
   let code = generator.generate_unique_feature().await?;
   api.extract_patterns(&code, "rust", "src/unique.rs").await?;
   // Not enough data for meaningful patterns
   ```

2. **Highly Variable Code**
   - Each generation is different
   - No consistent patterns
   - Custom implementations

   ```rust
   // Bad: Extracting from highly variable code
   for user_input in user_inputs {
       let code = generator.generate_from_spec(&user_input).await?;
       api.extract_patterns(&code, "rust", &path).await?;
       // Patterns will be too diverse to be useful
   }
   ```

3. **Experimental or Prototype Code**
   - Not production-ready
   - Likely to change significantly
   - Not representative of final patterns

   ```rust
   // Bad: Extracting from prototype code
   let prototype = generator.generate_prototype().await?;
   api.extract_patterns(&prototype, "rust", "src/prototype.rs").await?;
   // Patterns may not be stable
   ```

---

## Configuration Best Practices

### Recommended Configurations

#### Conservative (High Quality)

Use for production systems where quality is critical:

```rust
let config = LearningSystemConfig {
    enable_extraction: true,
    enable_proposals: true,
    enable_auto_apply: false,           // Manual approval required
    min_confidence: 0.95,               // Very high confidence
    min_frequency: 10,                  // Many occurrences
    max_proposals_per_cycle: 5,         // Few proposals
    enable_audit_logging: true,
};
```

**When to use**:

- Production systems
- Critical infrastructure
- Compliance-required environments
- High-stakes applications

#### Balanced (Recommended)

Use for most projects:

```rust
let config = LearningSystemConfig {
    enable_extraction: true,
    enable_proposals: true,
    enable_auto_apply: false,           // Manual approval
    min_confidence: 0.85,               // Good confidence
    min_frequency: 5,                   // Reasonable frequency
    max_proposals_per_cycle: 10,        // Moderate proposals
    enable_audit_logging: true,
};
```

**When to use**:

- Standard projects
- Team environments
- Continuous improvement focus
- Balanced quality/velocity

#### Aggressive (Fast Learning)

Use for rapid iteration:

```rust
let config = LearningSystemConfig {
    enable_extraction: true,
    enable_proposals: true,
    enable_auto_apply: true,            // Auto-apply low-risk changes
    min_confidence: 0.75,               // Lower confidence
    min_frequency: 3,                   // Fewer occurrences
    max_proposals_per_cycle: 20,        // Many proposals
    enable_audit_logging: true,
};
```

**When to use**:

- Experimental projects
- Rapid prototyping
- Internal tools
- Learning/training

### Configuration from Environment

Best practice: Load configuration from environment:

```rust
use automation::learning::LearningSystemConfigLoader;

#[tokio::main]
async fn main() -> Result<()> {
    // Load from environment with defaults
    let config = LearningSystemConfigLoader::from_env()
        .unwrap_or_else(|_| LearningSystemConfig::default());

    let api = LearningSystemAPI::new(config, ...)?;

    Ok(())
}
```

**Environment Variables**:

```bash
# Enable/disable features
LEARNING_ENABLE_EXTRACTION=true
LEARNING_ENABLE_PROPOSALS=true
LEARNING_ENABLE_AUTO_APPLY=false

# Thresholds
LEARNING_MIN_CONFIDENCE=0.85
LEARNING_MIN_FREQUENCY=5
LEARNING_MAX_PROPOSALS_PER_CYCLE=10

# Logging
LEARNING_ENABLE_AUDIT_LOGGING=true
```

---

## Handling Edge Cases

### Edge Case 1: Very High Confidence Patterns

**Scenario**: Pattern has 100% confidence (appears in every generation)

**Best Practice**: Auto-approve and apply

```rust
for proposal in proposals {
    if proposal.confidence >= 0.99 {
        // Auto-approve high-confidence proposals
        api.approve_proposal(&proposal.id, "system").await?;
        api.apply_improvement(&proposal.id).await?;
        println!("Auto-applied: {}", proposal.description);
    }
}
```

### Edge Case 2: Conflicting Patterns

**Scenario**: Two patterns suggest contradictory improvements

**Best Practice**: Require manual review

```rust
let proposals = api.generate_proposals(...).await?;

// Detect conflicts
let mut conflicts = Vec::new();
for (i, p1) in proposals.iter().enumerate() {
    for p2 in proposals.iter().skip(i + 1) {
        if are_conflicting(&p1, &p2) {
            conflicts.push((p1.id.clone(), p2.id.clone()));
        }
    }
}

// Require manual review for conflicts
for (id1, id2) in conflicts {
    println!("Conflict detected between {} and {}", id1, id2);
    println!("Requires manual review");
}
```

### Edge Case 3: Patterns from Different Languages

**Scenario**: Extracting patterns from multiple programming languages

**Best Practice**: Separate by language

```rust
let patterns = api.extract_all_patterns().await?;

// Group by language
let mut by_language: HashMap<String, Vec<_>> = HashMap::new();
for pattern in patterns {
    by_language.entry(pattern.language.clone())
        .or_insert_with(Vec::new)
        .push(pattern);
}

// Generate proposals per language
for (language, lang_patterns) in by_language {
    let proposals = api.generate_proposals(lang_patterns, 0.85, 5).await?;
    println!("Generated {} proposals for {}", proposals.len(), language);
}
```

### Edge Case 4: Patterns from Different Project Types

**Scenario**: Workspace has multiple project types (web, mobile, backend)

**Best Practice**: Filter by project type

```rust
let patterns = api.extract_all_patterns().await?;

// Filter by project type
let web_patterns: Vec<_> = patterns.iter()
    .filter(|p| p.project_type == ProjectType::Web)
    .collect();

let mobile_patterns: Vec<_> = patterns.iter()
    .filter(|p| p.project_type == ProjectType::Mobile)
    .collect();

// Generate type-specific proposals
let web_proposals = api.generate_proposals(web_patterns, 0.85, 5).await?;
let mobile_proposals = api.generate_proposals(mobile_patterns, 0.85, 5).await?;
```

### Edge Case 5: Patterns from Deprecated Code

**Scenario**: Patterns extracted from code that's being phased out

**Best Practice**: Mark patterns as deprecated

```rust
let patterns = api.extract_all_patterns().await?;

// Filter out deprecated patterns
let active_patterns: Vec<_> = patterns.iter()
    .filter(|p| !is_deprecated(&p.source_file))
    .collect();

// Generate proposals from active patterns only
let proposals = api.generate_proposals(active_patterns, 0.85, 5).await?;
```

---

## Extending with Custom Implementations

### Custom Pattern Extractor

Implement custom pattern extraction logic:

```rust
use automation::learning::PatternExtractor;

pub struct CustomPatternExtractor;

#[async_trait]
impl PatternExtractor for CustomPatternExtractor {
    async fn extract(
        &self,
        code: &str,
        language: &str,
        source_file: &str,
    ) -> Result<Vec<ExtractedPattern>> {
        // Custom extraction logic
        let mut patterns = Vec::new();

        // Example: Extract custom domain patterns
        if code.contains("@Entity") {
            patterns.push(ExtractedPattern {
                pattern_type: PatternType::Domain,
                description: "JPA Entity annotation".to_string(),
                confidence: 0.95,
                frequency: 1,
                // ... other fields
            });
        }

        Ok(patterns)
    }
}
```

### Custom Proposal Generator

Implement custom proposal generation:

```rust
use automation::learning::ProposalGenerator;

pub struct CustomProposalGenerator;

#[async_trait]
impl ProposalGenerator for CustomProposalGenerator {
    async fn generate(
        &self,
        patterns: Vec<ExtractedPattern>,
    ) -> Result<Vec<ImprovementProposal>> {
        let mut proposals = Vec::new();

        for pattern in patterns {
            if pattern.confidence >= 0.85 && pattern.frequency >= 5 {
                proposals.push(ImprovementProposal {
                    description: format!("Standardize: {}", pattern.description),
                    rationale: format!(
                        "Pattern observed {} times with {:.0}% confidence",
                        pattern.frequency,
                        pattern.confidence * 100.0
                    ),
                    // ... other fields
                });
            }
        }

        Ok(proposals)
    }
}
```

### Custom Improvement Applicator

Implement custom improvement application:

```rust
use automation::learning::ImprovementApplicator;

pub struct CustomImprovementApplicator;

#[async_trait]
impl ImprovementApplicator for CustomImprovementApplicator {
    async fn apply(&self, proposal: &ImprovementProposal) -> Result<ApplicationResult> {
        // Custom application logic
        let resource_path = &proposal.affected_resource;

        // Read current content
        let current = std::fs::read_to_string(resource_path)?;

        // Apply changes
        let updated = apply_custom_changes(&current, proposal)?;

        // Write back
        std::fs::write(resource_path, updated)?;

        Ok(ApplicationResult {
            success: true,
            resource_path: resource_path.clone(),
            changes_applied: 1,
            timestamp: Utc::now(),
        })
    }
}
```

---

## Governance Best Practices

### Approval Workflow

**Best Practice**: Implement role-based approval

```rust
pub enum ApprovalRole {
    Admin,          // Can approve any proposal
    Lead,           // Can approve team proposals
    Developer,      // Can only view proposals
}

async fn approve_proposal_with_role(
    api: &LearningSystemAPI,
    proposal_id: &str,
    user_id: &str,
    role: ApprovalRole,
) -> Result<()> {
    match role {
        ApprovalRole::Admin => {
            api.approve_proposal(proposal_id, user_id).await?;
        }
        ApprovalRole::Lead => {
            // Check if proposal is for their team
            let proposal = api.get_proposal(proposal_id).await?;
            if is_team_proposal(&proposal, user_id) {
                api.approve_proposal(proposal_id, user_id).await?;
            }
        }
        ApprovalRole::Developer => {
            return Err("Developers cannot approve proposals".into());
        }
    }
    Ok(())
}
```

### Audit Trail Review

**Best Practice**: Regular audit trail reviews

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let api = LearningSystemAPI::new(...)?;

    // Weekly audit review
    let entries = api.get_audit_trail_range(
        &(Utc::now() - Duration::days(7)).to_rfc3339(),
        &Utc::now().to_rfc3339(),
    ).await?;

    println!("Weekly Audit Summary:");
    println!("  Total Events: {}", entries.len());

    let approved = entries.iter()
        .filter(|e| matches!(e.event_type, AuditEventType::ProposalApproved))
        .count();

    let applied = entries.iter()
        .filter(|e| matches!(e.event_type, AuditEventType::ImprovementApplied))
        .count();

    let failed = entries.iter()
        .filter(|e| matches!(e.event_type, AuditEventType::ValidationFailed))
        .count();

    println!("  Approved: {}", approved);
    println!("  Applied: {}", applied);
    println!("  Failed: {}", failed);
    println!("  Success Rate: {:.1}%", (applied as f64 / approved as f64) * 100.0);

    Ok(())
}
```

### Change Management

**Best Practice**: Document all changes

```rust
pub struct ChangeRecord {
    pub proposal_id: String,
    pub description: String,
    pub affected_resource: String,
    pub approver: String,
    pub applied_at: DateTime<Utc>,
    pub impact: String,
}

async fn record_change(
    api: &LearningSystemAPI,
    proposal: &ImprovementProposal,
    approver: &str,
) -> Result<()> {
    let record = ChangeRecord {
        proposal_id: proposal.id.clone(),
        description: proposal.description.clone(),
        affected_resource: proposal.affected_resource.clone(),
        approver: approver.to_string(),
        applied_at: Utc::now(),
        impact: proposal.expected_impact.clone(),
    };

    // Save to change log
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("CHANGE_LOG.md")?;

    writeln!(log, "## {}", record.applied_at)?;
    writeln!(log, "- **Proposal**: {}", record.proposal_id)?;
    writeln!(log, "- **Description**: {}", record.description)?;
    writeln!(log, "- **Resource**: {}", record.affected_resource)?;
    writeln!(log, "- **Approver**: {}", record.approver)?;
    writeln!(log, "- **Impact**: {}", record.impact)?;
    writeln!(log)?;

    Ok(())
}
```

---

## Performance Best Practices

### Batch Processing

**Best Practice**: Process files in batches

```rust
const BATCH_SIZE: usize = 10;

async fn extract_patterns_efficiently(
    api: &LearningSystemAPI,
    files: Vec<(String, String, String)>,
) -> Result<usize> {
    let mut total = 0;

    for batch in files.chunks(BATCH_SIZE) {
        let patterns = api.extract_patterns_batch(batch.to_vec()).await?;
        total += patterns.len();
        println!("Processed batch: {} patterns", patterns.len());
    }

    Ok(total)
}
```

### Caching

**Best Practice**: Cache extraction results

```rust
use std::collections::HashMap;

pub struct ExtractionCache {
    cache: HashMap<String, Vec<ExtractedPattern>>,
}

impl ExtractionCache {
    pub fn get_or_extract(
        &mut self,
        code: &str,
        language: &str,
        source_file: &str,
    ) -> Result<Vec<ExtractedPattern>> {
        let key = format!("{}:{}", source_file, hash(code));

        if let Some(cached) = self.cache.get(&key) {
            return Ok(cached.clone());
        }

        let patterns = api.extract_patterns(code, language, source_file).await?;
        self.cache.insert(key, patterns.clone());

        Ok(patterns)
    }
}
```

### Incremental Processing

**Best Practice**: Only process changed files

```rust
async fn extract_patterns_incremental(
    api: &LearningSystemAPI,
    last_extraction: DateTime<Utc>,
) -> Result<usize> {
    // Get only recently modified files
    let files = get_modified_files_since(last_extraction);

    println!("Processing {} modified files", files.len());

    let patterns = api.extract_patterns_batch(files).await?;

    Ok(patterns.len())
}
```

---

## Security Best Practices

### Access Control

**Best Practice**: Restrict approval permissions

```rust
pub struct ApprovalPermissions {
    pub can_approve: bool,
    pub can_reject: bool,
    pub can_apply: bool,
    pub can_view_audit: bool,
}

async fn check_permissions(
    user_id: &str,
    action: &str,
) -> Result<bool> {
    let permissions = get_user_permissions(user_id).await?;

    match action {
        "approve" => Ok(permissions.can_approve),
        "reject" => Ok(permissions.can_reject),
        "apply" => Ok(permissions.can_apply),
        "view_audit" => Ok(permissions.can_view_audit),
        _ => Ok(false),
    }
}
```

### Audit Logging

**Best Practice**: Log all sensitive operations

```rust
async fn log_sensitive_operation(
    api: &LearningSystemAPI,
    operation: &str,
    user_id: &str,
    details: &serde_json::Value,
) -> Result<()> {
    let entry = AuditLogEntry {
        event_type: AuditEventType::ProposalApproved,
        actor_id: user_id.to_string(),
        timestamp: Utc::now(),
        details: details.clone(),
        immutable: true,
    };

    api.log_audit_entry(entry).await?;

    Ok(())
}
```

### Data Validation

**Best Practice**: Validate all inputs

```rust
fn validate_proposal(proposal: &ImprovementProposal) -> Result<()> {
    if proposal.description.is_empty() {
        return Err("Description cannot be empty".into());
    }

    if proposal.confidence < 0.0 || proposal.confidence > 1.0 {
        return Err("Confidence must be between 0 and 1".into());
    }

    if proposal.frequency == 0 {
        return Err("Frequency must be greater than 0".into());
    }

    Ok(())
}
```

---

## Summary

Key takeaways:

1. **Use pattern extraction for high-volume, standardizable code**
2. **Choose configuration based on your quality/velocity needs**
3. **Handle edge cases with explicit logic**
4. **Extend with custom implementations for domain-specific needs**
5. **Implement strong governance and audit practices**
6. **Optimize for performance with batching and caching**
7. **Maintain security with access control and validation**

For more information, see:

- [API Documentation](./m3-learning-system-api.md)
- [Usage Examples](./m3-learning-system-examples.md)
- [Troubleshooting Guide](./m3-learning-system-troubleshooting.md)
