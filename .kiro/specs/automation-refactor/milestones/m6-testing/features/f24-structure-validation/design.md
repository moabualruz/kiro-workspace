# Design: M6.F24 - Structure Validation

## Overview

Feature F24 provides comprehensive validation of workspace structure, test file locations, documentation completeness, and import dependencies. The system ensures that projects follow consistent organizational patterns, making codebases maintainable and predictable across the workspace. Validations can be run individually or as a complete suite, with detailed reporting of compliance status and specific violations.

## Architecture

### High-Level Design

The structure validation system follows a modular architecture with four independent validators that can be composed together:

```
┌─────────────────────────────────────────────────────────┐
│         Structure Validation Orchestrator                │
├─────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │  Workspace   │  │  Test File   │  │Documentation│  │
│  │  Validator   │  │  Validator   │  │  Validator  │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
│  ┌──────────────┐                                       │
│  │   Import     │                                       │
│  │  Validator   │                                       │
│  └──────────────┘                                       │
├─────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────────────────────────┐  │
│  │         Validation Report Generator              │  │
│  │  - Compliance Status                             │  │
│  │  - Violation Details                             │  │
│  │  - Remediation Suggestions                       │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

### Components and Interfaces

#### 1. Workspace Structure Validator

**Responsibility**: Verify that required directories exist and follow expected layout patterns.

**Input**:
- Project root path
- Language/framework type (Rust, TypeScript, Python, etc.)
- Configuration specifying required directories

**Output**:
- Validation result (pass/fail)
- List of missing directories with expected locations
- Compliance status

**Algorithm**:
1. Read project configuration to determine language/framework
2. Load language-specific directory requirements
3. For each required directory:
   - Check if directory exists at expected location
   - Record missing directories
4. Return validation result with details

**Error Handling**:
- If project root doesn't exist: Report error and exit with code 1
- If configuration is invalid: Report error and exit with code 1
- If permission denied: Report error and exit with code 1

#### 2. Test File Location Validator

**Responsibility**: Verify that test files follow language-specific naming conventions and are located in appropriate directories.

**Input**:
- Project root path
- Language type (determines naming patterns)
- Configuration specifying test directory patterns

**Output**:
- Validation result (pass/fail)
- List of test files in incorrect locations with expected locations
- Compliance status

**Algorithm**:
1. Determine language from project configuration
2. Load language-specific test file patterns (e.g., `.test.ts`, `_test.go`, `test_*.py`)
3. Discover all test files in project:
   - Search for files matching test patterns
   - Record file path and language
4. For each test file:
   - Verify it's in expected test directory
   - Verify naming convention is correct
   - Record violations
5. Return validation result with details

**Language-Specific Patterns**:
- **TypeScript/JavaScript**: `*.test.ts`, `*.spec.ts`, `*.test.js`, `*.spec.js`
- **Python**: `test_*.py`, `*_test.py`
- **Rust**: `*_test.rs` (in same file or `tests/` directory)
- **Go**: `*_test.go`
- **Kotlin/Java**: `*Test.kt`, `*Test.java`

**Error Handling**:
- If project root doesn't exist: Report error and exit with code 1
- If language cannot be determined: Report error and exit with code 1
- If permission denied: Report error and exit with code 1

#### 3. Documentation Verification

**Responsibility**: Verify that required documentation files are present and complete.

**Input**:
- Project root path
- Configuration specifying required documentation files

**Output**:
- Validation result (pass/fail)
- List of missing documentation files with expected locations
- Compliance status

**Algorithm**:
1. Load required documentation file list from configuration
2. For each required file:
   - Check if file exists at expected location
   - Verify file is not empty (has content)
   - Record missing or empty files
3. Return validation result with details

**Required Documentation Files** (configurable):
- `README.md` - Project overview and setup instructions
- `CONTRIBUTING.md` - Contribution guidelines
- `API.md` or `docs/api/` - API documentation (if applicable)
- `CHANGELOG.md` - Version history and changes

**Error Handling**:
- If project root doesn't exist: Report error and exit with code 1
- If permission denied: Report error and exit with code 1
- If file exists but is empty: Report as missing/incomplete

#### 4. Import Validator

**Responsibility**: Analyze imports and detect circular dependencies and invalid references.

**Input**:
- Project root path
- Language type (determines import syntax)
- Configuration specifying import rules

**Output**:
- Validation result (pass/fail)
- List of circular import chains
- List of invalid import references
- Compliance status

**Algorithm**:
1. Determine language from project configuration
2. Discover all source files in project
3. For each source file:
   - Parse import statements (language-specific)
   - Extract module references
   - Build import graph
4. Analyze import graph:
   - Detect cycles using depth-first search
   - Verify all imports reference existing modules
   - Record violations
5. Return validation result with details

**Circular Import Detection**:
- Build directed graph of module dependencies
- Use DFS to detect cycles
- Report cycle path (e.g., "module A → module B → module A")

**Invalid Import Detection**:
- For each import, verify target module exists
- Check for typos in import paths
- Verify relative paths resolve correctly

**Language-Specific Import Parsing**:
- **TypeScript/JavaScript**: `import`, `require`, `export`
- **Python**: `import`, `from ... import`
- **Rust**: `use`, `mod`, `extern crate`
- **Go**: `import`
- **Kotlin/Java**: `import`

**Error Handling**:
- If project root doesn't exist: Report error and exit with code 1
- If language cannot be determined: Report error and exit with code 1
- If permission denied: Report error and exit with code 1
- If parse error occurs: Report file and line number, continue with other files

### Validation Report

**Report Structure**:
```
Structure Validation Report
===========================

Workspace Structure: ✓ PASS
  - All required directories present

Test File Locations: ✓ PASS
  - All test files in correct locations
  - All test files follow naming conventions

Documentation: ✗ FAIL
  - Missing: CONTRIBUTING.md (expected at ./CONTRIBUTING.md)
  - Missing: API.md (expected at ./docs/API.md)

Import Validation: ✗ FAIL
  - Circular import detected: src/a.ts → src/b.ts → src/a.ts
  - Invalid import: src/c.ts imports non-existent module './missing'

Overall Status: FAIL (2 of 4 validations failed)
Exit Code: 1
```

**Report Output Formats**:
- Console (human-readable)
- JSON (machine-readable)
- CI/CD integration (exit codes and structured output)

## Data Models

### Validation Result

```typescript
interface ValidationResult {
  validator: string;           // Name of validator
  status: 'pass' | 'fail';     // Overall status
  violations: Violation[];      // List of violations
  timestamp: Date;              // When validation ran
  duration: number;             // Execution time in ms
}

interface Violation {
  type: string;                 // Type of violation
  severity: 'error' | 'warning'; // Severity level
  message: string;              // Human-readable message
  location?: string;            // File/directory location
  suggestion?: string;          // How to fix
}
```

### Configuration Schema

```typescript
interface StructureValidationConfig {
  workspace: {
    requiredDirectories: string[];
    language: string;
    framework?: string;
  };
  tests: {
    patterns: string[];
    expectedDirectory: string;
  };
  documentation: {
    requiredFiles: string[];
  };
  imports: {
    enabled: boolean;
    allowCircular?: string[];  // Exceptions
  };
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Structure Validation Completeness

*For any* project with a valid configuration, when structure validation runs, the system SHALL check all required directories specified in the configuration and report the status of each.

**Validates: Requirements F24-1.1, F24-1.3**

**Rationale**: This property ensures that structure validation is comprehensive and doesn't skip any required directories. It guarantees that users get complete information about their project structure.

### Property 2: Test File Discovery Accuracy

*For any* project containing test files, when test file validation runs, the system SHALL discover all test files matching language-specific patterns and report their locations.

**Validates: Requirements F24-2.1, F24-2.3**

**Rationale**: This property ensures that test file validation finds all test files in the project, preventing false negatives where test files are missed.

### Property 3: Circular Import Detection

*For any* project with circular imports, when import validation runs, the system SHALL detect and report all circular dependency chains with complete paths.

**Validates: Requirements F24-4.2**

**Rationale**: This property ensures that circular imports are reliably detected and reported with sufficient detail for developers to understand and fix the issue.

### Property 4: Invalid Import Detection

*For any* import statement referencing a non-existent module, when import validation runs, the system SHALL report the invalid import with the file location and module name.

**Validates: Requirements F24-4.3**

**Rationale**: This property ensures that invalid imports are caught and reported accurately, helping developers identify and fix import errors.

### Property 5: Documentation Completeness Verification

*For any* project with missing required documentation files, when documentation verification runs, the system SHALL report all missing files with their expected locations.

**Validates: Requirements F24-3.1, F24-3.2**

**Rationale**: This property ensures that documentation verification is thorough and reports all missing files, not just the first one found.

### Property 6: Error Handling and Exit Codes

*For any* validation that encounters an error or finds violations, the system SHALL exit with a non-zero status code and display error messages.

**Validates: Requirements F24-1.4, F24-2.4, F24-3.4, F24-4**

**Rationale**: This property ensures that validation failures are properly signaled to CI/CD systems and other automation tools through appropriate exit codes.

## Error Handling

### Error Categories

**Configuration Errors**:
- Invalid configuration file
- Missing required configuration fields
- Invalid language/framework specification

**File System Errors**:
- Project root doesn't exist
- Permission denied when accessing files
- Symbolic link issues

**Parse Errors**:
- Invalid syntax in source files
- Unsupported language features
- Encoding issues

### Error Recovery

- **Configuration Errors**: Report error and exit with code 1 (no recovery)
- **File System Errors**: Report error and exit with code 1 (no recovery)
- **Parse Errors**: Report file and line number, continue with other files, exit with code 1 if any errors

### Error Messages

Error messages SHALL include:
- What went wrong (clear description)
- Where it happened (file/directory path)
- How to fix it (remediation suggestion)
- Exit code (for automation)

## Testing Strategy

### Unit Testing

**Test Coverage Areas**:
- Directory existence checking
- Test file pattern matching
- Documentation file verification
- Import graph construction
- Cycle detection algorithm
- Configuration parsing

**Test Approach**:
- Create temporary test projects with various structures
- Verify each validator produces correct results
- Test error conditions and edge cases
- Verify exit codes are correct

### Integration Testing

**Test Coverage Areas**:
- Full validation pipeline with all validators
- Report generation and formatting
- CI/CD integration
- Configuration loading and validation
- Multi-language project support

**Test Approach**:
- Create realistic test projects
- Run full validation suite
- Verify report accuracy and completeness
- Test with different configurations

### Property-Based Testing

**Property Tests**:
- Property 1: Structure Validation Completeness
- Property 2: Test File Discovery Accuracy
- Property 3: Circular Import Detection
- Property 4: Invalid Import Detection
- Property 5: Documentation Completeness Verification
- Property 6: Error Handling and Exit Codes

**Test Framework**: Use language-specific property testing libraries (proptest for Rust, hypothesis for Python, etc.)

**Minimum Iterations**: 100 per property test

## CI/CD Integration

### Integration Points

1. **Pre-commit Hook**: Run structure validation before commit
2. **Pull Request Checks**: Validate structure on PR
3. **Build Pipeline**: Fail build if validation fails
4. **Nightly Checks**: Run comprehensive validation

### Exit Codes

- `0`: All validations passed
- `1`: Validation failed (violations found)
- `2`: Configuration error
- `3`: File system error
- `4`: Parse error

### Output Formats

- **Console**: Human-readable output with colors
- **JSON**: Machine-readable format for CI/CD integration
- **GitHub Actions**: Annotations for PR comments
- **GitLab CI**: Structured output for pipeline

## Performance Considerations

### Optimization Strategies

- **Caching**: Cache import graphs between runs
- **Parallel Processing**: Validate multiple files in parallel
- **Incremental Validation**: Only validate changed files
- **Early Exit**: Stop on first critical error if configured

### Performance Targets

- Small projects (< 100 files): < 1 second
- Medium projects (100-1000 files): < 5 seconds
- Large projects (> 1000 files): < 30 seconds

## Security Considerations

### Input Validation

- Validate all file paths to prevent directory traversal
- Sanitize configuration input
- Verify file permissions before access

### Output Sanitization

- Don't expose sensitive paths in error messages
- Sanitize file contents in reports
- Verify output doesn't contain secrets

## Related Requirements

- **F24-1**: Workspace Structure Validation
- **F24-2**: Test File Location Validation
- **F24-3**: Documentation Verification
- **F24-4**: Import Validation

## Exit Criteria

- [ ] Workspace structure validated
- [ ] Test file locations validated
- [ ] Documentation verified
- [ ] Imports validated
- [ ] All validations pass
- [ ] CI/CD integration complete
- [ ] Structure validation documentation provided
