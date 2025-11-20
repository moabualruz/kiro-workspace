# Validator Engine Architecture Summary

## Overview

This document summarizes the research findings and recommended architecture for implementing the Validator Engine component of the Standards Validation feature. The Validator Engine is responsible for executing validation rules against generated code and collecting violations.

## Key Findings

### 1. Design Alignment

The design document specifies a modular validator architecture with:

- **Trait-based design** for extensibility
- **Language-specific validators** (Syntax, Style, Complexity, Security)
- **Validator registry/factory** for language-specific validator lookup
- **Base validator utilities** for common operations
- **Violation creation and location tracking**

This aligns perfectly with industry best practices and proven patterns from ESLint, Clippy, and pylint.

### 2. Implementation Strategy

**Recommended phased approach**:

**Phase 1: Foundation** (Current Task)

- Implement `CodeValidator` trait
- Implement `ValidatorRegistry`
- Implement `SyntaxValidator` (regex-based)
- Implement violation structures and location tracking

**Phase 2: Core Validators**

- Implement `StyleValidator` (token-based)
- Implement `ComplexityValidator` (AST-based)
- Implement `SecurityValidator` (pattern + semantic)

**Phase 3: Aggregation**

- Implement `ViolationAggregator`
- Implement deduplication and sorting
- Implement statistics calculation

**Phase 4: Reporting**

- Implement `ReportGenerator`
- Support multiple output formats
- Implement error handling and recovery

### 3. Language Support

**Priority order**:

1. **Rust** (primary language of the project)
2. **TypeScript/JavaScript** (common in web projects)
3. **Python** (common in data/ML projects)
4. **Other languages** (as needed)

**Parsing approach**:

- **Rust**: Use `syn` for AST analysis, `regex` for simple patterns
- **TypeScript/JavaScript**: Use `tree-sitter-javascript` or regex patterns
- **Python**: Use `tree-sitter-python` or regex patterns
- **Other languages**: Use `tree-sitter` bindings or regex patterns

### 4. Validator Types

#### SyntaxValidator

- **Purpose**: Detect syntax errors and basic violations
- **Implementation**: Regex-based pattern matching
- **Rules**: Naming conventions, basic formatting
- **Performance**: O(n) where n is number of lines
- **Complexity**: Low

#### StyleValidator

- **Purpose**: Detect style violations
- **Implementation**: Token-based analysis
- **Rules**: Indentation, spacing, line length
- **Performance**: O(n) where n is number of lines
- **Complexity**: Medium

#### ComplexityValidator

- **Purpose**: Detect complexity violations
- **Implementation**: AST-based analysis
- **Rules**: Cyclomatic complexity, nesting depth, function length
- **Performance**: O(n) where n is AST nodes
- **Complexity**: High

#### SecurityValidator

- **Purpose**: Detect security violations
- **Implementation**: Pattern matching + semantic analysis
- **Rules**: SQL injection, XSS, hardcoded secrets
- **Performance**: O(n) where n is AST nodes
- **Complexity**: High

### 5. Performance Targets

- Single file validation: < 500ms
- Parsing: < 100ms
- Validation: < 300ms
- Report generation: < 100ms

**Optimization strategies**:

- Cache parsed ASTs and compiled regexes
- Run validators in parallel where possible
- Set timeouts for long-running validators
- Implement incremental validation

### 6. Error Handling

**Error scenarios**:

1. **Parsing errors**: Code is malformed or unsupported
2. **Validator errors**: Validator crashes or times out
3. **Configuration errors**: Rule configuration is invalid
4. **Resource errors**: Out of memory or timeout

**Recovery strategies**:

- Validate configuration before running validators
- Log errors but continue with other validators
- Set timeouts and resource limits
- Provide clear error messages

## Architecture Components

### CodeValidator Trait

```rust
pub trait CodeValidator: Send + Sync {
    fn validate(&self, code: &str, config: &StandardRule) -> Result<Vec<Violation>>;
    fn supports_language(&self, language: &str) -> bool;
}
```

### ValidatorRegistry

```rust
pub struct ValidatorRegistry {
    validators: HashMap<String, Vec<Box<dyn CodeValidator>>>,
}

impl ValidatorRegistry {
    pub fn register(&mut self, language: &str, validator: Box<dyn CodeValidator>);
    pub fn get_validators(&self, language: &str) -> Vec<&dyn CodeValidator>;
}
```

### Violation Structure

```rust
pub struct Violation {
    pub id: String,
    pub rule_id: String,
    pub rule_name: String,
    pub severity: ViolationSeverity,
    pub location: CodeLocation,
    pub message: String,
    pub code_snippet: String,
    pub suggestion: Option<CorrectionSuggestion>,
    pub metadata: HashMap<String, String>,
}
```

### ViolationReport Structure

```rust
pub struct ViolationReport {
    pub violations: Vec<Violation>,
    pub total_violations: usize,
    pub violations_by_severity: HashMap<String, usize>,
    pub violations_by_file: HashMap<String, Vec<Violation>>,
    pub violations_by_rule: HashMap<String, Vec<Violation>>,
    pub has_critical_violations: bool,
    pub has_error_violations: bool,
    pub generated_at: String,
}
```

## Integration Points

### 1. Code Generation Pipeline

Standards validation integrates into the code generation workflow:

```
Generate Code → Validate Against Standards → Critical Violations?
                                                    ↓
                                            Yes → Return Error
                                            No → Return Code + Report
```

### 2. Configuration Management

Standards configuration is loaded from workspace settings:

```
Workspace Config → Standards Section → Language-Specific Rules
                                    → Severity Mappings
                                    → Critical Rules List
```

### 3. Reporting System

Violation reports are integrated with the broader reporting system:

```
Violation Report → CLI Output
                → Log Files
                → Dashboard Display
                → Developer Notifications
```

## Implementation Roadmap

### Task 4: Research and Setup for Validators (Current)

- ✅ Review design sections
- ✅ Review requirements
- ✅ Research language-specific parsing approaches
- ✅ Research violation detection patterns
- ✅ Document findings and validator architecture

### Task 5: Implement Validator Trait and Base Infrastructure

- Implement `CodeValidator` trait
- Implement `ValidatorRegistry`
- Implement base validator utilities
- Implement violation creation and location tracking

### Task 6: Implement Language-Specific Validators

- Implement `SyntaxValidator`
- Implement `StyleValidator`
- Implement `ComplexityValidator`
- Implement `SecurityValidator`
- Register all validators with factory

### Task 7: Implement Violation Aggregator

- Implement violation aggregation
- Implement deduplication logic
- Implement sorting by severity and location
- Implement grouping by file and category
- Calculate violation statistics

### Task 8: Implement Correction Suggester

- Implement deterministic fix generation
- Implement guidance generation
- Implement code snippet generation
- Implement suggestion prioritization

### Task 9: Implement Report Generator

- Implement human-readable formatting
- Implement JSON format
- Implement HTML format
- Implement categorization and sorting

### Task 10: Implement Standards Enforcer

- Implement critical violation checking
- Implement blocking logic
- Implement error message generation
- Implement non-zero exit status

## Key Decisions

### 1. Parsing Approach

- **Decision**: Start with regex-based validators, migrate to AST-based as needed
- **Rationale**: Simpler to implement, sufficient for many rules, can optimize later
- **Trade-off**: Less accurate for complex rules, but faster to implement

### 2. Validator Registry

- **Decision**: Use trait-based registry with HashMap
- **Rationale**: Extensible, type-safe, flexible
- **Trade-off**: Requires trait objects, slightly more complex

### 3. Error Handling

- **Decision**: Log errors but continue with other validators
- **Rationale**: Resilient to individual validator failures
- **Trade-off**: May miss some violations if validator crashes

### 4. Performance Optimization

- **Decision**: Implement caching and parallelization in Phase 4
- **Rationale**: Get working implementation first, optimize later
- **Trade-off**: Initial implementation may be slower

## Success Criteria

### Functional Requirements

- ✅ Validators detect violations according to configured rules
- ✅ Violations include accurate location information
- ✅ Violations are aggregated and categorized correctly
- ✅ Reports are generated in multiple formats
- ✅ Critical violations block generation

### Non-Functional Requirements

- ✅ Single file validation completes in < 500ms
- ✅ Validators handle errors gracefully
- ✅ New validators can be added without modifying core code
- ✅ Configuration can be updated without system restart

### Testing Requirements

- ✅ Unit tests for each validator type
- ✅ Integration tests for validator registry
- ✅ Property-based tests for violation accuracy
- ✅ Performance tests for optimization

## Next Steps

1. **Implement Validator Trait and Registry** (Task 5)
   - Define `CodeValidator` trait
   - Implement `ValidatorRegistry`
   - Implement base validator utilities

2. **Implement Language-Specific Validators** (Task 6)
   - Implement `SyntaxValidator` (regex-based)
   - Implement `StyleValidator` (token-based)
   - Implement `ComplexityValidator` (AST-based)
   - Implement `SecurityValidator` (pattern + semantic)

3. **Implement Violation Aggregator** (Task 7)
   - Collect violations from all validators
   - Deduplicate and sort violations
   - Calculate statistics

4. **Implement Correction Suggester** (Task 8)
   - Generate deterministic fixes
   - Provide guidance for non-deterministic fixes

5. **Implement Report Generator** (Task 9)
   - Format violations for human consumption
   - Support multiple output formats

6. **Implement Standards Enforcer** (Task 10)
   - Check for critical violations
   - Block generation if needed

## References

- **Design Document**: `.kiro/specs/automation-completion/milestones/m4-standards-system/features/standards-validation/design.md`
- **Requirements Document**: `.kiro/specs/automation-completion/milestones/m4-standards-system/features/standards-validation/requirements.md`
- **Configuration Research**: `.kiro/specs/automation-completion/milestones/m4-standards-system/features/standards-validation/context/research-summary.md`
- **Validator Engine Research**: `.kiro/specs/automation-completion/milestones/m4-standards-system/features/standards-validation/context/validator-engine-research.md`

---

**Document Created**: November 20, 2025
**Status**: Research Complete, Ready for Implementation
**Next Task**: Task 5 - Implement Validator Trait and Base Infrastructure
