# Code Completion - Design

**Status**: Phase 3 - MVP Features

**Date**: December 4, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Code Completion feature provides intelligent code completion suggestions as developers type. It analyzes surrounding code context and suggests relevant completions ranked by relevance and frequency.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    User Input (Typing)                      │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│         Language Configuration Loader                        │
│  - Load completion providers for detected language          │
│  - Load completion rules and patterns                       │
│  - Fallback to generic completion if unconfigured           │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│              Completion Engine (Language-Agnostic)           │
│  ┌──────────────────────────────────────────────────────┐  │
│  │    Generic Context Analyzer                          │  │
│  │  - Text-based scope detection                        │  │
│  │  - Symbol extraction (language-agnostic)             │  │
│  │  - Pattern-based type inference                      │  │
│  │  - Language-specific analyzer (if configured)        │  │
│  └──────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────┐  │
│  │    Completion Generator (Pluggable)                  │  │
│  │  - Generic text-based suggestions                    │  │
│  │  - Language-specific provider (if configured)        │  │
│  │  - Keyword suggestions from configuration            │  │
│  │  - Snippet suggestions from configuration            │  │
│  └──────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────┐  │
│  │    Completion Ranker (Configuration-Driven)          │  │
│  │  - Relevance scoring (configurable weights)          │  │
│  │  - Frequency ranking (from usage data)               │  │
│  │  - Recency ranking (from history)                    │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│              Ghost Text Renderer                             │
│  - Display Top Suggestion                                   │
│  - Update on Context Change                                 │
│  - Accept/Dismiss Handling                                  │
└─────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Completion Engine Component

**Responsibility**: Generate and rank completion suggestions (language-agnostic with pluggable providers)

**Interface**:
```rust
pub trait CompletionEngine {
    async fn generate_completions(
        &self,
        code: &str,
        position: Position,
        language: &str,  // Generic language identifier
    ) -> Result<Vec<CompletionItem>>;
    
    async fn resolve_completion(
        &self,
        item: &CompletionItem,
    ) -> Result<CompletionItem>;
}

// Pluggable completion provider for language-specific behavior
pub trait CompletionProvider: Send + Sync {
    fn language(&self) -> &str;
    async fn generate_completions(
        &self,
        code: &str,
        position: Position,
    ) -> Result<Vec<CompletionItem>>;
}
```

### Context Analyzer Component

**Responsibility**: Analyze code context to inform completions (generic with language-specific extensions)

**Interface**:
```rust
pub trait ContextAnalyzer {
    fn analyze_context(
        &self,
        code: &str,
        position: Position,
        language: &str,
    ) -> Result<CompletionContext>;
    
    fn get_available_symbols(&self, context: &CompletionContext) -> Vec<Symbol>;
    fn infer_expected_type(&self, context: &CompletionContext) -> Option<Type>;
}

// Pluggable context analyzer for language-specific analysis
pub trait ContextAnalyzerProvider: Send + Sync {
    fn language(&self) -> &str;
    fn analyze_context(
        &self,
        code: &str,
        position: Position,
    ) -> Result<CompletionContext>;
}
```

### Completion Ranker Component

**Responsibility**: Rank completions by relevance and frequency

**Interface**:
```rust
pub trait CompletionRanker {
    fn rank_completions(
        &self,
        items: Vec<CompletionItem>,
        context: &CompletionContext,
    ) -> Vec<CompletionItem>;
    
    fn score_relevance(&self, item: &CompletionItem, context: &CompletionContext) -> f32;
    fn score_frequency(&self, item: &CompletionItem) -> f32;
}
```

## Data Models

### Core Types

```rust
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionItemKind,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub sort_text: Option<String>,
    pub filter_text: Option<String>,
    pub insert_text: String,
    pub score: f32,
}

pub enum CompletionItemKind {
    Text,
    Method,
    Function,
    Constructor,
    Field,
    Variable,
    Class,
    Interface,
    Module,
    Property,
    Unit,
    Value,
    Enum,
    Keyword,
    Snippet,
    Color,
    File,
    Reference,
    Folder,
    EnumMember,
    Constant,
    Struct,
    EventListener,
    Operator,
    TypeParameter,
}

pub struct CompletionContext {
    pub scope: Scope,
    pub available_symbols: Vec<Symbol>,
    pub expected_type: Option<Type>,
    pub prefix: String,
    pub language: String,  // Generic language identifier
}

pub struct CompletionConfig {
    pub language: String,
    pub keywords: Vec<String>,
    pub snippets: Vec<CompletionSnippet>,
    pub ranking_weights: RankingWeights,
    pub provider: Option<String>,  // Reference to external provider
}

pub struct RankingWeights {
    pub relevance: f32,
    pub frequency: f32,
    pub recency: f32,
}

pub struct GhostText {
    pub text: String,
    pub range: Range,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Completion Relevance

*For any* code context, the top-ranked completion SHALL be relevant to the context and applicable at the cursor position.

**Validates: Requirements Completion-1.1, Completion-3.1**

**Rationale**: Completions must be relevant to be useful for developers.

### Property 2: Ghost Text Accuracy

*For any* completion suggestion, the ghost text SHALL accurately represent the completion that will be inserted.

**Validates: Requirements Completion-2.1, Completion-2.2**

**Rationale**: Ghost text must accurately represent what will be inserted to avoid surprises.

### Property 3: Context-Aware Filtering

*For any* code context, completions SHALL be filtered to only include symbols available in that context.

**Validates: Requirements Completion-3.1, Completion-3.2**

**Rationale**: Suggesting unavailable symbols is confusing and incorrect.

### Property 4: Configuration-Driven Language Support

*For any* language with a configured completion provider, completions SHALL follow language-specific conventions and include language-specific suggestions.

**Validates: Requirements Completion-4.1, Completion-4.2, Completion-6.1**

**Rationale**: Language-specific behavior is driven by configuration, not hardcoded.

### Property 6: Generic Fallback for Unconfigured Languages

*For any* language without a configured completion provider, the system SHALL provide generic text-based completions.

**Validates: Requirements Completion-4.3, Completion-6.2**

**Rationale**: System must gracefully degrade for unconfigured languages.

### Property 5: Prefix Matching

*For any* typed prefix, completions SHALL be filtered to only include items matching the prefix.

**Validates: Requirements Completion-5.1, Completion-5.2**

**Rationale**: Completions must match what the user has typed.

## Error Handling

- **Context Analysis Failure**: Provide generic suggestions
- **Completion Generation Failure**: Return empty suggestions
- **Ranking Failure**: Return unranked suggestions
- **Invalid Code**: Continue providing suggestions
- **Memory Pressure**: Reduce suggestion count

## Testing Strategy

### Unit Tests

- Context analysis for each language
- Completion generation
- Completion ranking
- Ghost text rendering
- Prefix matching and filtering

### Integration Tests

- End-to-end completion workflow
- Multi-language support
- Performance under load
- Rapid typing handling

### Property-Based Tests

- **Property 1**: Completion relevance (100+ iterations)
- **Property 2**: Ghost text accuracy (100+ iterations)
- **Property 3**: Context-aware filtering (100+ iterations)
- **Property 4**: Language-specific completions (100+ iterations)
- **Property 5**: Prefix matching (100+ iterations)

### Performance Tests

- Measure completion generation time
- Measure ghost text update time
- Profile memory usage
- Test with rapid typing

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-completion/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-completion/tasks.md`
- **Main Design**: `.kiro/specs/ricecoder/design.md`
