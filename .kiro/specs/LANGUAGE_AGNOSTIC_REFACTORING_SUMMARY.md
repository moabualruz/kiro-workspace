# Language-Agnostic, Configuration-Driven Architecture Refactoring

**Date**: December 4, 2025

**Status**: Requirements and Design Updated

**Scope**: ricecoder-lsp, ricecoder-completion, ricecoder-refactoring

---

## Overview

All ricecoder feature specs have been updated to follow a **language-agnostic, configuration-driven architecture** instead of hardcoding support for specific languages (Rust, TypeScript, Python).

### Key Principle

**Generic First, Language-Specific Second**: The system provides generic, language-agnostic functionality by default. Language-specific behavior is added through:
- **Configuration files** (YAML/JSON) that define language rules, patterns, and transformations
- **Pluggable providers** that implement language-specific logic
- **Hot-reload support** to add/modify language support without restarting

---

## Changes Made

### 1. ricecoder-lsp (LSP Integration)

#### Requirements Updated

**Requirement 2: Semantic Analysis (Language-Agnostic)**
- Changed from: "support multiple languages (Rust, TypeScript, Python)"
- Changed to: "support any language via configuration-driven parser plugins"
- Added: Fallback to basic text-based analysis for unconfigured languages

**Requirement 3: Diagnostics and Code Actions (Configuration-Driven)**
- Changed from: Hardcoded language-specific rules
- Changed to: Configuration-driven rule engines
- Added: Generic diagnostics for unconfigured languages

**Requirement 5: Configuration-Driven Language Support** (NEW)
- Load parser plugins from configuration
- Load diagnostic rules from configuration
- Load code action transformations from configuration
- Support hot-reload without server restart

**Requirement 6: Language Configuration Management** (NEW)
- Read language definitions from YAML/JSON configuration files
- Validate language configuration
- Support parser plugin references
- Support diagnostic rule definitions
- Support code action transformation definitions

#### Design Updated

**Architecture**: Added configuration loader layer that loads language-specific plugins and rules before semantic analysis

**Components**:
- `SemanticAnalyzerProvider` trait for language-specific analyzers
- `DiagnosticsProvider` trait for language-specific diagnostic rules
- `CodeActionProvider` trait for language-specific transformations
- `LanguageConfig` struct for language definitions
- `DiagnosticRule` struct for pattern-based rules
- `CodeActionTemplate` struct for transformation templates

**Properties**:
- Property 6: Configuration-driven multi-language support
- Property 7: Generic fallback for unconfigured languages

#### Tasks Updated

**New Task 10: Refactor for Language-Agnostic, Configuration-Driven Architecture**
- 10.1: Refactor semantic analyzer to use pluggable providers
- 10.2: Refactor diagnostics engine to use configuration-driven rules
- 10.3: Refactor code actions to use configuration-driven transformations
- 10.4: Create language configuration schema and examples
- 10.5: Update LSP server to load and manage language configurations
- 10.6: Write property tests for configuration-driven behavior
- 10.7: Update integration tests
- 10.8: Update documentation
- 10.9: Final checkpoint

---

### 2. ricecoder-completion (Code Completion)

#### Requirements Updated

**Requirement 4: Configuration-Driven Language-Specific Completions** (REVISED)
- Changed from: Hardcoded Rust, TypeScript, Python completions
- Changed to: Configuration-driven completion providers
- Added: Generic text-based completions for unconfigured languages

**Requirement 6: Completion Configuration Management** (NEW)
- Read completion definitions from configuration files
- Validate completion configuration
- Support completion provider references
- Support completion pattern definitions
- Support ranking rule definitions

#### Design Updated

**Architecture**: Added configuration loader layer for language-specific completion providers

**Components**:
- `CompletionProvider` trait for language-specific providers
- `ContextAnalyzerProvider` trait for language-specific context analysis
- `CompletionConfig` struct for language definitions
- `RankingWeights` struct for configurable ranking

**Properties**:
- Property 4: Configuration-driven language support
- Property 6: Generic fallback for unconfigured languages

#### Tasks Updated

**Task 1.1**: Updated to include language-agnostic architecture with configuration support

---

### 3. ricecoder-refactoring (Refactoring Engine)

#### Requirements Updated

**Requirement 4: Configuration-Driven Language Support for Refactoring** (NEW)
- Read refactoring rules from configuration files
- Validate refactoring configuration
- Support language-specific refactoring rules
- Provide generic text-based refactoring for unconfigured languages
- Support configuration hot-reload

#### Design Updated

**Architecture**: Added configuration loader layer for language-specific refactoring rules

**Components**:
- `RefactoringConfig` struct for language definitions
- `RefactoringRule` struct for pattern-based rules
- `RefactoringTransformation` struct for transformations

**Properties**:
- Property 3: Configuration-driven language support
- Property 4: Generic fallback for unconfigured languages

#### Tasks Updated

**Task 1**: Updated to include language-agnostic architecture with configuration support

---

## Configuration-Driven Architecture Pattern

All three features now follow this pattern:

```
┌─────────────────────────────────────────────────────────────┐
│         Language Configuration Loader                        │
│  - Load language definitions from YAML/JSON                 │
│  - Load parser/analyzer plugins                             │
│  - Load rules and transformations                           │
│  - Validate configuration                                   │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│    Generic Engine (Language-Agnostic)                        │
│  - Works with any language via configuration                │
│  - Provides fallback for unconfigured languages             │
│  - Supports pluggable providers for language-specific logic │
└─────────────────────────────────────────────────────────────┘
```

### Key Benefits

1. **Extensibility**: Add support for new languages without code changes
2. **Flexibility**: Customize behavior per language through configuration
3. **Maintainability**: Language-specific logic is isolated in configuration
4. **Scalability**: Support unlimited languages through configuration
5. **Hot-Reload**: Change language support without restarting server

---

## Configuration File Format

All features use YAML/JSON configuration files:

```yaml
# Language configuration example
language: rust
file_extensions:
  - .rs
  - .toml

# For LSP
parser_plugin: tree-sitter-rust
diagnostic_rules:
  - name: unused_variable
    pattern: "let \\w+ ="
    severity: warning
    message: "Unused variable"
    fix_template: "// TODO: remove unused variable"

# For Completion
completion_keywords:
  - fn
  - struct
  - impl
  - trait
completion_snippets:
  - label: "fn"
    insert_text: "fn ${1:name}() {\n    ${0}\n}"

# For Refactoring
refactoring_rules:
  - name: rename_function
    pattern: "fn \\w+"
    refactoring_type: Rename
```

---

## Implementation Roadmap

### Phase 1: LSP Integration (Current)
- Refactor LSP to use configuration-driven architecture
- Create language configuration schema
- Implement configuration loader
- Add property tests for configuration-driven behavior

### Phase 2: Code Completion
- Refactor completion engine to use pluggable providers
- Create completion configuration schema
- Implement configuration-driven ranking

### Phase 3: Refactoring Engine
- Refactor refactoring engine to use configuration-driven rules
- Create refactoring configuration schema
- Implement configuration-driven transformations

---

## Success Criteria

- [ ] All three features support any language through configuration
- [ ] Generic fallback works for unconfigured languages
- [ ] Configuration files can be added/modified without code changes
- [ ] Hot-reload works without server restart
- [ ] All existing tests pass with new architecture
- [ ] New property tests validate configuration-driven behavior
- [ ] Documentation explains how to add new language support
- [ ] Example configurations provided for common languages

---

## Related Documents

- `.kiro/specs/ricecoder-lsp/requirements.md` - Updated LSP requirements
- `.kiro/specs/ricecoder-lsp/design.md` - Updated LSP design
- `.kiro/specs/ricecoder-lsp/tasks.md` - Added refactoring tasks (Task 10)
- `.kiro/specs/ricecoder-completion/requirements.md` - Updated completion requirements
- `.kiro/specs/ricecoder-completion/design.md` - Updated completion design
- `.kiro/specs/ricecoder-completion/tasks.md` - Updated completion tasks
- `.kiro/specs/ricecoder-refactoring/requirements.md` - Updated refactoring requirements
- `.kiro/specs/ricecoder-refactoring/design.md` - Updated refactoring design
- `.kiro/specs/ricecoder-refactoring/tasks.md` - Updated refactoring tasks

---

## Next Steps

1. **Review**: User reviews and approves the updated requirements and design
2. **Implementation**: Execute refactoring tasks starting with LSP (Task 10)
3. **Testing**: Ensure all property tests pass with new architecture
4. **Documentation**: Create language configuration guides
5. **Examples**: Provide example configurations for common languages

---

*Last updated: December 4, 2025*
