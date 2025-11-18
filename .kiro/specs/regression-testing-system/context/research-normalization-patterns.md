# Research Summary: Normalization Patterns

## Design Sections Reviewed

### Components 2: Normalization System (Design Document)

- **Purpose**: Replace volatile data with stable placeholders to prevent false test failures
- **Architecture**: `Normalizer` struct with `NormalizationRule` collection
- **Key Insight**: Use regex-based replacements applied sequentially to text
- **Integration**: Works with `insta::Settings` filters for seamless snapshot testing
- **Extensibility**: Support both default rules and custom per-test rules

**Key Design Decisions**:

- Regex-based pattern matching for flexibility
- Sequential rule application (order matters)
- Descriptive placeholders (`[timestamp]`, `[uuid]`, `[home]`)
- Integration with `insta` filter mechanism
- Support for custom rules via `add_rule()` method

## Requirements Reviewed

### Requirement 7: Volatile Data Normalization

**Key Constraints**:

- Must provide normalization configuration mechanism
- Must normalize ISO 8601 timestamps before comparison
- Must normalize UUIDs before comparison
- Must normalize absolute file paths before comparison
- Must support custom normalization rules per test
- Must apply to stdout, stderr, and file contents
- Must use redaction syntax compatible with `insta`

**Acceptance Criteria Impact**:

- Need default rules for common patterns (timestamps, UUIDs, paths)
- Need mechanism to add custom rules
- Need integration with `insta::Settings` filters
- Need to work across different output types

### Requirement 23: Custom Normalization Rules

**Key Constraints**:

- Must support inline normalization rules in test code
- Must support global normalization rules in configuration
- Must support regex-based normalization patterns
- Must support function-based normalization for complex cases
- Must document common normalization patterns

**Acceptance Criteria Impact**:

- `add_rule()` method for inline custom rules
- `Normalizer::new()` for default global rules
- Regex patterns as primary mechanism
- Documentation of all default rules with examples

## Best Practices Researched

### 1. Insta Filter Mechanism

**Source**: <https://insta.rs/docs/filters/>

**How Filters Work**:

- Filters are regex patterns with replacement strings
- Applied to snapshot content before persistence
- Configured via `Settings::add_filter(pattern, replacement)`
- Multiple filters can be chained
- Filters are applied in order of addition

**Example**:

```rust
let mut settings = insta::Settings::clone_current();
settings.add_filter(r"\d{4}-\d{2}-\d{2}", "[date]");
settings.add_filter(r"[0-9a-f]{32}", "[hash]");
settings.bind(|| {
    insta::assert_snapshot!("output", text);
});
```

**Best Practice**: Use descriptive placeholders that indicate what was replaced

### 2. Common Volatile Data Patterns

**Timestamps**:

- **ISO 8601**: `2024-11-18T10:30:00Z`, `2024-11-18T10:30:00.123Z`
- **Pattern**: `r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z?"`
- **Placeholder**: `[timestamp]`
- **Rationale**: Timestamps change on every test run

**UUIDs**:

- **Format**: `550e8400-e29b-41d4-a716-446655440000`
- **Pattern**: `r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"`
- **Placeholder**: `[uuid]`
- **Rationale**: UUIDs are randomly generated

**Unix Home Paths**:

- **Format**: `/home/username/`, `/Users/username/`
- **Pattern**: `r"/(?:home|Users)/[^/\s]+"`
- **Placeholder**: `[home]`
- **Rationale**: User-specific paths vary by environment

**Windows Home Paths**:

- **Format**: `C:\Users\username\`
- **Pattern**: `r"C:\\Users\\[^\\]+"`
- **Placeholder**: `[home]`
- **Rationale**: Windows user paths vary by environment

**Temp Directories**:

- **Format**: `/tmp/abc123/`, `/var/tmp/xyz789/`
- **Pattern**: `r"/tmp/[a-zA-Z0-9_-]+"`
- **Placeholder**: `[temp]`
- **Rationale**: Temp directory names are randomly generated

### 3. Regex Pattern Best Practices

**Source**: Rust regex crate documentation

**Pattern Design**:

- **Be Specific**: Match exactly what you want to replace
- **Use Character Classes**: `[0-9a-f]` instead of `.` for hex digits
- **Anchor When Needed**: Use `\b` for word boundaries
- **Escape Special Chars**: `\.`, `\[`, `\]`, `\(`, `\)`, etc.
- **Test Patterns**: Verify patterns match expected inputs

**Common Pitfalls**:

- ❌ Too greedy: `.*` matches too much
- ❌ Too specific: Pattern doesn't match variations
- ❌ Unescaped special chars: `[` without `\[`
- ❌ Wrong character class: `[a-z]` doesn't match uppercase

**Best Practice**: Test regex patterns with multiple examples before using

### 4. Normalization Order

**Source**: Design document and insta behavior

**Rule Application Order**:

1. Rules are applied in the order they are added
2. Each rule transforms the entire text
3. Later rules see the output of earlier rules
4. Order matters when patterns overlap

**Example**:

```rust
// If we have: "2024-11-18T10:30:00Z"
// Rule 1: r"\d{4}-\d{2}-\d{2}" → "[date]"
// Result: "[date]T10:30:00Z"
// Rule 2: r"T\d{2}:\d{2}:\d{2}Z" → "[time]"
// Result: "[date][time]"
```

**Best Practice**: Order rules from most specific to least specific

### 5. Cross-Platform Path Normalization

**Challenge**: Different path separators and formats across platforms

**Unix Paths**:

- Forward slashes: `/home/user/project`
- Case-sensitive
- No drive letters

**Windows Paths**:

- Backslashes: `C:\Users\user\project`
- Case-insensitive
- Drive letters

**Solution**:

- Normalize both formats to same placeholder
- Use separate patterns for Unix and Windows
- Test on both platforms if possible

**Example**:

```rust
// Unix: /home/user → [home]
// Windows: C:\Users\user → [home]
// Result: Both become [home] in snapshots
```

### 6. Security Considerations

**Source**: Security best practices and HIPAA requirements

**Never Snapshot Sensitive Data**:

- ❌ Passwords
- ❌ API keys
- ❌ Authentication tokens
- ❌ Credit card numbers
- ❌ Social security numbers
- ❌ Personal health information (PHI)

**Redaction Patterns for Security**:

```rust
// API keys
r"(api[_-]?key|token)[\s:=]+[^\s]+" → "$1: [REDACTED]"

// Bearer tokens
r"Bearer [A-Za-z0-9\-._~+/]+=*" → "Bearer [REDACTED]"

// Email addresses (if PII)
r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b" → "[email]"
```

**Best Practice**: Review snapshots for sensitive data before committing

### 7. Performance Considerations

**Source**: Rust regex performance characteristics

**Regex Compilation**:

- Regex compilation is expensive
- Compile once, reuse many times
- Store compiled `Regex` in struct, not string

**Pattern Complexity**:

- Simple patterns are faster
- Avoid backtracking (e.g., `.*` followed by specific pattern)
- Use non-capturing groups `(?:...)` when possible

**Best Practice**: Pre-compile all regex patterns in `Normalizer::new()`

## Recommended Approach

Based on design, requirements, and research:

### 1. Normalizer Structure

```rust
pub struct Normalizer {
    rules: Vec<NormalizationRule>,
}

pub struct NormalizationRule {
    pattern: Regex,        // Pre-compiled for performance
    replacement: String,   // Placeholder text
    description: String,   // Human-readable explanation
}
```

**Rationale**:

- Pre-compiled regex for performance
- Description for documentation and debugging
- Vec allows ordered rule application

### 2. Default Rules

Implement these default rules in `Normalizer::new()`:

1. **ISO 8601 Timestamps** → `[timestamp]`
2. **UUIDs** → `[uuid]`
3. **Unix Home Paths** → `[home]`
4. **Windows Home Paths** → `[home]`
5. **Temp Directories** → `[temp]`

**Rationale**: Cover most common volatile data patterns

### 3. Custom Rules API

```rust
impl Normalizer {
    pub fn add_rule(&mut self, pattern: &str, replacement: &str, description: &str) -> Result<()> {
        // Compile regex, return error if invalid
        // Add to rules vector
    }
}
```

**Rationale**: Simple API for test-specific normalization

### 4. Integration with Insta

```rust
pub fn with_normalization<F>(normalizer: &Normalizer, f: F)
where
    F: FnOnce(),
{
    let mut settings = insta::Settings::clone_current();
    
    for rule in &normalizer.rules {
        settings.add_filter(rule.pattern.as_str(), &rule.replacement);
    }
    
    settings.bind(f);
}
```

**Rationale**: Seamless integration with insta's filter mechanism

### 5. Direct Normalization

```rust
impl Normalizer {
    pub fn normalize(&self, text: &str) -> String {
        let mut result = text.to_string();
        for rule in &self.rules {
            result = rule.pattern.replace_all(&result, &rule.replacement).to_string();
        }
        result
    }
}
```

**Rationale**: Allow normalization outside of insta context (e.g., for file contents)

## Implementation Considerations

### 1. Error Handling

- Invalid regex patterns should return `Result<()>`
- Use `thiserror` for error types
- Provide helpful error messages

### 2. Documentation

- Document each default rule with examples
- Show before/after for each pattern
- Explain why each rule is needed

### 3. Testing

- Test each default rule individually
- Test custom rule addition
- Test multiple rules applied together
- Test rule order matters

### 4. Extensibility

- Make it easy to add new default rules
- Support function-based normalization (future)
- Consider configuration file for global rules (future)

## Gaps or Concerns

### 1. Function-Based Normalization

- **Gap**: Requirement 23.4 mentions function-based normalization
- **Current Solution**: Regex-based only
- **Future Enhancement**: Add `add_dynamic_rule()` with closure parameter
- **Priority**: Should Have (not Must Have)

### 2. Global Configuration

- **Gap**: Requirement 23.2 mentions global normalization rules in configuration
- **Current Solution**: Default rules in code
- **Future Enhancement**: Load rules from `insta.yaml` or separate config
- **Priority**: Should Have (not Must Have)

### 3. Pattern Conflicts

- **Concern**: Overlapping patterns may cause unexpected results
- **Mitigation**: Document rule order, test thoroughly
- **Best Practice**: Order rules from specific to general

### 4. Windows Path Escaping

- **Concern**: Backslashes need double-escaping in regex
- **Solution**: Use raw strings `r"C:\\Users\\[^\\]+"` in Rust
- **Testing**: Test on Windows platform

## Sources

1. **Insta Filters Documentation**: <https://insta.rs/docs/filters/>
2. **Rust Regex Crate**: <https://docs.rs/regex/latest/regex/>
3. **Design Document**: `.kiro/specs/regression-testing-system/design.md` (Components 2)
4. **Requirements Document**: `.kiro/specs/regression-testing-system/requirements.md` (Req 7, 23)
5. **Previous Research**: `research-snapshot-patterns.md` (Section 7)

## Next Steps

1. ✅ Research complete - documented normalization patterns
2. ⏭️ Implement `Normalizer` struct (Task 3.1)
3. ⏭️ Add default normalization rules (Task 3.2)
4. ⏭️ Implement insta settings integration (Task 3.3)
5. ⏭️ Write unit tests for normalization (Task 3.4)
