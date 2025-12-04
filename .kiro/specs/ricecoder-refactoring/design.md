# Ricecoder Refactoring Engine - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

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

The Refactoring Engine provides safe refactoring operations with impact analysis, preview, and rollback capabilities.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│         Language Configuration Loader                        │
│  - Load refactoring rules for detected language             │
│  - Load refactoring transformations                         │
│  - Fallback to generic refactoring if unconfigured          │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│                  Refactoring Manager (Language-Agnostic)     │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ Refactoring │  │   Impact    │  │    Preview          │ │
│  │   Engine    │  │   Analyzer  │  │    Generator        │ │
│  │ (Generic)   │  │ (Generic)   │  │    (Generic)        │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ Language-   │  │   Rollback  │  │    Validation       │ │
│  │ Specific    │  │   Handler   │  │    Engine           │ │
│  │ Provider    │  │             │  │                     │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### RefactoringManager - Central coordinator
### RefactoringEngine - Executes refactoring operations
### ImpactAnalyzer - Analyzes impact of refactoring
### PreviewGenerator - Generates refactoring preview
### SafetyChecker - Checks refactoring safety
### RollbackHandler - Handles rollback
### ValidationEngine - Validates refactoring results

## Data Models

```rust
pub struct Refactoring {
    pub id: String,
    pub refactoring_type: RefactoringType,
    pub target: RefactoringTarget,
    pub options: RefactoringOptions,
}

pub enum RefactoringType {
    Rename,
    Extract,
    Inline,
    Move,
    ChangeSignature,
}

pub struct RefactoringTarget {
    pub file: PathBuf,
    pub symbol: String,
    pub range: Range,
}

pub struct RefactoringConfig {
    pub language: String,
    pub rules: Vec<RefactoringRule>,
    pub transformations: Vec<RefactoringTransformation>,
    pub provider: Option<String>,  // Reference to external provider
}

pub struct RefactoringRule {
    pub name: String,
    pub pattern: String,  // Pattern to match (language-specific)
    pub refactoring_type: RefactoringType,
    pub enabled: bool,
}

pub struct RefactoringTransformation {
    pub name: String,
    pub from_pattern: String,
    pub to_pattern: String,
    pub description: String,
}

pub struct RefactoringResult {
    pub changes: Vec<FileChange>,
    pub impact: ImpactAnalysis,
    pub validation: ValidationResult,
}
```

## Correctness Properties

### Property 1: Refactoring Reversibility
*For any* refactoring, rollback SHALL restore the original state.
**Validates: Requirements 1.1, 1.2**

### Property 2: Semantic Preservation
*For any* refactoring, the code semantics SHALL be preserved.
**Validates: Requirements 2.1, 2.2**

### Property 3: Configuration-Driven Language Support
*For any* language with a configured refactoring provider, refactoring rules SHALL be applied correctly.
**Validates: Requirements 4.1, 4.2**

### Property 4: Generic Fallback for Unconfigured Languages
*For any* language without a configured refactoring provider, the system SHALL provide generic text-based refactoring.
**Validates: Requirements 4.3, 4.4**

---

## Dependencies

- `ricecoder-lsp` - Semantic analysis
- `ricecoder-files` - File operations
