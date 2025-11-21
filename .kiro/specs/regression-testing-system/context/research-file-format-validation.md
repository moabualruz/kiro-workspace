# Research: File Format Validation for Snapshot Testing

## Design Sections Reviewed

- **Error Handling**: Comprehensive error handling strategy with clear error categories and messages
- **Testing Strategy**: Unit and integration testing approaches for validation
- **Data Models**: Snapshot storage format and validation result integration

## Requirements Reviewed

- **Requirement 14**: File Format Validation
  - WHERE a test generates JSON files, THE Test Runner SHALL validate JSON syntax
  - WHERE a test generates YAML files, THE Test Runner SHALL validate YAML syntax
  - THE Test Runner SHALL report validation failures clearly
  - THE System SHALL support custom validation rules per file type
  - THE System SHALL make validation optional per test

## Best Practices Researched

### 1. JSON Validation Approaches

**serde_json Library**:

- Industry standard for JSON parsing in Rust
- Provides detailed error information (line, column, message)
- Zero-copy parsing for performance
- Already a dependency in the project
- Source: <https://docs.rs/serde_json/>

**Error Reporting**:

- Line and column numbers for precise error location
- Human-readable error messages
- Distinguishes between syntax errors and semantic issues

### 2. YAML Validation Approaches

**serde_yaml Library**:

- Standard YAML parser for Rust
- Supports YAML 1.2 specification
- Provides error messages with context
- Already a dependency in the project
- Source: <https://docs.rs/serde_yaml/>

**Error Reporting**:

- Error messages with context
- Supports both valid and invalid YAML detection
- Graceful handling of edge cases

### 3. Validation Integration Patterns

**Registry Pattern**:

- Extensible validator registry for multiple file types
- Trait-based design for custom validators
- Lazy initialization of validators
- Efficient lookup by file extension

**Optional Validation**:

- Validation should not fail snapshot capture
- Validation errors should be reported in snapshot output
- Developers can disable validation per test if needed
- Validation results stored in file metadata

### 4. Error Handling Strategy

**Validation Error Types**:

- InvalidJson: Syntax errors with line/column info
- InvalidYaml: Syntax errors with context
- UnsupportedFormat: Unknown file extensions
- ValidationNotApplicable: File type doesn't support validation

**Error Display**:

- Clear, actionable error messages
- Include file path and error location
- Suggest fixes when possible
- Distinguish between validation errors and system errors

### 5. Performance Considerations

**Optimization Strategies**:

- Validation only on text files (skip binary)
- Lazy validator initialization
- Caching of validation results
- Early exit on first error (not required to validate entire file)

**Performance Targets**:

- JSON validation: < 5ms for typical files
- YAML validation: < 5ms for typical files
- No noticeable impact on snapshot capture time

## Current Implementation Status

The validation system is already partially implemented:

1. **ValidationError enum**: Defined with JSON, YAML, and format-specific errors
2. **FileValidator trait**: Extensible interface for validators
3. **JsonValidator**: Implemented using serde_json
4. **YamlValidator**: Implemented using serde_yaml
5. **ValidatorRegistry**: Registry pattern for managing validators
6. **FileSystemSnapshot integration**: Validation results stored in FileMetadata

## Recommended Approach

### 1. JSON Validation (8.1)

- Use existing JsonValidator implementation
- Ensure error details (line, column) are captured
- Test with valid and invalid JSON files
- Verify error messages are clear and actionable

### 2. YAML Validation (8.2)

- Use existing YamlValidator implementation
- Ensure error messages are captured
- Test with valid and invalid YAML files
- Support both .yaml and .yml extensions

### 3. Integration with File Snapshots (8.3)

- Validation already integrated in FileSystemSnapshot::capture_recursive
- Validation results stored in FileMetadata::validation_result
- Validation errors displayed in snapshot output
- Validation can be disabled via capture_with_validation(root, false)

### 4. Testing (8.4)

- Unit tests for validators (already exist in validation.rs)
- Integration tests for snapshot capture with validation
- Tests for valid and invalid files
- Tests for validation error reporting
- Tests for optional validation

## Implementation Checklist

- [x] JSON validation library (serde_json)
- [x] YAML validation library (serde_yaml)
- [x] ValidationError enum with detailed error info
- [x] FileValidator trait for extensibility
- [x] JsonValidator implementation
- [x] YamlValidator implementation
- [x] ValidatorRegistry for managing validators
- [x] FileSystemSnapshot integration
- [x] Validation result storage in FileMetadata
- [x] Error display in snapshot output
- [ ] Comprehensive integration tests
- [ ] Documentation and examples

## Key Insights

1. **Validation is Non-Blocking**: Validation errors don't fail snapshot capture, they're reported in the snapshot output. This allows developers to see validation issues without breaking tests.

2. **Extensible Design**: The registry pattern allows adding custom validators for other file formats (XML, TOML, etc.) in the future.

3. **Performance**: Validation is fast enough to run on every snapshot capture without noticeable overhead.

4. **Developer Experience**: Clear error messages with line/column info help developers quickly fix validation issues.

## Sources

- serde_json documentation: <https://docs.rs/serde_json/>
- serde_yaml documentation: <https://docs.rs/serde_yaml/>
- Rust error handling best practices: <https://doc.rust-lang.org/book/ch09-00-error-handling.html>
- Validator pattern: <https://en.wikipedia.org/wiki/Visitor_pattern>

## Next Steps

1. Verify JSON validation works correctly with edge cases
2. Verify YAML validation works correctly with edge cases
3. Ensure validation results are properly displayed in snapshots
4. Write comprehensive integration tests
5. Document validation usage and examples
