# Ricecoder Code Generation - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

The Code Generation module generates code from specifications using AI providers and templates. Implements spec-driven development with validation and review.

**CRITICAL PATH RESOLUTION REQUIREMENT**: All path resolution MUST use `ricecoder_storage::PathResolver`. No hardcoded paths are permitted. This includes:
- Steering rules loading: Use `PathResolver::resolve_project_path()` and `PathResolver::resolve_global_path()`
- Template discovery: Use `PathResolver` for template locations
- Configuration loading: Use `PathResolver` for config file locations
- Any file I/O: Use `PathResolver` to determine file locations

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                  Generation Manager                          │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Spec     │  │   Prompt    │  │    Code             │ │
│  │  Processor  │  │   Builder   │  │    Generator        │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Code     │  │   Output    │  │    Review           │ │
│  │  Validator  │  │   Writer    │  │    Engine           │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### GenerationManager

- Central coordinator for generation
- Manages generation pipeline
- Handles retries and fallbacks
- Orchestrates all components in correct order

### SpecProcessor

- Processes spec into generation context
- Extracts requirements and constraints from requirements.md
- Builds generation plan with ordered steps
- Maps requirements to generation tasks

### PromptBuilder

- Builds prompts for AI providers
- Includes context and examples
- Applies project-level steering rules and naming conventions
- Manages token budget for context inclusion
- Supports configurable model and temperature parameters

### CodeGenerator

- Generates code using configured AI provider
- Supports streaming responses
- Handles multi-file generation
- Extracts multiple files from single response
- Supports retry logic with fallbacks

### CodeValidator

- Validates generated code before writing
- Checks syntax for target language
- Runs language-specific linters (clippy for Rust, eslint for TypeScript, etc.)
- Reports all errors with file paths and line numbers
- Prevents writing if validation fails

### TemplateEngine

- Applies templates to generate code files
- Supports variable substitution with all name case variations
- Handles template discovery and caching
- Supports language-specific templates

### CodeQualityEnforcer

- Ensures generated code follows project standards
- Generates doc comments for all public types and functions
- Applies language-specific naming conventions (snake_case for Rust, camelCase for TypeScript)
- Includes error handling for fallible operations using language-native error types
- Optionally generates unit tests for public functions

### ConflictDetector

- Detects file conflicts before writing
- Computes diffs between old and new content
- Reports file paths and conflict details
- Supports multiple conflict resolution strategies (skip, overwrite, merge)

### OutputWriter

- Writes generated code to files
- Handles formatting according to language standards
- Creates pre-write backups of existing files
- Implements conflict resolution strategies
- Supports dry-run mode (preview without writing)
- Implements atomic writes (all-or-nothing)

### ReviewEngine

- Reviews generated code against spec requirements
- Checks code quality metrics
- Suggests improvements
- Provides scoring and feedback

## Data Models

```rust
pub struct GenerationRequest {
    pub spec: Spec,
    pub target: GenerationTarget,
    pub options: GenerationOptions,
    pub context: ProjectContext,
}

pub struct GenerationTarget {
    pub path: PathBuf,
    pub language: String,
    pub framework: Option<String>,
}

pub struct GenerationOptions {
    pub provider: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: usize,
    pub validate: bool,
    pub review: bool,
    pub dry_run: bool,
    pub conflict_strategy: ConflictStrategy,
}

pub enum ConflictStrategy {
    Skip,
    Overwrite,
    Merge,
    Prompt,
}

pub struct GenerationResult {
    pub files: Vec<GeneratedFile>,
    pub validation: ValidationResult,
    pub review: Option<ReviewResult>,
    pub conflicts: Vec<FileConflict>,
    pub stats: GenerationStats,
}

pub struct GeneratedFile {
    pub path: PathBuf,
    pub content: String,
    pub language: String,
    pub diff: Option<FileDiff>,
}

pub struct FileConflict {
    pub path: PathBuf,
    pub old_content: String,
    pub new_content: String,
    pub diff: FileDiff,
    pub strategy: ConflictStrategy,
}

pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationError>,
    pub warnings: Vec<ValidationWarning>,
}

pub struct ReviewResult {
    pub score: f32,
    pub suggestions: Vec<Suggestion>,
    pub issues: Vec<Issue>,
}

pub struct GenerationStats {
    pub tokens_used: usize,
    pub time_elapsed: Duration,
    pub files_generated: usize,
    pub lines_generated: usize,
    pub conflicts_detected: usize,
    pub conflicts_resolved: usize,
}

pub struct GenerationPlan {
    pub steps: Vec<GenerationStep>,
    pub dependencies: Vec<(usize, usize)>,
}

pub struct GenerationStep {
    pub id: usize,
    pub description: String,
    pub target: GenerationTarget,
    pub requirements: Vec<String>,
}
```

## Generation Pipeline

The generation pipeline executes in strict order to ensure consistent, predictable results:

```rust
impl GenerationManager {
    pub async fn generate(&self, request: GenerationRequest) -> Result<GenerationResult, GenerationError> {
        // 1. Process spec into plan
        let plan = self.spec_processor.process(&request.spec)?;
        
        // 2. Build prompts for each step (applying steering rules and context)
        let prompts = self.prompt_builder.build(&plan, &request.context)?;
        
        // 3. Generate code (using templates or AI)
        let mut files = Vec::new();
        for (step, prompt) in plan.steps.iter().zip(prompts.iter()) {
            let code = if request.options.use_templates {
                // Template-based generation with variable substitution
                self.template_engine.generate(prompt, &request.options)?
            } else {
                // AI-based generation with configured model and temperature
                self.code_generator.generate(prompt, &request.options).await?
            };
            files.push(code);
        }
        
        // 4. Enforce code quality standards
        let files = self.code_quality_enforcer.enforce(&files, &request.context)?;
        
        // 5. Validate generated code (syntax, linting, type checking)
        let validation = if request.options.validate {
            self.code_validator.validate(&files)?
        } else {
            ValidationResult::default()
        };
        
        // 6. Detect conflicts before writing
        let conflicts = self.conflict_detector.detect(&files, &request.target)?;
        
        // 7. Review generated code (optional)
        let review = if request.options.review {
            Some(self.review_engine.review(&files, &request.spec).await?)
        } else {
            None
        };
        
        // 8. Write files (unless dry-run or validation failed)
        if !request.options.dry_run && validation.valid {
            self.output_writer.write(&files, &conflicts, &request.options.conflict_strategy)?;
        }
        
        Ok(GenerationResult { 
            files, 
            validation, 
            review, 
            conflicts,
            stats 
        })
    }
}
```

**Pipeline Guarantees**:
- Spec processing happens before code generation
- Steering rules are applied during prompt building
- Validation happens before any files are written
- Conflicts are detected before writing
- Dry-run mode never modifies files
- All errors are reported with file paths and line numbers

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Spec Traceability

*For any* generated code, all code elements SHALL trace back to at least one requirement in the spec.
**Validates: Requirements 1.1, 1.2**

### Property 2: Validation Completeness

*For any* generated code, validation SHALL detect all syntax errors before writing.
**Validates: Requirements 1.4, 3.4**

### Property 3: Dry-Run Safety

*For any* dry-run generation, no files SHALL be written or modified.
**Validates: Requirements 3.1**

### Property 4: Conflict Detection

*For any* generated file that would overwrite an existing file, the system SHALL detect the conflict and compute a diff before writing.
**Validates: Requirements 1.5, 4.1**

### Property 5: Conflict Resolution Strategies

*For any* detected conflict, the system SHALL apply the selected strategy (skip, overwrite, merge) correctly and report the action taken.
**Validates: Requirements 4.2, 4.3, 4.4, 4.5**

### Property 6: Steering Rules Application

*For any* generated code, all project steering rules and naming conventions SHALL be applied to the generated output.
**Validates: Requirements 2.1, 2.3**

### Property 7: Code Quality Standards

*For any* generated code, all public types and functions SHALL include doc comments, and all fallible operations SHALL include error handling using language-native error types.
**Validates: Requirements 2.2, 2.4**

### Property 8: Pipeline Ordering

*For any* generation request, the pipeline SHALL execute in strict order: spec processing → plan generation → prompt building → code generation → validation → output writing, with no steps skipped or reordered.
**Validates: Requirements 3.1**

### Property 9: Rollback Capability

*For any* generation failure, the system SHALL support rollback to restore the previous state of all files.
**Validates: Requirements 3.5**

## Error Handling



```rust
#[derive(Debug, thiserror::Error)]
pub enum GenerationError {
    #[error("Spec processing failed: {0}")]
    SpecError(String),
    
    #[error("Prompt building failed: {0}")]
    PromptError(String),
    
    #[error("Generation failed: {0}")]
    GenerationFailed(String),
    
    #[error("Validation failed: {0:?}")]
    ValidationFailed(Vec<ValidationError>),
    
    #[error("Conflict detection failed: {0}")]
    ConflictDetectionFailed(String),
    
    #[error("Write failed: {0}")]
    WriteFailed(String),
    
    #[error("Rollback failed: {0}")]
    RollbackFailed(String),
    
    #[error("Provider error: {0}")]
    ProviderError(#[from] ProviderError),
}
```

## Rollback Strategy

When generation fails at any stage, the system SHALL support rollback:

1. **Pre-write backup**: Before writing any files, create backups of existing files that would be overwritten
2. **Atomic writes**: Write all files atomically; if any write fails, rollback all changes
3. **Backup restoration**: On failure, restore all backed-up files to their original state
4. **Error reporting**: Report which files were rolled back and why

## Testing Strategy

### Unit Tests

- Spec processing: parsing requirements, extracting constraints, building plans
- Prompt building: context inclusion, steering rules application, token budget management
- Template engine: variable substitution, name case variations, template discovery
- Code quality enforcer: doc comment generation, naming convention application, error handling patterns
- Validation: syntax checking, linting, error reporting with file paths and line numbers
- Conflict detection: diff computation, conflict identification
- Conflict resolution: strategy application (skip, overwrite, merge)
- Output writer: file writing, backup creation, atomic operations

### Property-Based Tests

- Spec traceability (Property 1)
- Validation completeness (Property 2)
- Dry-run safety (Property 3)
- Conflict detection (Property 4)
- Conflict resolution strategies (Property 5)
- Steering rules application (Property 6)
- Code quality standards (Property 7)
- Pipeline ordering (Property 8)
- Rollback capability (Property 9)

### Integration Tests

- Full generation pipeline with spec input
- Multi-file generation from single spec
- Conflict resolution workflows with different strategies
- Rollback scenarios on validation failure
- Template-based generation with variable substitution
- AI-based generation with streaming responses
- Code quality enforcement across generated files

---

## Code Reuse Strategy

The design leverages existing code from `automation/src/infrastructure/generation/`:

- **Generation engine**: Adapt existing engine for ricecoder context
- **Template rendering**: Reuse template rendering logic
- **Validation**: Adapt existing validation patterns

Key differences for ricecoder:

- Steering rules integration (project-specific)
- Conflict detection and resolution (new capability)
- Rollback support (new capability)
- Streaming support for AI responses (new capability)

---

## Dependencies

- `ricecoder-providers` - AI providers
- `ricecoder-specs` - Spec system
- `ricecoder-templates` - Templates
- `ricecoder-files` - File operations
- `ricecoder-steering` - Steering rules application

---

## Design Decisions and Rationale

### Conflict Detection as Separate Component

**Decision**: Implement `ConflictDetector` as a separate component before `OutputWriter`.

**Rationale**:

- Separates concerns: detection vs. resolution
- Enables dry-run to show conflicts without writing
- Allows user to choose strategy before any writes occur
- Supports atomic writes (all-or-nothing)

### Steering Rules in PromptBuilder

**Decision**: Apply steering rules during prompt building, not after generation.

**Rationale**:

- Guides AI generation toward compliant code
- Reduces post-generation fixes needed
- More efficient than fixing after generation
- Ensures consistency across all generated files

### Rollback Support

**Decision**: Implement pre-write backups and atomic writes.

**Rationale**:

- Protects user data from partial failures
- Enables safe retry on transient errors
- Provides clear recovery path on failure
- Meets Requirement 3.5 (rollback support)

### Multiple Conflict Strategies

**Decision**: Support skip, overwrite, merge, and prompt strategies.

**Rationale**:

- Skip: Safe default for conservative users
- Overwrite: Fast path for confident users
- Merge: Intelligent handling of changes
- Prompt: Interactive resolution for complex cases
- Meets Requirement 4 (conflict control)
