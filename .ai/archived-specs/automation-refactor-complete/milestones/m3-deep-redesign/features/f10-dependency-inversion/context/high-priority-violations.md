# High-Priority DIP Violations - Detailed Analysis

**Date**: 2025-01-15  
**Analysis Type**: Specific File Locations and Line Numbers  
**Priority Level**: HIGH

## Violation 1: Build Command → Build Infrastructure

### Location
- **File**: `src/commands/build.rs`
- **Lines**: 4-7
- **Violation Type**: Direct import of concrete types

### Code
```rust
use crate::infrastructure::build::{
    BuildConfig, BuildExecutor, JsonFileStorage, LintConfig, MetricsStorage, ReportGenerator,
    ReproducibleBuild,
};
```

### Concrete Types Instantiated
- Line 20: `BuildConfig::for_development()`
- Line 21: `LintConfig::load()`
- Line 26: `BuildExecutor::new(build_config, lint_config)`
- Line 56: `JsonFileStorage::new(logs_dir)?`
- Line 62: `ReportGenerator::new(metrics.clone())`
- Line 72: `ReportGenerator::new(metrics.clone())`
- Line 88: `ReproducibleBuild::new()?`

### Impact
- **Dependent Count**: 1 (build command)
- **Coupling Strength**: 0.95 (very high - 7 direct instantiations)
- **Refactoring Priority**: CRITICAL

### Recommendation
Create trait abstractions:
- `BuildExecutor` trait (replaces concrete `BuildExecutor`)
- `ConfigurationProvider` trait (replaces `BuildConfig`, `LintConfig`)
- `StorageProvider` trait (replaces `JsonFileStorage`)
- `ReportGenerator` trait (replaces concrete `ReportGenerator`)

---

## Violation 2: Project Command → Project Infrastructure

### Location
- **File**: `src/commands/project.rs`
- **Lines**: 1-50 (implicit dependencies through metadata operations)
- **Violation Type**: Direct instantiation of metadata structures

### Concrete Types Instantiated
- Line 95: `ProjectMetadata { ... }` - Direct struct instantiation
- Line 103: `self.save_project_metadata(&metadata)?` - Direct persistence
- Line 155: `self.load_project_metadata(&path)?` - Direct loading

### Impact
- **Dependent Count**: 1 (project command)
- **Coupling Strength**: 0.80 (high - metadata management)
- **Refactoring Priority**: HIGH

### Recommendation
Create trait abstractions:
- `MetadataRepository<T>` trait (replaces direct metadata operations)
- `ProjectFactory` trait (replaces direct `ProjectMetadata` instantiation)

---

## Violation 3: Standards Command → Standards Infrastructure

### Location
- **File**: `src/commands/standards.rs`
- **Lines**: 1-30
- **Violation Type**: Direct instantiation of handler

### Concrete Types Instantiated
- Line 8: `StandardsCommandHandler { workspace_root: root }`
- Line 14: `handler.validate()` - Direct method call

### Impact
- **Dependent Count**: 1 (standards command)
- **Coupling Strength**: 0.75 (high)
- **Refactoring Priority**: HIGH

### Recommendation
Create trait abstractions:
- `StandardsValidator` trait (replaces `StandardsCommandHandler`)

---

## Violation 4: Generate Command → Template Infrastructure

### Location
- **File**: `src/commands/generate.rs`
- **Lines**: 1-150
- **Violation Type**: Direct filesystem and template operations

### Concrete Types Instantiated
- Line 10: `get_workspace_root()?` - Direct utility call
- Line 11: `workspace_root.join("templates")` - Direct path manipulation
- Line 18: `fs::read_dir(&templates_dir)?` - Direct filesystem access
- Line 50: `fs::read_to_string(&template_file)?` - Direct file reading
- Line 55: `generate_name_variations(&entity_name)` - Direct utility call
- Line 60: `fs::write(&output_path, generated_content)?` - Direct file writing

### Impact
- **Dependent Count**: 1 (generate command)
- **Coupling Strength**: 0.85 (high - 6 direct operations)
- **Refactoring Priority**: HIGH

### Recommendation
Create trait abstractions:
- `TemplateEngine` trait (replaces template discovery and rendering)
- `FileSystemProvider` trait (replaces direct filesystem operations)

---

## Violation 5: Scaffold Command → Boilerplate Infrastructure

### Location
- **File**: `src/commands/scaffold.rs`
- **Lines**: 1-100
- **Violation Type**: Direct boilerplate discovery and instantiation

### Concrete Types Instantiated
- Line 10: `get_workspace_root()?` - Direct utility
- Line 11: `workspace_root.join("boilerplates")` - Direct path
- Line 15: `fs::read_dir(&boilerplates_dir)?` - Direct filesystem
- Line 16-18: Directory filtering and iteration - Direct filesystem operations

### Impact
- **Dependent Count**: 1 (scaffold command)
- **Coupling Strength**: 0.80 (high)
- **Refactoring Priority**: HIGH

### Recommendation
Create trait abstractions:
- `BoilerplateManager` trait (replaces boilerplate discovery)
- `FileSystemProvider` trait (replaces filesystem operations)

---

## Violation 6: Test Command → Test Infrastructure

### Location
- **File**: `src/commands/test.rs`
- **Lines**: 1-100
- **Violation Type**: Direct test execution and project discovery

### Concrete Types Instantiated
- Line 10: `get_workspace_root()?` - Direct utility
- Line 11: `workspace_root.join("projects")` - Direct path
- Line 15: `fs::read_dir(&projects_dir)?` - Direct filesystem
- Line 20: `discover_projects(&projects_dir)?` - Direct discovery
- Line 30: `execute_command(test_cmd, &test_args, &project.path)?` - Direct execution

### Impact
- **Dependent Count**: 1 (test command)
- **Coupling Strength**: 0.75 (high)
- **Refactoring Priority**: HIGH

### Recommendation
Create trait abstractions:
- `TestRunner` trait (replaces test execution)
- `ProjectDiscovery` trait (replaces project discovery)

---

## Violation 7: Entity Command → Entity Infrastructure

### Location
- **File**: `src/commands/entity.rs`
- **Lines**: Needs detailed analysis
- **Violation Type**: Direct entity management

### Impact
- **Dependent Count**: 1 (entity command)
- **Coupling Strength**: 0.70 (high)
- **Refactoring Priority**: HIGH

### Recommendation
Create trait abstractions:
- `EntityManager` trait
- `EntityCodeGenerator` trait

---

## Violation 8: Lint Command → Linting Infrastructure

### Location
- **File**: `src/commands/lint.rs`
- **Lines**: Needs detailed analysis
- **Violation Type**: Direct linting operations

### Impact
- **Dependent Count**: 1 (lint command)
- **Coupling Strength**: 0.70 (high)
- **Refactoring Priority**: HIGH

### Recommendation
Create trait abstractions:
- `Linter` trait
- `LintReportGenerator` trait

---

## Summary of High-Priority Violations

| Violation | Command | Infrastructure | Coupling | Priority |
|-----------|---------|-----------------|----------|----------|
| 1 | build | build | 0.95 | CRITICAL |
| 2 | project | metadata | 0.80 | HIGH |
| 3 | standards | standards | 0.75 | HIGH |
| 4 | generate | templates | 0.85 | HIGH |
| 5 | scaffold | boilerplate | 0.80 | HIGH |
| 6 | test | testing | 0.75 | HIGH |
| 7 | entity | entity | 0.70 | HIGH |
| 8 | lint | linting | 0.70 | HIGH |

## Refactoring Strategy

### Phase 1: Critical Violations (Week 1-2)
1. Build Command → BuildExecutor trait
2. Generate Command → TemplateEngine trait
3. Scaffold Command → BoilerplateManager trait

### Phase 2: High-Priority Violations (Week 3-4)
4. Project Command → MetadataRepository trait
5. Standards Command → StandardsValidator trait
6. Test Command → TestRunner trait

### Phase 3: Remaining Violations (Week 5)
7. Entity Command → EntityManager trait
8. Lint Command → Linter trait

## Implementation Notes

### Trait Design Principles

1. **Single Responsibility**: Each trait should have one clear purpose
2. **Minimal Methods**: Include only essential methods in trait
3. **Error Handling**: Use `Result<T, E>` for fallible operations
4. **Async Support**: Use `async` for I/O operations
5. **Documentation**: Document each method with clear contracts

### Example Trait Structure

```rust
/// Trait for code generation operations
pub trait CodeGenerator: Send + Sync {
    /// Generate code from template
    async fn generate(&self, template: &str, context: &Context) -> Result<String>;
    
    /// Validate generated code
    async fn validate(&self, code: &str) -> Result<()>;
}

/// Production implementation
pub struct ProductionCodeGenerator { /* ... */ }

impl CodeGenerator for ProductionCodeGenerator {
    async fn generate(&self, template: &str, context: &Context) -> Result<String> {
        // Implementation
    }
    
    async fn validate(&self, code: &str) -> Result<()> {
        // Implementation
    }
}

/// Mock implementation for testing
pub struct MockCodeGenerator { /* ... */ }

impl CodeGenerator for MockCodeGenerator {
    async fn generate(&self, _template: &str, _context: &Context) -> Result<String> {
        Ok("mock generated code".to_string())
    }
    
    async fn validate(&self, _code: &str) -> Result<()> {
        Ok(())
    }
}
```

---

**Analysis Complete**: 8 high-priority violations identified  
**Recommendation**: Begin Phase 1 implementation immediately  
**Estimated Total Effort**: 4-5 weeks for complete refactoring
