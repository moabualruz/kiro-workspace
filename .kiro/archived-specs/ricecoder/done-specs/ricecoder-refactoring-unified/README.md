# Ricecoder Refactoring Engine - Unified Specification

**Status**: ACTIVE - Ready for Implementation

**Date**: December 4, 2025

**Phase**: Post-MVP (Phase 2)

**Architecture**: Language-Agnostic, Configuration-Driven, Storage-Integrated

---

## Overview

This unified specification combines the Ricecoder Refactoring Engine feature with the Architecture Refactoring requirements. It defines a comprehensive approach to implementing safe, automated code refactoring with impact analysis and rollback capabilities, while establishing unified architecture standards for all ricecoder features.

---

## What's Included

This specification consists of three documents:

### 1. Requirements (`requirements.md`)

Defines all functional and non-functional requirements for the refactoring engine:

- **REF-0**: Code Reusability Across Ricecoder Crates
- **REF-1**: Impact Analysis Engine
- **REF-2**: Safe Refactoring Execution
- **REF-3**: Refactoring Patterns
- **REF-4**: Configuration-Driven Language Support
- **REF-5**: Storage Integration
- **REF-6**: Module Organization and Documentation

**Key Features**:
- Language-agnostic architecture with configuration-driven language support
- Safe refactoring with automatic rollback
- Impact analysis with dependency tracking
- Storage integration with configuration hierarchy
- Rust module organization standards
- Centralized wiki documentation

### 2. Design (`design.md`)

Defines the architecture and implementation approach:

- **Architecture Overview**: Multi-layer architecture with storage integration
- **Module Organization**: Rust module structure with proper re-exports
- **Data Models**: Core types for refactoring, configuration, and impact analysis
- **Provider Trait**: Language-specific provider interface
- **Configuration Hierarchy**: Priority order for configuration sources
- **Storage Integration**: Resource types and configuration loading
- **Error Handling**: Explicit error types with context
- **Correctness Properties**: Formal properties for validation
- **Performance Considerations**: Caching, optimization, and targets
- **Testing Strategy**: Unit, integration, and property tests

### 3. Tasks (`tasks.md`)

Provides detailed implementation plan with 11 phases:

1. **Core Infrastructure** (2-3 hours): Language-agnostic foundation
2. **Storage Integration** (2-3 hours): Centralized configuration management
3. **Impact Analysis** (3-4 hours): Dependency tracking and risk assessment
4. **Refactoring Engine** (4-5 hours): Safe refactoring execution
5. **Preview Generation** (3-4 hours): Diff generation and visualization
6. **Safety and Rollback** (3-4 hours): Automatic backup and restore
7. **Validation Engine** (2-3 hours): Test execution and validation
8. **Refactoring Patterns** (2-3 hours): Reusable pattern support
9. **Module Organization** (1-2 hours): Rust standards compliance
10. **Integration and Testing** (3-4 hours): End-to-end testing
11. **Final Checkpoint** (1-2 hours): Quality verification

**Total Estimated Duration**: 23-33 hours

---

## Key Principles

### 1. Language-Agnostic by Default

All refactoring functionality is language-agnostic. Language-specific behavior is provided through:
- Pluggable providers implementing `RefactoringProvider` trait
- Configuration files defining language-specific rules
- Graceful fallback to generic text-based refactoring

### 2. Configuration-Driven Architecture

Language support is defined in configuration files, not hardcoded:
- YAML/JSON configuration files for each language
- Configuration hierarchy: Runtime → Project → User → Built-in → Fallback
- Hot-reload support without application restart
- Easy to add new languages without code changes

### 3. Storage Integration

All configuration uses centralized storage system:
- `ricecoder-storage` crate for path resolution
- `StorageManager` trait for configuration loading
- `PathResolver` for cross-platform compatibility
- Consistent with all other ricecoder features

### 4. Rust Module Organization

Follows workspace standards:
- `mod.rs` files with proper re-exports
- Clean public APIs
- Proper module hierarchy
- Clear separation of concerns

### 5. Centralized Documentation

All documentation lives in wiki:
- `projects/ricecoder.wiki/Refactoring-Engine.md` - Main guide
- `projects/ricecoder.wiki/Refactoring-Configuration.md` - Configuration guide
- `projects/ricecoder.wiki/Refactoring-Architecture.md` - Architecture documentation
- `projects/ricecoder.wiki/Refactoring-Patterns.md` - Pattern guide

### 6. Safe Refactoring

Refactoring is safe by design:
- Automatic backups before refactoring
- Atomic operations
- Automatic rollback on failure
- Test execution after refactoring
- Impact analysis before execution

---

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│         Language Configuration Loader                        │
│  - Load refactoring rules for detected language             │
│  - Load refactoring transformations                         │
│  - Fallback to generic refactoring if unconfigured          │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│              Storage Integration Layer                       │
│  - StorageManager for path resolution                       │
│  - PathResolver for cross-platform paths                    │
│  - Configuration hierarchy management                       │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│            Refactoring Manager (Language-Agnostic)          │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Refactoring  │  │   Impact     │  │    Preview       │  │
│  │   Engine     │  │   Analyzer   │  │    Generator     │  │
│  │ (Generic)    │  │ (Generic)    │  │    (Generic)     │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Language-    │  │   Rollback   │  │    Validation    │  │
│  │ Specific     │  │   Handler    │  │    Engine        │  │
│  │ Provider     │  │              │  │                  │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

---

## Configuration Example

```yaml
language: rust
extensions:
  - .rs
parser_plugin: tree-sitter-rust

rules:
  - name: "unused_variable"
    pattern: "let \\w+ = .*;"
    refactoring_type: "remove"
    enabled: true

transformations:
  - name: "rename_function"
    from_pattern: "fn old_name"
    to_pattern: "fn new_name"
    description: "Rename function from old_name to new_name"

  - name: "extract_method"
    from_pattern: "// Extract this block"
    to_pattern: "self.extracted_method()"
    description: "Extract code block into separate method"
```

---

## Correctness Properties

The specification defines four formal correctness properties:

### Property 1: Refactoring Reversibility
For any refactoring, rollback SHALL restore the original state.

### Property 2: Semantic Preservation
For any refactoring, the code semantics SHALL be preserved.

### Property 3: Configuration-Driven Language Support
For any language with a configured refactoring provider, refactoring rules SHALL be applied correctly.

### Property 4: Generic Fallback for Unconfigured Languages
For any language without a configured refactoring provider, the system SHALL provide generic text-based refactoring.

---

## Implementation Approach

### Phase 1-2: Foundation (4-6 hours)
- Create crate structure
- Implement core data models
- Integrate with storage system
- Set up configuration loading

### Phase 3-5: Core Features (10-13 hours)
- Implement impact analysis
- Implement refactoring engine
- Implement preview generation
- Implement safety and rollback

### Phase 6-8: Polish (5-8 hours)
- Implement validation engine
- Implement refactoring patterns
- Organize modules
- Move documentation to wiki

### Phase 9-11: Integration (7-10 hours)
- Integrate with ricecoder
- Write comprehensive tests
- Performance optimization
- Final verification

---

## Success Criteria

- [ ] Impact analysis engine is fully functional
- [ ] Safe refactoring execution with rollback works
- [ ] Refactoring patterns are reusable and customizable
- [ ] Configuration-driven language support is fully functional
- [ ] Storage integration is complete
- [ ] Module organization follows Rust standards
- [ ] Documentation is complete in wiki
- [ ] Graceful degradation works for unconfigured languages
- [ ] Language configuration can be added/modified without code changes
- [ ] Performance targets are met (< 2s for impact analysis, < 1s for preview)
- [ ] All tests pass (unit, integration, property-based)
- [ ] Zero clippy warnings
- [ ] Backward compatibility maintained

---

## Related Specifications

- **LSP Integration**: `.kiro/specs/ricecoder-lsp/` - Code analysis and understanding
- **Code Completion**: `.kiro/specs/ricecoder-completion/` - Completion engine
- **Architecture Refactoring**: `.kiro/specs/ricecoder-refactoring-architecture/` - Architecture standards for all features

---

## Related Steering Documents

- **Architecture Standards**: `.kiro/steering/architecture-standards.md`
- **Module Organization**: `.kiro/steering/rust-module-organization.md`
- **Configuration-Driven Architecture**: `.kiro/steering/configuration-driven-architecture.md`
- **Agent Architecture**: `.kiro/steering/agent-architecture.md`
- **Quality Standards**: `.kiro/steering/quality-standards.md`

---

## How to Use This Specification

### For Implementation

1. Start with **Requirements** to understand what needs to be built
2. Review **Design** to understand the architecture and approach
3. Follow **Tasks** in order to implement incrementally
4. Use **Correctness Properties** to validate implementation
5. Refer to **Related Steering** for detailed guidance

### For Review

1. Check requirements are satisfied
2. Verify architecture follows design
3. Validate all tasks are completed
4. Confirm correctness properties are satisfied
5. Ensure quality standards are met

### For Maintenance

1. Refer to **Design** for architecture understanding
2. Check **Tasks** for implementation details
3. Use **Correctness Properties** for validation
4. Follow **Related Steering** for consistency

---

## Document Navigation

- **Requirements**: Detailed requirements with acceptance criteria
- **Design**: Architecture, data models, and implementation approach
- **Tasks**: Step-by-step implementation plan with 11 phases
- **README**: This document - overview and navigation

---

## Status

- **Requirements**: ✅ Complete
- **Design**: ✅ Complete
- **Tasks**: ✅ Complete
- **Implementation**: 📋 Planned

---

## Next Steps

1. Review and approve unified specification
2. Begin Phase 1: Core Infrastructure
3. Implement storage integration (Phase 2)
4. Implement impact analysis (Phase 3)
5. Continue with remaining phases
6. Verify all correctness properties
7. Complete documentation in wiki

---

## Questions?

Refer to:
- **Requirements** for "what" questions
- **Design** for "how" questions
- **Tasks** for "when" questions
- **Related Steering** for "why" questions

---

*Created: December 4, 2025*
*Status: Ready for Implementation*
*Unified from: ricecoder-refactoring + ricecoder-refactoring-architecture*
