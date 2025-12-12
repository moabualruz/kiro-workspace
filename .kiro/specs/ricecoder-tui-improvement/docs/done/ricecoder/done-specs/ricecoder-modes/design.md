# Ricecoder Modes - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

---

## Overview

The Modes module provides different interaction modes (Code, Ask, Vibe) with mode-specific behaviors, prompts, and capabilities. Supports "Think More" toggle for extended reasoning.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    Mode Manager                              │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Mode     │  │   Mode      │  │    Think More       │ │
│  │  Registry   │  │   Switcher  │  │    Controller       │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│                    Mode Implementations                      │
│  ┌────────────┐  ┌────────────┐  ┌────────────────────┐    │
│  │    Code    │  │    Ask     │  │       Vibe         │    │
│  │    Mode    │  │    Mode    │  │       Mode         │    │
│  └────────────┘  └────────────┘  └────────────────────┘    │
└─────────────────────────────────────────────────────────────┘
```

## Components

### ModeManager

Central coordinator for modes with lifecycle management and transition handling.

- Manages mode lifecycle (initialization, activation, deactivation)
- Handles mode transitions with validation
- Maintains current mode state
- Coordinates with session context

### ModeRegistry

Registry for discovering and configuring available modes.

- Registers available modes (Code, Ask, Vibe)
- Stores mode configurations and metadata
- Provides mode discovery and lookup
- Validates mode availability

### ModeSwitcher

Handles mode transitions while preserving context.

- Switches between modes with validation
- Preserves session context across switches
- Validates mode transition rules
- Handles context restoration

### ThinkMoreController

Controls extended thinking capabilities.

- Enables/disables extended thinking
- Manages thinking depth levels (Light, Medium, Deep)
- Handles thinking timeout and cancellation
- Tracks thinking state and metadata

### Mode Implementations

Three primary mode implementations with distinct behaviors.

- **CodeMode**: Focused code generation and modification with file operations and test execution
- **AskMode**: Question answering without file modifications; provides code examples and guidance
- **VibeMode**: Free-form exploration with rapid iteration and spec conversion support

## Mode Trait

```rust
pub trait Mode: Send + Sync {
    /// Mode identifier
    fn id(&self) -> &str;
    
    /// Human-readable name
    fn name(&self) -> &str;
    
    /// Mode description
    fn description(&self) -> &str;
    
    /// Get system prompt for this mode
    fn system_prompt(&self) -> &str;
    
    /// Process user input in this mode
    async fn process(&self, input: &str, context: &ModeContext) -> Result<ModeResponse, ModeError>;
    
    /// Get mode-specific capabilities
    fn capabilities(&self) -> Vec<Capability>;
    
    /// Get mode configuration
    fn config(&self) -> &ModeConfig;
    
    /// Validate if operation is allowed in this mode
    fn can_execute(&self, operation: &Operation) -> bool;
    
    /// Get mode-specific constraints
    fn constraints(&self) -> ModeConstraints;
}
```

## Data Models

```rust
pub struct ModeContext {
    pub session: Session,
    pub project: Option<ProjectContext>,
    pub think_more: bool,
    pub think_more_config: ThinkMoreConfig,
    pub conversation_history: Vec<Message>,
    pub custom: HashMap<String, Value>,
}

pub struct ModeResponse {
    pub content: String,
    pub actions: Vec<ModeAction>,
    pub suggestions: Vec<String>,
    pub metadata: ResponseMetadata,
    pub summary: Option<String>,  // Summary of changes for Code Mode
}

pub enum ModeAction {
    GenerateCode { spec: String },
    ModifyFile { path: PathBuf, diff: FileDiff },
    RunCommand { command: String },
    RunTests { paths: Vec<PathBuf> },
    ValidateQuality { paths: Vec<PathBuf> },
    AskQuestion { question: String },
    SuggestMode { mode: String, reason: String },
    DisplayThinking { content: String },  // For Think More
}

pub struct ModeConfig {
    pub temperature: f32,
    pub max_tokens: usize,
    pub system_prompt: String,
    pub capabilities: Vec<Capability>,
    pub constraints: ModeConstraints,
}

pub struct ModeConstraints {
    pub allow_file_operations: bool,
    pub allow_command_execution: bool,
    pub allow_code_generation: bool,
    pub require_specs: bool,
    pub auto_think_more_threshold: Option<ComplexityLevel>,
}

pub enum Capability {
    CodeGeneration,
    CodeModification,
    FileOperations,
    CommandExecution,
    TestExecution,
    QualityValidation,
    QuestionAnswering,
    FreeformChat,
    SpecConversion,
}

pub enum Operation {
    GenerateCode,
    ModifyFile,
    ExecuteCommand,
    RunTests,
    ValidateQuality,
    AnswerQuestion,
}

pub struct ThinkMoreConfig {
    pub enabled: bool,
    pub depth: ThinkingDepth,
    pub timeout: Duration,
    pub auto_enable: bool,
}

pub enum ThinkingDepth {
    Light,    // Quick analysis
    Medium,   // Standard reasoning
    Deep,     // Extended thinking
}

pub enum ComplexityLevel {
    Simple,
    Moderate,
    Complex,
}

pub struct ResponseMetadata {
    pub mode: String,
    pub think_more_used: bool,
    pub thinking_content: Option<String>,
    pub tokens_used: usize,
    pub duration: Duration,
    pub changes_summary: Option<ChangeSummary>,
}

pub struct ChangeSummary {
    pub files_created: usize,
    pub files_modified: usize,
    pub tests_run: usize,
    pub tests_passed: usize,
    pub quality_issues: Vec<String>,
}

pub struct Message {
    pub role: MessageRole,
    pub content: String,
    pub timestamp: SystemTime,
}

pub enum MessageRole {
    User,
    Assistant,
    System,
}
```

## Mode Implementations

### Code Mode

Focused code generation and modification with full execution capabilities.

```rust
pub struct CodeMode {
    config: ModeConfig,
    test_runner: TestRunner,
    quality_validator: QualityValidator,
}

impl Mode for CodeMode {
    fn id(&self) -> &str { "code" }
    fn name(&self) -> &str { "Code Mode" }
    fn description(&self) -> &str { "Focused code generation and modification" }
    
    fn system_prompt(&self) -> &str {
        "You are a code generation assistant. Focus on writing clean, 
         well-documented code that follows best practices and workspace standards."
    }
    
    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::CodeGeneration,
            Capability::CodeModification,
            Capability::FileOperations,
            Capability::CommandExecution,
            Capability::TestExecution,
            Capability::QualityValidation,
        ]
    }
    
    fn can_execute(&self, operation: &Operation) -> bool {
        matches!(operation, 
            Operation::GenerateCode 
            | Operation::ModifyFile 
            | Operation::ExecuteCommand
            | Operation::RunTests
            | Operation::ValidateQuality
        )
    }
    
    fn constraints(&self) -> ModeConstraints {
        ModeConstraints {
            allow_file_operations: true,
            allow_command_execution: true,
            allow_code_generation: true,
            require_specs: false,
            auto_think_more_threshold: Some(ComplexityLevel::Complex),
        }
    }
}
```

**Behavior**:
- Activates code execution capabilities when selected
- Creates and modifies files according to specifications
- Runs tests to verify correctness
- Validates code quality against workspace standards
- Provides summary of all changes made

### Ask Mode

Question answering and explanations without file modifications.

```rust
pub struct AskMode {
    config: ModeConfig,
}

impl Mode for AskMode {
    fn id(&self) -> &str { "ask" }
    fn name(&self) -> &str { "Ask Mode" }
    fn description(&self) -> &str { "Question answering and explanations" }
    
    fn system_prompt(&self) -> &str {
        "You are a helpful assistant. Answer questions clearly and 
         provide explanations when needed. Include code examples in responses."
    }
    
    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::QuestionAnswering,
            Capability::FreeformChat,
        ]
    }
    
    fn can_execute(&self, operation: &Operation) -> bool {
        matches!(operation, Operation::AnswerQuestion)
    }
    
    fn constraints(&self) -> ModeConstraints {
        ModeConstraints {
            allow_file_operations: false,
            allow_command_execution: false,
            allow_code_generation: false,
            require_specs: false,
            auto_think_more_threshold: None,
        }
    }
}
```

**Behavior**:
- Restricts operations to question answering only
- Does not modify any files
- Provides code examples within responses
- Suggests approaches without executing them
- Preserves session context across mode switches

### Vibe Mode

Free-form exploration and rapid prototyping without formal specifications.

```rust
pub struct VibeMode {
    config: ModeConfig,
    spec_converter: SpecConverter,
}

impl Mode for VibeMode {
    fn id(&self) -> &str { "vibe" }
    fn name(&self) -> &str { "Vibe Mode" }
    fn description(&self) -> &str { "Free-form exploration and prototyping" }
    
    fn system_prompt(&self) -> &str {
        "You are a creative coding partner. Help explore ideas, 
         prototype quickly, and iterate on concepts. Bypass formal specifications."
    }
    
    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::CodeGeneration,
            Capability::CodeModification,
            Capability::FileOperations,
            Capability::FreeformChat,
            Capability::QuestionAnswering,
            Capability::SpecConversion,
        ]
    }
    
    fn can_execute(&self, operation: &Operation) -> bool {
        matches!(operation, 
            Operation::GenerateCode 
            | Operation::ModifyFile 
            | Operation::AnswerQuestion
        )
    }
    
    fn constraints(&self) -> ModeConstraints {
        ModeConstraints {
            allow_file_operations: true,
            allow_command_execution: false,
            allow_code_generation: true,
            require_specs: false,
            auto_think_more_threshold: None,
        }
    }
}
```

**Behavior**:
- Bypasses formal specification requirements
- Generates code directly from natural language descriptions
- Supports rapid changes without formal review cycles
- Supports converting Vibe Mode projects to spec-driven development
- Displays warnings about limitations and best practices

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Mode Capability Activation
*For any* mode selection, the activated capabilities SHALL exactly match the declared capabilities for that mode.
**Validates: Requirements 1.1, 2.1, 3.1**

**Rationale**: When a mode is selected, the system must activate only the capabilities declared for that mode. This ensures Code Mode has execution capabilities, Ask Mode restricts to Q&A, and Vibe Mode allows rapid iteration.

### Property 2: Ask Mode File Protection
*For any* operation in Ask Mode, file modification operations SHALL be rejected and no files SHALL be modified.
**Validates: Requirements 2.2**

**Rationale**: Ask Mode must guarantee that no files are modified, regardless of user input. This is a critical safety property that prevents accidental changes.

### Property 3: Mode Context Preservation
*For any* mode switch, all session context (conversation history, project state, user preferences) SHALL be preserved and accessible after the switch.
**Validates: Requirements 2.5**

**Rationale**: Users expect their conversation and context to persist when switching modes. This property ensures no data loss during transitions.

### Property 4: Code Mode Execution Pipeline
*For any* code generation in Code Mode, the system SHALL execute the following pipeline: generate code → create/modify files → run tests → validate quality → provide summary.
**Validates: Requirements 1.2, 1.3, 1.4, 1.5**

**Rationale**: Code Mode must follow a complete execution pipeline to ensure generated code is correct and meets quality standards.

### Property 5: Vibe Mode Spec Bypass
*For any* code generation in Vibe Mode, the system SHALL accept natural language input without requiring formal specifications.
**Validates: Requirements 3.1, 3.2**

**Rationale**: Vibe Mode enables rapid prototyping by bypassing formal spec requirements, allowing developers to iterate quickly.

### Property 6: Vibe Mode Warnings
*For any* response in Vibe Mode, the system SHALL include warnings about limitations and best practices.
**Validates: Requirements 3.5**

**Rationale**: Users must be aware of Vibe Mode limitations to make informed decisions about when to use it.

### Property 7: Think More Activation
*For any* task with Think More enabled, the system SHALL activate extended thinking and include thinking content in the response.
**Validates: Requirements 4.1, 4.2**

**Rationale**: When Think More is enabled, the system must provide extended reasoning and make the thinking process visible to users.

### Property 8: Think More Configuration
*For any* task, Think More settings SHALL be configurable per-task and SHALL override global settings.
**Validates: Requirements 4.3**

**Rationale**: Users must be able to control Think More on a per-task basis for fine-grained control over reasoning depth.

### Property 9: Think More Auto-Enable
*For any* task with complexity level >= threshold, the system SHALL automatically enable Think More if auto-enable is configured.
**Validates: Requirements 4.5**

**Rationale**: Complex tasks benefit from extended thinking; automatic enablement improves response quality without user intervention.

### Property 10: Think More Performance Trade-off
*For any* task with Think More enabled, processing duration SHALL be greater than without Think More, and response quality SHALL be improved.
**Validates: Requirements 4.4**

**Rationale**: Think More trades increased processing time for improved quality; this property validates that trade-off is real.

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ModeError {
    #[error("Mode not found: {0}")]
    NotFound(String),
    
    #[error("Invalid mode transition: {0} -> {1}")]
    InvalidTransition(String, String),
    
    #[error("Capability not available in {mode}: {capability}")]
    CapabilityNotAvailable { mode: String, capability: String },
    
    #[error("Operation not allowed in {mode}: {operation}")]
    OperationNotAllowed { mode: String, operation: String },
    
    #[error("File operation blocked in Ask Mode")]
    FileOperationBlocked,
    
    #[error("Processing failed: {0}")]
    ProcessingFailed(String),
    
    #[error("Think More timeout after {0}ms")]
    ThinkMoreTimeout(u64),
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Session context error: {0}")]
    ContextError(String),
}
```

**Error Handling Strategy**:
- All errors are explicit and include context
- File operation errors in Ask Mode are caught and reported
- Think More timeouts are handled gracefully with fallback to standard processing
- Configuration errors are caught at initialization
- Session context errors prevent mode switches to maintain consistency

## Testing Strategy

### Unit Tests

- Mode trait implementation for each mode (Code, Ask, Vibe)
- Mode switching validation and error cases
- Capability enforcement and operation validation
- Think More configuration and auto-enable logic
- Error handling for all error types
- Context preservation during mode switches

### Property-Based Tests

Each property must be implemented as a property-based test with minimum 100 iterations:

- **Property 1**: Mode Capability Activation - verify capabilities match mode selection
- **Property 2**: Ask Mode File Protection - verify file operations are blocked
- **Property 3**: Mode Context Preservation - verify context survives mode switches
- **Property 4**: Code Mode Execution Pipeline - verify complete pipeline execution
- **Property 5**: Vibe Mode Spec Bypass - verify natural language acceptance
- **Property 6**: Vibe Mode Warnings - verify warnings are included
- **Property 7**: Think More Activation - verify thinking is enabled and visible
- **Property 8**: Think More Configuration - verify per-task configuration works
- **Property 9**: Think More Auto-Enable - verify auto-enable based on complexity
- **Property 10**: Think More Performance Trade-off - verify duration and quality trade-off

### Integration Tests

- Full mode lifecycle (initialization → selection → operation → switch)
- Mode interaction with session management
- Mode interaction with AI providers
- Think More integration with provider
- Error recovery and fallback behavior
- Context preservation across multiple mode switches

### Test Generators

- Random mode selections and operations
- Random session contexts with varying complexity
- Random Think More configurations
- Random task complexity levels
- Random file operation attempts in Ask Mode

---

## Dependencies

- `ricecoder-providers` - AI providers for extended thinking
- `ricecoder-sessions` - Session management and context preservation
- `ricecoder-cli` - CLI interface for mode switching
- `ricecoder-agents` - Agent behavior and mode-specific implementations
