# Design: M2.F8 - Deprecated API Replacement

## Overview

Feature F8 systematically identifies and replaces deprecated Rust APIs with modern alternatives. The feature operates in three phases: discovery (identifying deprecated APIs and their modern replacements), replacement (updating all usages in the codebase), and verification (ensuring functionality is preserved and no regressions occur).

**Design Rationale**: A phased approach ensures thorough discovery before making changes, reduces risk of incomplete replacements, and provides clear verification checkpoints.

## Architecture

### Phase 1: Deprecated API Discovery

**Purpose**: Identify all deprecated APIs in the codebase and research modern alternatives.

**Process**:

1. **Compiler Warning Capture**
   - Execute `cargo build` with warnings enabled
   - Parse compiler output for deprecation warnings
   - Extract API name, location, and deprecation reason
   - Document each deprecated API with file path and line number

2. **Alternative Research**
   - For each deprecated API, identify the recommended modern alternative
   - Document the modern API's location and usage patterns
   - Create migration examples showing before/after code
   - Note any behavioral differences or breaking changes

3. **Migration Planning**
   - Group deprecated APIs by module or functionality
   - Identify dependencies between replacements
   - Plan replacement order to minimize conflicts
   - Document any special considerations or edge cases

### Phase 2: API Replacement

**Purpose**: Replace all deprecated API usages with modern alternatives.

**Process**:

1. **Code Updates**
   - Replace deprecated API calls with modern alternatives
   - Update function signatures where necessary
   - Adjust error handling if modern API differs
   - Maintain code style and formatting consistency
   - Follow Rust idioms and best practices per [rust-code-quality.md](../../../../../../.kiro/steering/rust-code-quality.md)

2. **Comprehensive Coverage**
   - Ensure all occurrences of deprecated API are replaced
   - Check both direct usage and indirect usage through other functions
   - Update documentation and comments referencing deprecated APIs
   - Verify no deprecated APIs remain in the codebase
   - Maintain semver compatibility or document breaking changes

3. **Compilation Verification**
   - Execute `cargo build` to verify compilation succeeds
   - Ensure no new compiler warnings are introduced
   - Verify no deprecation warnings remain for replaced APIs

### Phase 3: Functionality Verification

**Purpose**: Ensure API replacements maintain equivalent functionality.

**Process**:

1. **Test Execution**
   - Run full test suite: `cargo test --all`
   - Verify all tests pass without failures
   - Check for any new test failures or regressions

2. **Behavior Verification**
   - Review replaced code for semantic equivalence
   - Verify error handling matches original behavior
   - Check edge cases are handled correctly
   - Ensure performance characteristics are maintained

3. **Regression Detection**
   - Monitor application behavior during testing
   - Verify no unexpected side effects
   - Check integration points with replaced APIs
   - Validate output and state changes

## Components and Interfaces

### 1. Deprecation Scanner

**Responsibility**: Identify deprecated APIs in the codebase.

**Interface**:

```rust
pub struct DeprecationScanner {
    project_root: PathBuf,
}

impl DeprecationScanner {
    pub fn new(project_root: PathBuf) -> Self
    pub fn scan(&self) -> Result<Vec<DeprecatedAPI>>
    pub fn capture_warnings(&self) -> Result<Vec<CompilerWarning>>
}
```

**Output**: List of deprecated APIs with locations and deprecation reasons.

### 2. Alternative Researcher

**Responsibility**: Research and document modern alternatives for deprecated APIs.

**Interface**:

```rust
pub struct AlternativeResearcher;

impl AlternativeResearcher {
    pub fn research(&self, deprecated_api: &DeprecatedAPI) -> Result<ModernAlternative>
    pub fn create_migration_example(&self, deprecated: &DeprecatedAPI, modern: &ModernAlternative) -> String
}
```

**Output**: Modern alternative with usage examples and migration steps.

### 3. API Replacer

**Responsibility**: Replace deprecated API usages with modern alternatives.

**Interface**:

```rust
pub struct APIReplacer {
    project_root: PathBuf,
}

impl APIReplacer {
    pub fn replace(&mut self, deprecated: &DeprecatedAPI, modern: &ModernAlternative) -> Result<ReplacementReport>
    pub fn verify_replacement(&self) -> Result<VerificationReport>
}
```

**Output**: Updated source files with all deprecated APIs replaced.

### 4. Functionality Verifier

**Responsibility**: Verify that API replacements maintain functionality.

**Interface**:

```rust
pub struct FunctionalityVerifier {
    project_root: PathBuf,
}

impl FunctionalityVerifier {
    pub fn run_tests(&self) -> Result<TestResults>
    pub fn verify_compilation(&self) -> Result<CompilationReport>
    pub fn check_regressions(&self) -> Result<RegressionReport>
}
```

**Output**: Verification report confirming functionality preservation.

### 5. Documentation Generator

**Responsibility**: Create comprehensive replacement report.

**Interface**:

```rust
pub struct DocumentationGenerator;

impl DocumentationGenerator {
    pub fn generate_report(&self, replacements: Vec<ReplacementReport>) -> String
    pub fn create_migration_guide(&self, replacements: Vec<ReplacementReport>) -> String
}
```

**Output**: Replacement report and migration guide.

## Data Models

### DeprecatedAPI

```rust
pub struct DeprecatedAPI {
    pub name: String,
    pub module: String,
    pub file_path: PathBuf,
    pub line_number: usize,
    pub deprecation_reason: String,
    pub deprecation_version: String,
}
```

### ModernAlternative

```rust
pub struct ModernAlternative {
    pub name: String,
    pub module: String,
    pub documentation_url: String,
    pub migration_example: String,
    pub behavioral_differences: Vec<String>,
    pub breaking_changes: Vec<String>,
}
```

### ReplacementReport

```rust
pub struct ReplacementReport {
    pub deprecated_api: DeprecatedAPI,
    pub modern_alternative: ModernAlternative,
    pub files_modified: Vec<PathBuf>,
    pub occurrences_replaced: usize,
    pub status: ReplacementStatus,
}

pub enum ReplacementStatus {
    Success,
    PartialSuccess(String),
    Failed(String),
}
```

### VerificationReport

```rust
pub struct VerificationReport {
    pub compilation_status: CompilationStatus,
    pub test_results: TestResults,
    pub regression_status: RegressionStatus,
    pub all_passed: bool,
}

pub enum CompilationStatus {
    Success,
    Failed(Vec<String>),
}

pub struct TestResults {
    pub total_tests: usize,
    pub passed: usize,
    pub failed: usize,
    pub failures: Vec<TestFailure>,
}

pub enum RegressionStatus {
    NoRegressions,
    RegressionDetected(Vec<String>),
}
```

## Error Handling

### Error Categories

1. **Discovery Errors**
   - Compilation failure during warning capture
   - Unable to parse compiler output
   - Missing or inaccessible source files

2. **Replacement Errors**
   - Unable to locate deprecated API usage
   - Syntax errors during replacement
   - Incomplete replacement (some occurrences missed)

3. **Verification Errors**
   - Test failures after replacement
   - Compilation errors after replacement
   - Regression detection

### Error Recovery

- **Discovery Errors**: Log and continue with partial results; report which APIs couldn't be discovered
- **Replacement Errors**: Rollback changes for affected file; report which replacements failed
- **Verification Errors**: Halt process; provide detailed error report for manual investigation

## Testing Strategy

### Unit Tests

**Test Coverage**:

- Deprecation scanner correctly identifies deprecated APIs
- Alternative researcher finds correct modern alternatives
- API replacer correctly updates code
- Functionality verifier detects test failures
- Documentation generator creates valid reports

**Test Approach**:

- Mock file system for scanner tests
- Use test fixtures with known deprecated APIs
- Verify replacement logic with sample code
- Test error handling for edge cases

### Integration Tests

**Test Coverage**:

- End-to-end replacement workflow
- Compilation verification after replacement
- Test suite execution after replacement
- Report generation with real project data

**Test Approach**:

- Use test project with known deprecated APIs
- Execute full replacement pipeline
- Verify compilation and tests pass
- Validate generated reports

### Property-Based Tests

#### Property 1: Replacement Completeness

*For any* deprecated API, all occurrences in the codebase SHALL be replaced

**Validates: Requirements F8-2**

#### Property 2: Functionality Preservation

*For any* replaced API, the behavior of affected code SHALL remain identical

**Validates: Requirements F8-3**

#### Property 3: Compilation Success

*For any* successful replacement, `cargo build` SHALL succeed without deprecation warnings

**Validates: Requirements F8-2**

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Discovery Completeness

*For any* Rust codebase with deprecated APIs, the deprecation scanner SHALL identify all deprecated APIs that produce compiler warnings.

**Validates: Requirements F8-1**

**Rationale**: The discovery phase must be comprehensive to ensure no deprecated APIs are missed. This property ensures that the scanner captures all deprecation warnings from the compiler.

### Property 2: Replacement Completeness

*For any* deprecated API identified in the codebase, all occurrences of that API SHALL be replaced with the modern alternative.

**Validates: Requirements F8-2**

**Rationale**: Incomplete replacements leave deprecated APIs in the codebase, defeating the purpose of modernization. This property ensures all usages are updated.

### Property 3: Functionality Preservation

*For any* API replacement, the behavior of the code using the replaced API SHALL remain identical to the original implementation.

**Validates: Requirements F8-3**

**Rationale**: API replacements must not introduce behavioral changes. This property ensures that the modern alternative maintains semantic equivalence with the deprecated API.

### Property 4: Compilation Success

*For any* successful replacement, `cargo build` SHALL succeed without deprecation warnings related to the replaced APIs.

**Validates: Requirements F8-2**

**Rationale**: Successful replacement must result in clean compilation. This property ensures no deprecation warnings remain after replacement.

### Property 5: Test Suite Integrity

*For any* successful replacement, `cargo test --all` SHALL pass with the same test results as before replacement.

**Validates: Requirements F8-3**

**Rationale**: API replacements must not break existing tests. This property ensures the test suite continues to pass after replacement.

### Property 6: Rust Idiom Compliance

*For any* replaced API, the replacement code SHALL follow Rust idioms and best practices as documented in [rust-code-quality.md](../../../../../../.kiro/steering/rust-code-quality.md).

**Validates: Requirements F8-2**

**Rationale**: Replacements must not only work correctly but also maintain code quality standards. This property ensures that modernization improves code quality, not just removes warnings.

## Exit Criteria

- [ ] All deprecated APIs identified and documented
- [ ] All deprecated APIs replaced with modern alternatives
- [ ] All usages of deprecated APIs removed from codebase
- [ ] `cargo build` succeeds without deprecation warnings
- [ ] `cargo test --all` passes with all tests passing
- [ ] No functionality lost or regressions detected
- [ ] Comprehensive replacement report generated
- [ ] Migration guide created for future reference
