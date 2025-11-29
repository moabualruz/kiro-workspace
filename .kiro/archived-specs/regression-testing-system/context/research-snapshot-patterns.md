# Research Summary: Snapshot Testing Patterns in Rust Ecosystem

## Design Sections Reviewed

### Architecture (Design Document)

- **Hybrid Solution**: Combine `insta` for value/text snapshots with custom file system snapshot handling
- **Key Insight**: `insta` is mature and proven for value snapshots, but custom code is needed for directory tree snapshots
- **Integration Points**: Leverage existing `assert_cmd` and `E2ETestWorkspace` infrastructure
- **Component Layering**: Test Layer → Snapshot API → Value/File Snapshots → Normalization → Comparison → Approval

### Components 1-2 (Design Document)

- **Component 1 - Snapshot Test API**: Provides ergonomic macros (`assert_snapshot!`, `assert_file_snapshot!`, `assert_dir_snapshot!`)
- **Component 2 - Normalization System**: Regex-based replacements for timestamps, UUIDs, paths with support for custom rules
- **Key Design Decision**: Re-export `insta` macros and extend with custom file system snapshot capabilities

## Requirements Reviewed

### Requirement 1: Snapshot Capture for CLI Output

- **Key Constraint**: Must capture stdout and stderr while preserving exact formatting including whitespace
- **Acceptance Criteria**: Support multiple command executions per test, warn on snapshots > 10KB
- **Implementation Note**: `insta` handles this natively with `assert_snapshot!` macro

### Requirement 2: Snapshot Capture for Generated Files

- **Key Constraint**: Must capture complete directory structures and file contents
- **Acceptance Criteria**: Preserve metadata, support glob patterns, hash binary files instead of storing contents
- **Implementation Note**: Requires custom implementation as `insta` doesn't handle file systems directly

### Requirement 3: Approved Snapshot Management

- **Key Constraint**: Store snapshots in dedicated directory structure organized by test module/name
- **Acceptance Criteria**: Support inline and external snapshots, version with Git, treat missing snapshots as requiring approval
- **Implementation Note**: `insta` provides this out-of-the-box with `.snap` files in `tests/snapshots/`

## Best Practices Researched

### 1. Insta Snapshot Library (v1.34+)

**Source**: <https://insta.rs/docs/>

**Key Features**:

- **Multiple Snapshot Types**: `assert_snapshot!` (string), `assert_debug_snapshot!`, `assert_yaml_snapshot!`, `assert_json_snapshot!`
- **Inline Snapshots**: Store snapshots directly in test source code with `@"inline content"` syntax
- **External Snapshots**: Store in separate `.snap` files in `tests/snapshots/` directory
- **Automatic Organization**: Prepends module name to snapshot files for clear organization
- **Cargo Integration**: Works seamlessly with `cargo test` and provides `cargo insta` CLI tool

**Snapshot File Format**:

```yaml
---
source: tests/integration_tests.rs
expression: output
---
[snapshot content here]
```

**Best Practice**: Use external snapshots for large outputs, inline snapshots for small, focused assertions

### 2. Redactions (Structured Data)

**Source**: <https://insta.rs/docs/redactions/>

**Purpose**: Replace values in structured data (JSON/YAML) before snapshot comparison

**Selector Syntax**:

- `.key` - selects a specific key
- `[index]` - selects array index
- `[]` - selects all array items
- `[start:end]` - slice notation
- `.*` - all keys at depth
- `.**` - deep match (recursive)

**Static Redactions**:

```rust
insta::assert_yaml_snapshot!(&user, {
    ".id" => "[uuid]",
    ".created_at" => "[timestamp]"
});
```

**Dynamic Redactions**:

```rust
insta::assert_yaml_snapshot!(&user, {
    ".id" => insta::dynamic_redaction(|value, _path| {
        // Validate format before redacting
        assert!(value.as_str().unwrap().contains('-'));
        "[uuid]"
    })
});
```

**Sorted Redactions**: For non-deterministic collections (HashSet, HashMap)

```rust
insta::assert_json_snapshot!(&user, {
    ".flags" => insta::sorted_redaction()
});
```

**Best Practice**: Use redactions for structured data (JSON/YAML), filters for plain text

### 3. Filters (String-Based Normalization)

**Source**: <https://insta.rs/docs/filters/>

**Purpose**: Apply regex-based replacements to snapshot strings before persistence

**Configuration via Settings**:

```rust
insta::with_settings!({filters => vec![
    (r"\b[[:xdigit:]]{32}\b", "[UID]"),
    (r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}", "[timestamp]"),
    (r"/home/[^/]+", "[home]"),
]}, {
    insta::assert_snapshot!(...);
});
```

**Key Patterns for CLI Output**:

- **Timestamps**: `r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z?"` → `[timestamp]`
- **UUIDs**: `r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"` → `[uuid]`
- **Unix Paths**: `r"/(?:home|Users)/[^/\s]+"` → `[home]`
- **Windows Paths**: `r"C:\\Users\\[^\\]+"` → `[home]`
- **Temp Dirs**: `r"/tmp/[a-zA-Z0-9_-]+"` → `[temp]`

**Best Practice**: Use filters for plain text snapshots (stdout/stderr), redactions for structured data

### 4. Assert_cmd Integration

**Source**: <https://docs.rs/assert_cmd/latest/assert_cmd/>

**Purpose**: Test CLI applications with ergonomic assertions

**Key Features**:

- `Command::cargo_bin("binary_name")` - Get path to compiled binary
- `.args(&["arg1", "arg2"])` - Pass arguments
- `.current_dir(path)` - Set working directory
- `.assert()` - Get assertions on output
- `.output()` - Get raw output for custom processing

**Integration Pattern**:

```rust
use assert_cmd::Command;

let output = Command::cargo_bin("wst")?
    .args(&["scaffold", "--name", "test"])
    .current_dir(&workspace.root)
    .output()?;

let stdout = String::from_utf8_lossy(&output.stdout);
let stderr = String::from_utf8_lossy(&output.stderr);

insta::assert_snapshot!("scaffold_output", format!(
    "Exit Code: {}\n\n--- STDOUT ---\n{}\n\n--- STDERR ---\n{}",
    output.status.code().unwrap_or(-1),
    stdout,
    stderr
));
```

**Best Practice**: Combine stdout, stderr, and exit code into single snapshot for complete verification

### 5. Settings and Configuration

**Source**: <https://insta.rs/docs/settings/>

**insta.yaml Configuration**:

```yaml
snapshot_path: "tests/snapshots"
snapshot_update: "new"  # or "always", "unseen"
prepend_module_to_snapshot: true
```

**Programmatic Settings**:

```rust
let mut settings = insta::Settings::clone_current();
settings.set_snapshot_path("tests/snapshots");
settings.set_prepend_module_to_snapshot(true);
settings.add_filter(r"\d{4}-\d{2}-\d{2}", "[date]");
settings.bind(|| {
    // Tests run with these settings
    insta::assert_snapshot!(...);
});
```

**Best Practice**: Use `insta.yaml` for project-wide settings, programmatic settings for test-specific customization

### 6. Cargo Insta CLI Tool

**Source**: <https://insta.rs/docs/cli/>

**Key Commands**:

- `cargo insta test` - Run tests and collect snapshots
- `cargo insta review` - Interactive review of pending snapshots
- `cargo insta accept` - Accept all pending snapshots
- `cargo insta reject` - Reject all pending snapshots
- `cargo insta pending-snapshots` - List pending snapshots

**Review Workflow**:

1. Run `cargo test` - Tests fail if snapshots don't match
2. Run `cargo insta review` - Interactive diff review
3. Press `a` to accept, `r` to reject, `s` to skip
4. Approved snapshots are committed to Git

**CI/CD Integration**:

```bash
# Fail if there are pending snapshots
cargo insta test --check
```

**Best Practice**: Use `cargo insta review` for local development, `cargo insta test --check` in CI

### 7. Normalization Strategies from Discovery

**From Design Document Appendix D**:

**Volatile Data Patterns**:

- **Timestamps**: ISO 8601, Unix timestamps, relative times
- **Identifiers**: UUIDs, auto-increment IDs, random strings
- **Paths**: Absolute paths, temp directories, user home directories
- **System Info**: Hostnames, IP addresses, process IDs
- **Randomness**: Random seeds, generated names

**Normalization Approach**:

1. **Identify Volatile Data**: Review test outputs to find changing values
2. **Create Regex Patterns**: Write patterns that match the volatile data
3. **Choose Placeholders**: Use descriptive placeholders like `[timestamp]`, `[uuid]`, `[home]`
4. **Apply Consistently**: Use same placeholders across all tests
5. **Document Patterns**: Explain why each pattern is needed

**Security Consideration**: Never snapshot sensitive data (passwords, API keys, tokens) - always redact

## Recommended Approach

Based on design, requirements, and research findings:

### Phase 1: Foundation (Current Task)

1. **Add Dependencies**: `insta` with `yaml`, `json`, `redactions` features
2. **Create Module Structure**: `src/testing/` with `snapshot.rs`, `normalization.rs`, `error.rs`
3. **Configure Insta**: Create `insta.yaml` with snapshot path and module prepending
4. **Re-export Insta**: Make `insta` macros available through our testing module

### Phase 2: Normalization System

1. **Build Normalizer Struct**: Encapsulate normalization rules
2. **Default Rules**: Timestamps, UUIDs, paths (Unix and Windows)
3. **Custom Rules**: Allow tests to add their own patterns
4. **Settings Integration**: Wrap `insta::Settings` with normalization

### Phase 3: File System Snapshots

1. **Custom Implementation**: `insta` doesn't handle file systems
2. **Directory Traversal**: Recursive capture with sorting for consistency
3. **File Content Handling**: Text files inline, binary files as hashes
4. **Serialization**: Human-readable tree format for snapshots

### Phase 4: Test Workspace Integration

1. **Extend E2ETestWorkspace**: Add snapshot methods
2. **Command Execution**: Capture stdout, stderr, exit code
3. **Combined Snapshots**: Single snapshot for complete command output
4. **File Snapshots**: Snapshot generated files and directories

## Implementation Considerations

### 1. Dependency Management

- Use `insta` v1.34+ for latest features
- Enable `yaml`, `json`, `redactions` features
- `similar` crate is used internally by `insta` for diffs
- `sha2` needed for binary file hashing

### 2. Module Organization

- Keep snapshot logic separate from main codebase
- Re-export `insta` for convenience
- Provide higher-level abstractions for common patterns
- Document all public APIs

### 3. Normalization Strategy

- Start with common patterns (timestamps, UUIDs, paths)
- Make it easy to add custom rules per test
- Preserve readability in snapshots
- Document all normalization rules

### 4. File System Snapshots

- Sort entries for deterministic output
- Limit text file preview to first 20 lines
- Hash large binary files (> 1MB)
- Include file sizes and metadata

### 5. Testing the Testing System

- Write unit tests for normalization
- Test file system snapshot capture
- Verify snapshot serialization
- Meta-test: snapshot the normalizer output

## Gaps or Concerns

### 1. Binary File Handling

- **Gap**: `insta` doesn't have built-in binary snapshot support
- **Solution**: Use `sha2` to hash binary files and snapshot the hash
- **Trade-off**: Can't see binary content in diffs, but ensures consistency

### 2. Large Snapshot Management

- **Concern**: Snapshots can grow large and bloat repository
- **Mitigation**: Warn on snapshots > 10KB (Requirement 1.5)
- **Best Practice**: Keep snapshots focused, use selective capture

### 3. Snapshot Drift

- **Concern**: Snapshots may become outdated as code evolves
- **Mitigation**: Regular review, clear approval workflow
- **Tool Support**: `cargo insta` makes review easy

### 4. Cross-Platform Paths

- **Concern**: Path separators differ between Unix and Windows
- **Solution**: Normalize both Unix (`/home/user`) and Windows (`C:\Users\user`) paths
- **Testing**: Test normalization on both platforms

### 5. Performance Overhead

- **Concern**: Snapshot comparison adds overhead to tests
- **Target**: < 10% overhead (Design Goal 4)
- **Optimization**: Cache snapshots, parallelize where possible

## Sources

1. **Insta Documentation**: <https://insta.rs/docs/>
2. **Insta API Docs**: <https://docs.rs/insta/latest/insta/>
3. **Insta Redactions**: <https://insta.rs/docs/redactions/>
4. **Insta Filters**: <https://insta.rs/docs/filters/>
5. **Cargo Insta CLI**: <https://insta.rs/docs/cli/>
6. **Assert_cmd Docs**: <https://docs.rs/assert_cmd/latest/assert_cmd/>
7. **Design Document**: `.kiro/specs/regression-testing-system/design.md`
8. **Requirements Document**: `.kiro/specs/regression-testing-system/requirements.md`

## Next Steps

1. ✅ Research complete - documented findings
2. ⏭️ Add dependencies to `Cargo.toml` (Task 1.1)
3. ⏭️ Create testing module structure (Task 1.2)
4. ⏭️ Configure insta snapshot settings (Task 1.3)
