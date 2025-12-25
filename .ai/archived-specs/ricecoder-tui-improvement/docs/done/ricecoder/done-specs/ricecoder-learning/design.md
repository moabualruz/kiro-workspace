# Ricecoder Learning System - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder/wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder/wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

**CRITICAL PATH RESOLUTION**: All path resolution MUST use `ricecoder_storage::PathResolver`. No hardcoded paths permitted.

---

## Overview

The Learning System captures user decisions and converts them into reusable rules, enabling ricecoder to improve over time. The system supports multiple learning scopes (global, project, session), enables rule promotion across scopes, and tracks architectural intent evolution. Rules are applied to guide code generation and can be managed, validated, and shared across projects.

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                      Learning Manager                             │
│  (Central coordinator for all learning operations)                │
├──────────────────────────────────────────────────────────────────┤
│                                                                    │
│  ┌─────────────────────┐  ┌──────────────────┐                   │
│  │  Decision Logger    │  │  Rule Storage    │                   │
│  │  (Capture decisions)│  │  (Persist rules) │                   │
│  └─────────────────────┘  └──────────────────┘                   │
│           ↓                        ↑                              │
│  ┌─────────────────────┐  ┌──────────────────┐                   │
│  │ Pattern Capturer    │  │ Rule Validator   │                   │
│  │ (Extract patterns)  │  │ (Verify syntax)  │                   │
│  └─────────────────────┘  └──────────────────┘                   │
│           ↓                        ↑                              │
│  ┌─────────────────────┐  ┌──────────────────┐                   │
│  │ Rule Promoter       │  │ Conflict         │                   │
│  │ (Promote rules)     │  │ Resolver         │                   │
│  └─────────────────────┘  └──────────────────┘                   │
│           ↓                        ↑                              │
│  ┌─────────────────────┐  ┌──────────────────┐                   │
│  │ Intent Tracker      │  │ Analytics Engine │                   │
│  │ (Track evolution)   │  │ (Analyze trends) │                   │
│  └─────────────────────┘  └──────────────────┘                   │
│                                                                    │
└──────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### LearningManager
Central coordinator managing all learning operations. Orchestrates decision logging, pattern capture, rule storage, and rule application.

**Responsibilities**:
- Initialize learning system with configured scope
- Coordinate decision capture and rule creation
- Apply learned rules to guide code generation
- Manage rule lifecycle (create, update, delete, promote)
- Handle scope configuration and precedence

### DecisionLogger
Captures user decisions with full metadata for later analysis.

**Responsibilities**:
- Log decisions with timestamp, context, decision type
- Store decision history for pattern extraction
- Support decision replay for validation
- Maintain decision audit trail

### PatternCapturer
Extracts implicit patterns from repeated user decisions.

**Responsibilities**:
- Analyze decision history for repeated patterns
- Formalize patterns in structured JSON format
- Calculate pattern confidence scores
- Track pattern occurrences
- Support pattern validation against historical decisions

### RuleValidator
Verifies rule syntax, structure, and consistency before storage.

**Responsibilities**:
- Validate rule JSON schema
- Check rule syntax correctness
- Verify rule references and dependencies
- Detect rule conflicts with existing rules
- Provide clear validation error messages

### ConflictResolver
Resolves conflicts between rules using precedence rules.

**Responsibilities**:
- Apply rule precedence (project > global)
- Detect conflicting rules
- Select appropriate rule based on scope and priority
- Log conflict resolution decisions

### RulePromoter
Manages promotion of rules from project to global scope.

**Responsibilities**:
- Support rule promotion workflow
- Validate promoted rules against global rules
- Track rule versions and changes
- Maintain promotion history
- Support rule review interface

### IntentTracker
Tracks architectural intent and evolution over time.

**Responsibilities**:
- Identify architectural decisions from code patterns
- Recognize architectural evolution across versions
- Detect architectural drift
- Maintain architectural decision records
- Warn about deviations from established patterns

### AnalyticsEngine
Analyzes patterns and trends in learned rules.

**Responsibilities**:
- Track rule application metrics (usage count, success rate)
- Analyze pattern effectiveness
- Generate insights from rule usage
- Support rule export in JSON format
- Calculate confidence scores based on validation results

## Data Models

### Rule Storage Structure

```rust
pub struct Rule {
    pub id: String,
    pub scope: RuleScope,
    pub pattern: String,
    pub action: String,
    pub source: RuleSource,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: u32,
    pub confidence: f32,
    pub usage_count: u64,
    pub success_rate: f32,
    pub metadata: serde_json::Value,
}

pub enum RuleScope {
    Global,      // ~/.ricecoder/rules/
    Project,     // ./.ricecoder/rules/
    Session,     // In-memory only
}

pub enum RuleSource {
    Learned,     // Automatically captured
    Manual,      // User-defined
    Promoted,    // Promoted from project to global
}
```

### Decision Capture Structure

```rust
pub struct Decision {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub context: DecisionContext,
    pub decision_type: String,
    pub input: serde_json::Value,
    pub output: serde_json::Value,
    pub metadata: serde_json::Value,
}

pub struct DecisionContext {
    pub project_path: PathBuf,
    pub file_path: PathBuf,
    pub line_number: u32,
    pub agent_type: String,
}
```

### Pattern Structure

```rust
pub struct LearnedPattern {
    pub id: String,
    pub pattern_type: String,
    pub description: String,
    pub examples: Vec<PatternExample>,
    pub confidence: f32,
    pub occurrences: usize,
    pub created_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

pub struct PatternExample {
    pub input: serde_json::Value,
    pub output: serde_json::Value,
    pub context: serde_json::Value,
}
```

### Scope Configuration

```rust
pub struct LearningConfig {
    pub scope: RuleScope,
    pub enabled: bool,
    pub approval_required: bool,
    pub auto_promote: bool,
    pub retention_days: u32,
    pub max_rules: usize,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Decision Capture Completeness
*For any* user decision made during code generation, the Learning System SHALL capture it with complete metadata (timestamp, context, decision type, input, output).
**Validates: Requirements 1.1**

### Property 2: Rule Persistence Correctness
*For any* rule stored to a configured scope location, the rule SHALL be retrievable with identical content and metadata after storage.
**Validates: Requirements 1.3**

### Property 3: Scope Precedence Enforcement
*For any* conflicting rules in different scopes, the Learning System SHALL apply project rules over global rules when both exist.
**Validates: Requirements 2.1**

### Property 4: Rule Validation Accuracy
*For any* rule before storage, the Rule Validator SHALL verify syntax and structure, rejecting invalid rules with clear error messages.
**Validates: Requirements 2.3**

### Property 5: Pattern Extraction Consistency
*For any* set of repeated decisions, the Pattern Capturer SHALL extract identical patterns when processing the same decision history.
**Validates: Requirements 3.1, 3.2**

### Property 6: Rule Promotion Safety
*For any* rule promotion from project to global scope, the Learning System SHALL verify the promoted rule does not conflict with existing global rules.
**Validates: Requirements 4.1**

### Property 7: Confidence Score Accuracy
*For any* rule, the confidence score SHALL be updated based on validation results, increasing when rules are successfully applied and decreasing when they fail.
**Validates: Requirements 3.6**

### Property 8: Scope Configuration Isolation
*For any* learning scope configuration, rules stored in one scope SHALL not affect rules in other scopes unless explicitly promoted.
**Validates: Requirements 1.5, 1.6, 1.7**

## Error Handling

The Learning System uses explicit error types for all operations:

```rust
#[derive(Debug, thiserror::Error)]
pub enum LearningError {
    #[error("Decision capture failed: {0}")]
    DecisionCaptureFailed(String),
    
    #[error("Rule validation failed: {0}")]
    RuleValidationFailed(String),
    
    #[error("Rule storage failed: {0}")]
    RuleStorageFailed(#[from] StorageError),
    
    #[error("Pattern extraction failed: {0}")]
    PatternExtractionFailed(String),
    
    #[error("Rule promotion failed: {0}")]
    RulePromotionFailed(String),
    
    #[error("Conflict resolution failed: {0}")]
    ConflictResolutionFailed(String),
    
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    
    #[error("Path resolution failed: {0}")]
    PathResolutionFailed(String),
}
```

All errors are explicit and propagated to callers. No silent failures or generic error types.

## Testing Strategy

### Unit Testing

Unit tests verify specific components in isolation:

- **DecisionLogger**: Verify decision capture with correct metadata
- **PatternCapturer**: Verify pattern extraction from decision history
- **RuleValidator**: Verify rule validation logic and error detection
- **ConflictResolver**: Verify conflict detection and precedence application
- **RulePromoter**: Verify promotion workflow and validation
- **IntentTracker**: Verify architectural pattern detection
- **AnalyticsEngine**: Verify metric calculation and analysis

### Property-Based Testing

Property-based tests verify universal properties across all inputs:

- **Property 1**: Decision capture completeness (all decisions captured with metadata)
- **Property 2**: Rule persistence correctness (stored rules are retrievable)
- **Property 3**: Scope precedence enforcement (project rules override global)
- **Property 4**: Rule validation accuracy (invalid rules rejected)
- **Property 5**: Pattern extraction consistency (same patterns from same history)
- **Property 6**: Rule promotion safety (no conflicts after promotion)
- **Property 7**: Confidence score accuracy (scores updated correctly)
- **Property 8**: Scope configuration isolation (scopes don't interfere)

**Framework**: Use `proptest` for Rust property-based testing with minimum 100 iterations per property.

### Integration Testing

Integration tests verify component interactions:

- Decision capture → Pattern extraction → Rule creation workflow
- Rule storage → Rule retrieval → Rule application workflow
- Rule promotion → Conflict detection → Conflict resolution workflow
- Scope configuration → Rule storage location verification
- Multi-scope rule precedence application

---

## Dependencies

- `ricecoder-storage` - Rule storage and path resolution via `PathResolver`
- `ricecoder-agents` - Agent patterns inform learning
- `serde` / `serde_json` - Rule serialization
- `chrono` - Timestamp handling
- `thiserror` - Error types
- `proptest` - Property-based testing
