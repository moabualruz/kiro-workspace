# Ricecoder Code Generation - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

The Code Generation module generates code from specifications using AI providers and templates. Implements spec-driven development with validation and review.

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

### SpecProcessor
- Processes spec into generation context
- Extracts requirements and constraints
- Builds generation plan

### PromptBuilder
- Builds prompts for AI providers
- Includes context and examples
- Applies steering rules

### CodeGenerator
- Generates code using AI
- Supports streaming
- Handles multi-file generation

### CodeValidator
- Validates generated code
- Checks syntax
- Runs linters

### OutputWriter
- Writes generated code to files
- Handles formatting
- Creates backups

### ReviewEngine
- Reviews generated code
- Suggests improvements
- Checks against spec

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
}

pub struct GenerationResult {
    pub files: Vec<GeneratedFile>,
    pub validation: ValidationResult,
    pub review: Option<ReviewResult>,
    pub stats: GenerationStats,
}

pub struct GeneratedFile {
    pub path: PathBuf,
    pub content: String,
    pub language: String,
    pub diff: Option<FileDiff>,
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

```rust
impl GenerationManager {
    pub async fn generate(&self, request: GenerationRequest) -> Result<GenerationResult, GenerationError> {
        // 1. Process spec into plan
        let plan = self.spec_processor.process(&request.spec)?;
        
        // 2. Build prompts for each step
        let prompts = self.prompt_builder.build(&plan, &request.context)?;
        
        // 3. Generate code
        let mut files = Vec::new();
        for (step, prompt) in plan.steps.iter().zip(prompts.iter()) {
            let code = self.code_generator.generate(prompt, &request.options).await?;
            files.push(code);
        }
        
        // 4. Validate generated code
        let validation = if request.options.validate {
            self.code_validator.validate(&files)?
        } else {
            ValidationResult::default()
        };
        
        // 5. Review generated code
        let review = if request.options.review {
            Some(self.review_engine.review(&files, &request.spec).await?)
        } else {
            None
        };
        
        // 6. Write files (unless dry-run)
        if !request.options.dry_run {
            self.output_writer.write(&files)?;
        }
        
        Ok(GenerationResult { files, validation, review, stats })
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Spec Traceability
*For any* generated code, all code elements SHALL trace back to at least one requirement in the spec.
**Validates: Requirements 1.1, 1.2**

### Property 2: Validation Completeness
*For any* generated code, validation SHALL detect all syntax errors before writing.
**Validates: Requirements 2.1, 2.2**

### Property 3: Dry-Run Safety
*For any* dry-run generation, no files SHALL be written or modified.
**Validates: Requirements 3.1**

---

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
    
    #[error("Write failed: {0}")]
    WriteFailed(String),
    
    #[error("Provider error: {0}")]
    ProviderError(#[from] ProviderError),
}
```

## Testing Strategy

### Unit Tests
- Spec processing tests
- Prompt building tests
- Validation tests

### Property-Based Tests
- Spec traceability
- Validation completeness
- Dry-run safety

### Integration Tests
- Full generation pipeline
- Multi-file generation

---

## Dependencies

- `ricecoder-providers` - AI providers
- `ricecoder-specs` - Spec system
- `ricecoder-templates` - Templates
- `ricecoder-files` - File operations

---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder.wiki/Code-Generation.md`

**Structure**:
- Overview of code generation feature
- Key capabilities (spec-driven generation, validation, review)
- How to use (basic and advanced examples)
- Configuration options
- Practical examples
- Troubleshooting section
- Related links

### Documentation Updates

**Development Roadmap** (`projects/ricecoder.wiki/Development-Roadmap.md`):
- Mark feature as complete (✅)
- Update status from 📋 Planned to ✅ Complete
- Update timeline if needed
- Add link to feature guide

**Project Status** (`projects/ricecoder.wiki/Project-Status.md`):
- Update feature status table
- Update metrics and statistics
- Update success criteria

**Home Page** (`projects/ricecoder.wiki/Home.md`):
- Add link to feature guide in Phase 2 section
- Update latest news if applicable

**Main README** (`projects/ricecoder/README.md`):
- Update development status
- Update feature checklist
- Update phase completion info

### Documentation Standards

- All pages must follow consistent formatting
- All pages must have navigation links
- All pages must have last updated date
- All code examples must be correct and runnable
- All links must be valid and use relative paths
- All pages must include troubleshooting section
