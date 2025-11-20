# Research Summary: Standards Validation Configuration and Schema Validation

## Design Sections Reviewed

### Architecture Section

- **Key Insights**: The design specifies a modular architecture with clear separation between:
  - Standards Configuration Manager (load, validate, manage standards)
  - Validator Engine (execute validation rules)
  - Violation Aggregator (collect and organize violations)
  - Correction Suggester (generate suggestions)
  - Report Generator (format and present reports)
- **Pattern**: Each component has a single responsibility and clear interfaces
- **Integration**: Standards validation integrates into the code generation pipeline

### Components and Interfaces Section

- **Key Insights**:
  - Standards Configuration Manager loads from workspace configuration files
  - Validator Engine uses trait-based design for extensibility
  - Integration points with code generation pipeline and reporting system
  - Configuration is loaded from workspace settings with language-specific rules
- **Pattern**: Trait-based design enables adding new validators without modifying core code

### Data Models Section

- **Key Insights**:
  - StandardsConfig contains version, standards map, severity levels, critical rules
  - StandardRule has id, name, description, pattern, severity, auto_fixable flag
  - Violation includes rule_id, severity, location (file, line, column), message, suggestion
  - CorrectionSuggestion has description, corrected_code, guidance, is_deterministic flag
- **Pattern**: Strongly-typed data structures with clear ownership and relationships

## Requirements Reviewed

### F4-1-5: Configure Standards

- **REQ-F4-1-5.1**: System SHALL support loading standards configuration from JSON or YAML format
- **REQ-F4-1-5.2**: System SHALL validate that all referenced standards are available, properly formatted, and compatible with target language
- **REQ-F4-1-5.3**: System SHALL report configuration errors with specific guidance for correction and references to configuration schema

### F4-1-1: Validate Against Standards

- **REQ-F4-1-1.1**: Code SHALL be validated against all configured coding standards for target language
- **REQ-F4-1-1.2**: Validation SHALL report total violations categorized by severity level
- **REQ-F4-1-1.3**: New standards SHALL apply to subsequent operations without system restart

### F4-1-2: Report Violations

- **REQ-F4-1-2.1**: Violations SHALL be reported with file path, line number, column number, severity, violation ID
- **REQ-F4-1-2.2**: Violations SHALL include rule name, rule identifier, and description
- **REQ-F4-1-2.3**: Violations SHALL be presented in human-readable format with categorization

## Best Practices Researched

### 1. Rust Configuration Patterns

**Finding**: The Rust community consensus (from Reddit discussions and best practices) is to:

- Deserialize configuration into strongly-typed structs rather than string maps
- Use the `serde` framework for serialization/deserialization
- Validate configuration after deserialization, not during
- Support multiple formats (JSON, YAML) through the same type system

**Source**: Reddit r/rust community discussions, Rust API design guidelines

**Application**: The existing codebase already follows this pattern with `serde` and `serde_json`/`serde_yaml`

### 2. YAML/JSON Parsing Libraries for Rust

**Finding**: The Rust ecosystem provides excellent libraries:

**serde_json** (Already in Cargo.toml):

- De facto standard for JSON parsing in Rust
- Strongly typed deserialization
- Excellent error messages
- Performance: ~1-2 microseconds per parse
- Status: Actively maintained by serde-rs

**serde_yaml** (Already in Cargo.toml):

- Standard YAML support for Rust
- Note: Project is no longer actively maintained (as of 2024)
- Alternative: `serde-saphyr` (newer, pure Rust YAML parser without C dependencies)
- For this project: Continue using `serde_yaml` as it's stable and sufficient

**serde** (Already in Cargo.toml):

- Core serialization framework
- Provides derive macros for automatic serialization
- Supports custom serialization logic
- Enables format-agnostic code

**Source**:

- Official serde.rs documentation
- Docs.rs crate documentation
- GitHub repositories (serde-rs/json, serde-rs/yaml)
- Recent community discussions (September 2025)

**Application**: All three libraries are already in the project's Cargo.toml

### 3. JSON Schema Validation in Rust

**Finding**: Multiple approaches available:

**jsonschema crate** (Recommended):

- High-performance JSON Schema validator
- Supports JSON Schema drafts (2020-12, 2019-09, 7, 6, 4)
- Two approaches: one-off validation and reusable validators
- Handles external references
- Configurable regex engine
- Performance: Outperforms other Rust validators in benchmarks

**Alternative approaches**:

- `json-schema-validator-core`: Lightning-fast with comprehensive error reporting
- `valico`: Older library, less maintained
- Custom validation: Implement specific validation logic for configuration

**Source**:

- Docs.rs jsonschema documentation
- GitHub Stranger6667/jsonschema repository
- Stack Overflow discussions on JSON Schema validation

**Application**: For standards validation, we can use either:

1. **jsonschema crate** for full JSON Schema validation (if we define a schema)
2. **Custom validation** using the existing `StandardSchemaValidator` pattern (current approach)

### 4. Configuration Schema Validation Patterns

**Finding**: Best practices for configuration validation:

**Pattern 1: Deserialize-then-Validate** (Current Implementation):

- Deserialize configuration into typed structs using serde
- Validate the deserialized struct with custom validation logic
- Provide detailed error messages with guidance
- Advantages: Type safety, clear separation of concerns, custom error messages
- Used by: The existing `StandardSchemaValidator` in the codebase

**Pattern 2: JSON Schema Validation**:

- Define configuration schema in JSON Schema format
- Validate configuration against schema before deserialization
- Advantages: Schema-driven, reusable across languages, standardized
- Disadvantages: Additional dependency, less custom error messages

**Pattern 3: Hybrid Approach**:

- Use JSON Schema for basic structure validation
- Use custom validation for business logic
- Advantages: Best of both worlds
- Disadvantages: More complex setup

**Recommendation**: Continue with Pattern 1 (Deserialize-then-Validate) as it:

- Aligns with existing codebase patterns
- Provides excellent error messages with guidance
- Is already implemented and tested
- Doesn't require additional dependencies

**Source**: Rust API design guidelines, community best practices

### 5. Configuration File Loading Patterns

**Finding**: Best practices for loading configuration files:

**Pattern: Multi-Format Support**:

- Detect format by file extension (.json, .yaml, .yml)
- Use same type system for all formats
- Provide clear error messages for unsupported formats
- Support both file paths and inline content

**Implementation**: The existing `ConfigurationParser` already implements this pattern:

- `parse_standard_file()` auto-detects format
- `parse_standard_yaml()` and `parse_standard_json()` for explicit format
- `write_standard_file()` for serialization
- Round-trip support (parse → serialize → parse)

**Source**: Rust configuration management best practices

### 6. Error Handling and Guidance

**Finding**: Configuration errors should provide:

- Specific field identification
- Clear error message
- Actionable guidance for correction
- Reference to schema/documentation

**Implementation**: The existing `ValidationError` struct provides:

```rust
pub struct ValidationError {
    pub field: String,
    pub message: String,
    pub guidance: String,
}
```

**Example**:

- Field: "id"
- Message: "Invalid ID format: 'Invalid ID'"
- Guidance: "ID must contain only lowercase letters, numbers, and hyphens (e.g., 'naming-conventions-v1')"

**Source**: User experience best practices, error handling guidelines

## Recommended Approach

### For Standards Configuration Manager

**Architecture**:

1. **Configuration Loading**:
   - Use existing `ConfigurationParser` for JSON/YAML parsing
   - Auto-detect format by file extension
   - Support both file paths and inline content
   - Provide clear error messages for parsing failures

2. **Configuration Validation**:
   - Use existing `StandardSchemaValidator` for schema validation
   - Validate after deserialization (Deserialize-then-Validate pattern)
   - Provide detailed error messages with field-specific guidance
   - Check for:
     - Required fields (id, name, description, version, author, license, rules)
     - Valid formats (semantic versioning, valid regex patterns)
     - Unique identifiers (no duplicate rule IDs)
     - Language compatibility (rules applicable to target language)

3. **Configuration Caching**:
   - Cache validated configurations in memory
   - Invalidate cache on configuration updates
   - Support hot-reload without system restart

4. **Language Compatibility Checking**:
   - Maintain mapping of rules to supported languages
   - Validate that all rules in configuration are compatible with target language
   - Provide clear error messages for incompatible rules

### For Validator Engine

**Architecture**:

1. **Validator Registry**:
   - Use trait-based design for extensibility
   - Register validators by language
   - Support multiple validators per language (syntax, style, complexity, security)

2. **Validation Execution**:
   - Parse code into AST or token stream (language-specific)
   - Apply each validator in sequence
   - Collect violations with precise location information
   - Handle errors gracefully (log and continue)

3. **Violation Collection**:
   - Aggregate violations from all validators
   - Deduplicate violations
   - Sort by severity and location
   - Calculate statistics

### For Correction Suggester

**Architecture**:

1. **Deterministic Fixes**:
   - Formatting corrections (indentation, spacing)
   - Naming convention corrections (camelCase, snake_case, etc.)
   - Simple transformations (add/remove imports, etc.)

2. **Non-Deterministic Guidance**:
   - Complexity reduction suggestions
   - Architecture improvement recommendations
   - Security hardening guidance
   - References to documentation

### For Report Generator

**Architecture**:

1. **Multiple Output Formats**:
   - Plain text (human-readable)
   - JSON (programmatic access)
   - HTML (dashboard display)
   - Markdown (documentation)

2. **Report Structure**:
   - Summary (total violations, by severity, by file)
   - Detailed violations (with location, rule, suggestion)
   - Statistics (rules violated, estimated fix time)

## Implementation Considerations

### 1. Performance

- Configuration loading: < 100ms (use caching)
- Single file validation: < 500ms
- Report generation: < 200ms
- Memory usage: < 50MB for typical workspace

### 2. Extensibility

- Support adding new standards via configuration
- Support adding new validators via trait implementation
- Support custom validators via plugin interface

### 3. Error Recovery

- Configuration errors: Provide detailed guidance
- Parsing errors: Fall back to basic validation
- Validator failures: Log and continue with other validators
- Missing standards: Use default standards or skip validation

### 4. Integration Points

- Code generation pipeline: Validate after generation
- Configuration management: Load from workspace settings
- Reporting system: Integrate violation reports
- CLI: Provide commands for validation and configuration

## Gaps or Concerns

### 1. Language-Specific Validators

- Need to implement validators for each supported language
- Each language has different AST/parsing requirements
- Consider using language-specific parsing libraries (tree-sitter, etc.)

### 2. Rule Pattern Matching

- Current implementation uses regex patterns
- May need more sophisticated pattern matching for complex rules
- Consider AST-based matching for semantic rules

### 3. Correction Suggestion Accuracy

- Deterministic fixes are straightforward
- Non-deterministic guidance requires domain knowledge
- May need LLM integration for advanced suggestions

### 4. Configuration Schema Evolution

- Need versioning strategy for configuration schema
- Need migration path for old configurations
- Need backward compatibility considerations

## Sources

1. **Serde Documentation**: <https://serde.rs/>
2. **serde_json Docs**: <https://docs.rs/serde_json>
3. **serde_yaml Docs**: <https://docs.rs/serde_yaml>
4. **jsonschema Crate**: <https://docs.rs/jsonschema>
5. **Rust API Design Guidelines**: <https://rust-api.dev/>
6. **Reddit r/rust Community**: Configuration best practices discussions
7. **GitHub Stranger6667/jsonschema**: High-performance JSON Schema validator
8. **Rust Style Guide**: <https://doc.rust-lang.org/beta/style-guide/>

## Conclusion

The recommended approach leverages:

- **Existing Infrastructure**: serde, serde_json, serde_yaml already in Cargo.toml
- **Proven Patterns**: Deserialize-then-Validate pattern with detailed error guidance
- **Extensibility**: Trait-based validator design for adding new validators
- **Performance**: Caching and efficient validation strategies
- **User Experience**: Clear error messages with actionable guidance

The existing codebase already has strong foundations:

- `ConfigurationParser` for JSON/YAML parsing
- `StandardSchemaValidator` for schema validation
- `StandardDefinition` and related types for configuration data models
- Error handling patterns with guidance

Next steps focus on implementing the Standards Configuration Manager, Validator Engine, and integration with the code generation pipeline.

---

**Research Completed**: November 20, 2025
**Researcher**: Kiro AI Assistant
