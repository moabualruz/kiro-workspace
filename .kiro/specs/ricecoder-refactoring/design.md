# Ricecoder Refactoring Engine - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

---

## Overview

The Refactoring Engine provides safe refactoring operations with impact analysis, preview, and rollback capabilities.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                  Refactoring Manager                         │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ Refactoring │  │   Impact    │  │    Preview          │ │
│  │   Engine    │  │   Analyzer  │  │    Generator        │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Safety    │  │   Rollback  │  │    Validation       │ │
│  │   Checker   │  │   Handler   │  │    Engine           │ │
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

---

## Dependencies

- `ricecoder-lsp` - Semantic analysis
- `ricecoder-files` - File operations
