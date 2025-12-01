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
- Central coordinator for modes
- Manages mode lifecycle
- Handles mode transitions

### ModeRegistry
- Registers available modes
- Stores mode configurations
- Provides mode discovery

### ModeSwitcher
- Handles mode switching
- Preserves context across switches
- Validates mode transitions

### ThinkMoreController
- Controls extended thinking
- Manages thinking depth
- Handles thinking timeout

### Mode Implementations
- CodeMode: Focused code generation
- AskMode: Question answering
- VibeMode: Free-form exploration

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
}
```

## Data Models

```rust
pub struct ModeContext {
    pub session: Session,
    pub project: Option<ProjectContext>,
    pub think_more: bool,
    pub custom: HashMap<String, Value>,
}

pub struct ModeResponse {
    pub content: String,
    pub actions: Vec<ModeAction>,
    pub suggestions: Vec<String>,
    pub metadata: ResponseMetadata,
}

pub enum ModeAction {
    GenerateCode { spec: String },
    ModifyFile { path: PathBuf, diff: FileDiff },
    RunCommand { command: String },
    AskQuestion { question: String },
    SuggestMode { mode: String, reason: String },
}

pub struct ModeConfig {
    pub temperature: f32,
    pub max_tokens: usize,
    pub system_prompt: String,
    pub capabilities: Vec<Capability>,
}

pub enum Capability {
    CodeGeneration,
    CodeModification,
    FileOperations,
    CommandExecution,
    QuestionAnswering,
    FreeformChat,
}

pub struct ThinkMoreConfig {
    pub enabled: bool,
    pub depth: ThinkingDepth,
    pub timeout: Duration,
}

pub enum ThinkingDepth {
    Light,    // Quick analysis
    Medium,   // Standard reasoning
    Deep,     // Extended thinking
}

pub struct ResponseMetadata {
    pub mode: String,
    pub think_more_used: bool,
    pub tokens_used: usize,
    pub duration: Duration,
}
```

## Mode Implementations

### Code Mode
```rust
pub struct CodeMode {
    config: ModeConfig,
}

impl Mode for CodeMode {
    fn id(&self) -> &str { "code" }
    fn name(&self) -> &str { "Code Mode" }
    fn description(&self) -> &str { "Focused code generation and modification" }
    
    fn system_prompt(&self) -> &str {
        "You are a code generation assistant. Focus on writing clean, 
         well-documented code that follows best practices."
    }
    
    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::CodeGeneration,
            Capability::CodeModification,
            Capability::FileOperations,
        ]
    }
}
```

### Ask Mode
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
         provide explanations when needed."
    }
    
    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::QuestionAnswering,
            Capability::FreeformChat,
        ]
    }
}
```

### Vibe Mode
```rust
pub struct VibeMode {
    config: ModeConfig,
}

impl Mode for VibeMode {
    fn id(&self) -> &str { "vibe" }
    fn name(&self) -> &str { "Vibe Mode" }
    fn description(&self) -> &str { "Free-form exploration and prototyping" }
    
    fn system_prompt(&self) -> &str {
        "You are a creative coding partner. Help explore ideas, 
         prototype quickly, and iterate on concepts."
    }
    
    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::CodeGeneration,
            Capability::FreeformChat,
            Capability::QuestionAnswering,
        ]
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Mode Switching Preservation
*For any* mode switch, session context SHALL be preserved across the transition.
**Validates: Requirements 1.1, 1.2**

### Property 2: Capability Enforcement
*For any* mode, only declared capabilities SHALL be available for use.
**Validates: Requirements 2.1, 2.2**

### Property 3: Think More Consistency
*For any* input with Think More enabled, response quality SHALL be at least as good as without.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ModeError {
    #[error("Mode not found: {0}")]
    NotFound(String),
    
    #[error("Invalid mode transition: {0} -> {1}")]
    InvalidTransition(String, String),
    
    #[error("Capability not available: {0}")]
    CapabilityNotAvailable(String),
    
    #[error("Processing failed: {0}")]
    ProcessingFailed(String),
}
```

## Testing Strategy

### Unit Tests
- Mode trait implementation tests
- Mode switching tests
- Capability tests

### Property-Based Tests
- Mode switching preservation
- Capability enforcement
- Think more consistency

### Integration Tests
- Full mode lifecycle
- Mode interaction tests

---

## Dependencies

- `ricecoder-providers` - AI providers
- `ricecoder-sessions` - Session management
