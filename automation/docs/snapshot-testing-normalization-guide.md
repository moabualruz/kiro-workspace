# Snapshot Testing Normalization Guide

## Introduction

Normalization is the process of replacing volatile data in snapshots with stable placeholders. This ensures that tests remain stable across different runs, environments, and machines.

Without normalization, tests would fail intermittently due to changing timestamps, UUIDs, file paths, and other non-deterministic data. Normalization solves this by replacing these values with consistent placeholders.

## Default Normalization Rules

The snapshot testing system includes five default normalization rules that handle the most common volatile data patterns.

### 1. ISO 8601 Timestamps → `[timestamp]`

**Pattern**: `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z?`

**Matches**:

- `2024-11-18T10:30:00Z`
- `2024-11-18T10:30:00.123Z`
- `2024-11-18T10:30:00`
- `2024-11-18T10:30:00.123456Z`

**Example**:

```
Input:  "Created at 2024-11-18T10:30:00Z"
Output: "Created at [timestamp]"
```

**Use Case**: Any output containing ISO 8601 timestamps

**Why**: Timestamps change with every test run, making snapshots unstable

### 2. UUIDs → `[uuid]`

**Pattern**: `[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}`

**Matches**:

- `550e8400-e29b-41d4-a716-446655440000`
- `a1b2c3d4-e5f6-7890-abcd-ef1234567890`

**Example**:

```
Input:  "ID: 550e8400-e29b-41d4-a716-446655440000"
Output: "ID: [uuid]"
```

**Use Case**: Any output containing UUIDs or GUIDs

**Why**: UUIDs are randomly generated, making snapshots unstable

### 3. Unix Home Paths → `[home]`

**Pattern**: `/(?:home|Users)/[^/\s]+`

**Matches**:

- `/home/alice/project/file.txt`
- `/Users/bob/workspace/src/main.rs`

**Example**:

```
Input:  "/home/alice/project/file.txt"
Output: "[home]/project/file.txt"
```

**Use Case**: Any output containing absolute paths to user home directories

**Why**: Home directory paths are user-specific and machine-specific

### 4. Windows Home Paths → `[home]`

**Pattern**: `C:\\Users\\[^\\]+`

**Matches**:

- `C:\Users\alice\project\file.txt`
- `C:\Users\bob\workspace\src\main.rs`

**Example**:

```
Input:  "C:\\Users\\alice\\project\\file.txt"
Output: "[home]\\project\\file.txt"
```

**Use Case**: Any output containing Windows home directory paths

**Why**: Home directory paths are user-specific and machine-specific

### 5. Temp Directories → `[temp]`

**Pattern**: `/tmp/[a-zA-Z0-9_-]+`

**Matches**:

- `/tmp/rust_test_abc123`
- `/tmp/workspace_xyz789`

**Example**:

```
Input:  "/tmp/rust_test_abc123"
Output: "[temp]"
```

**Use Case**: Any output containing temporary directory paths

**Why**: Temp directory names are generated and vary between runs

## Verifying Normalization

When reviewing snapshots, verify that normalization was applied correctly:

### Good Snapshot (Normalized)

```yaml
---
source: tests/integration_tests.rs
expression: output
---
Exit Code: 0

--- STDOUT ---
✓ Project created successfully
  Name: test-api
  ID: [uuid]
  Created: [timestamp]
  Path: [home]/projects/test-api

--- STDERR ---
```

**Indicators**:

- ✅ Volatile data replaced with placeholders
- ✅ Snapshot is still readable
- ✅ Context is preserved
- ✅ No actual timestamps, UUIDs, or paths

### Bad Snapshot (Not Normalized)

```yaml
---
source: tests/integration_tests.rs
expression: output
---
Exit Code: 0

--- STDOUT ---
✓ Project created successfully
  Name: test-api
  ID: 550e8400-e29b-41d4-a716-446655440000
  Created: 2024-11-18T10:30:00Z
  Path: /home/alice/projects/test-api

--- STDERR ---
```

**Problems**:

- ❌ UUID not normalized
- ❌ Timestamp not normalized
- ❌ Path not normalized
- ❌ Test will fail on next run

## Custom Normalization Rules

For data that doesn't match default rules, create custom normalization rules.

### Creating Custom Rules

Use the `Normalizer::add_rule()` method:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(
    r"pattern",           // Regex pattern to match
    "replacement",        // Replacement string
    "description"         // Human-readable description
)?;
```

### Common Custom Rules

#### Port Numbers

**Pattern**: `r"port:\s*\d+"`

**Replacement**: `"port: [port]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")?;

let output = "Server listening on port: 3000";
let normalized = normalizer.normalize(output);
// Result: "Server listening on port: [port]"
```

#### Process IDs

**Pattern**: `r"pid:\s*\d+"`

**Replacement**: `"pid: [pid]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(r"pid:\s*\d+", "pid: [pid]", "Process IDs")?;

let output = "Process started with pid: 12345";
let normalized = normalizer.normalize(output);
// Result: "Process started with pid: [pid]"
```

#### Version Numbers

**Pattern**: `r"version:\s*\d+\.\d+\.\d+"`

**Replacement**: `"version: [version]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(
    r"version:\s*\d+\.\d+\.\d+",
    "version: [version]",
    "Version numbers"
)?;

let output = "Running version: 1.2.3";
let normalized = normalizer.normalize(output);
// Result: "Running version: [version]"
```

#### API Keys (Security)

**Pattern**: `r"api[_-]?key[\s:=]+[^\s]+"`

**Replacement**: `"api_key: [REDACTED]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(
    r"api[_-]?key[\s:=]+[^\s]+",
    "api_key: [REDACTED]",
    "API keys"
)?;

let output = "api_key: sk_live_abc123xyz789";
let normalized = normalizer.normalize(output);
// Result: "api_key: [REDACTED]"
```

#### Bearer Tokens (Security)

**Pattern**: `r"Bearer [A-Za-z0-9\-._~+/]+=*"`

**Replacement**: `"Bearer [REDACTED]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(
    r"Bearer [A-Za-z0-9\-._~+/]+=*",
    "Bearer [REDACTED]",
    "Bearer tokens"
)?;

let output = "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...";
let normalized = normalizer.normalize(output);
// Result: "Authorization: Bearer [REDACTED]"
```

#### Hex Hashes

**Pattern**: `r"[a-f0-9]{32}"`

**Replacement**: `"[hash]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(r"[a-f0-9]{32}", "[hash]", "MD5 hashes")?;

let output = "Checksum: 5d41402abc4b2a76b9719d911017c592";
let normalized = normalizer.normalize(output);
// Result: "Checksum: [hash]"
```

#### Email Addresses

**Pattern**: `r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}"`

**Replacement**: `"[email]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(
    r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
    "[email]",
    "Email addresses"
)?;

let output = "Sent notification to user@example.com";
let normalized = normalizer.normalize(output);
// Result: "Sent notification to [email]"
```

#### IP Addresses

**Pattern**: `r"\b(?:\d{1,3}\.){3}\d{1,3}\b"`

**Replacement**: `"[ip]"`

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(
    r"\b(?:\d{1,3}\.){3}\d{1,3}\b",
    "[ip]",
    "IP addresses"
)?;

let output = "Connected from 192.168.1.1";
let normalized = normalizer.normalize(output);
// Result: "Connected from [ip]"
```

## Using Custom Normalization in Tests

### With File Snapshots

```rust
#[test]
fn test_with_custom_normalization() {
    use automation::testing::{assert_file_snapshot_with_normalizer, Normalizer};
    
    let mut normalizer = Normalizer::new();
    normalizer.add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")?;
    
    assert_file_snapshot_with_normalizer!(
        "generated_config",
        "config.toml",
        normalizer
    );
}
```

### With Directory Snapshots

```rust
#[test]
fn test_dir_with_custom_normalization() {
    use automation::testing::{assert_dir_snapshot_with_normalizer, Normalizer};
    
    let mut normalizer = Normalizer::new();
    normalizer.add_rule(r"version:\s*\d+\.\d+\.\d+", "version: [version]", "Versions")?;
    
    assert_dir_snapshot_with_normalizer!(
        "project_structure",
        "projects/test-api",
        normalizer
    );
}
```

### With Command Output

```rust
#[test]
fn test_command_with_custom_normalization() {
    use automation::testing::Normalizer;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    let mut normalizer = Normalizer::new();
    normalizer.add_rule(r"pid:\s*\d+", "pid: [pid]", "Process IDs")?;
    
    let output = workspace.run_command(&["status"]);
    let normalized = normalizer.normalize(&output.to_snapshot_string());
    
    insta::assert_snapshot!("status_output", normalized);
}
```

## Regex Pattern Guide

### Basic Patterns

| Pattern | Matches | Example |
|---------|---------|---------|
| `\d` | Any digit | `5` |
| `\d+` | One or more digits | `12345` |
| `\w` | Word character (letter, digit, underscore) | `a`, `1`, `_` |
| `\w+` | One or more word characters | `hello_world` |
| `\s` | Whitespace | space, tab, newline |
| `\s+` | One or more whitespace | `   ` |
| `.` | Any character | `a`, `1`, `!` |
| `.*` | Any characters (greedy) | `hello world` |
| `[abc]` | Any of a, b, or c | `a`, `b`, `c` |
| `[a-z]` | Any lowercase letter | `a`, `b`, `z` |
| `[0-9]` | Any digit | `0`, `5`, `9` |

### Advanced Patterns

| Pattern | Matches | Example |
|---------|---------|---------|
| `^` | Start of line | `^hello` matches "hello world" |
| `$` | End of line | `world$` matches "hello world" |
| `\b` | Word boundary | `\bword\b` matches "word" but not "password" |
| `(?:...)` | Non-capturing group | `(?:foo\|bar)` matches "foo" or "bar" |
| `\|` | OR operator | `foo\|bar` matches "foo" or "bar" |
| `?` | Optional (0 or 1) | `colou?r` matches "color" or "colour" |
| `*` | Zero or more | `ab*c` matches "ac", "abc", "abbc" |
| `+` | One or more | `ab+c` matches "abc", "abbc" (not "ac") |
| `{n}` | Exactly n times | `a{3}` matches "aaa" |
| `{n,m}` | Between n and m times | `a{2,4}` matches "aa", "aaa", "aaaa" |

### Escaping Special Characters

Special regex characters must be escaped with backslash:

| Character | Escaped | Example |
|-----------|---------|---------|
| `.` | `\.` | `\.txt` matches ".txt" |
| `*` | `\*` | `\*` matches "*" |
| `+` | `\+` | `\+` matches "+" |
| `?` | `\?` | `\?` matches "?" |
| `[` | `\[` | `\[` matches "[" |
| `]` | `\]` | `\]` matches "]" |
| `(` | `\(` | `\(` matches "(" |
| `)` | `\)` | `\)` matches ")" |
| `{` | `\{` | `\{` matches "{" |
| `}` | `\}` | `\}` matches "}" |
| `\` | `\\` | `\\` matches "\" |
| `^` | `\^` | `\^` matches "^" |
| `$` | `\$` | `\$` matches "$" |
| `\|` | `\\|` | `\\|` matches "\|" |

### Testing Regex Patterns

Use an online regex tester to verify patterns:

- [regex101.com](https://regex101.com/) - Interactive regex tester
- [regexr.com](https://regexr.com/) - Visual regex tester

**Example**:

1. Go to regex101.com
2. Enter pattern: `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}`
3. Enter test string: `2024-11-18T10:30:00Z`
4. Verify it matches

## Security Considerations

### Protecting Sensitive Data

Always normalize sensitive data before approving snapshots:

#### API Keys

```rust
normalizer.add_rule(
    r"api[_-]?key[\s:=]+[^\s]+",
    "api_key: [REDACTED]",
    "API keys"
)?;
```

#### Passwords

```rust
normalizer.add_rule(
    r"password[\s:=]+[^\s]+",
    "password: [REDACTED]",
    "Passwords"
)?;
```

#### Tokens

```rust
normalizer.add_rule(
    r"Bearer [A-Za-z0-9\-._~+/]+=*",
    "Bearer [REDACTED]",
    "Bearer tokens"
)?;
```

#### Personal Information

```rust
// Email addresses
normalizer.add_rule(
    r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
    "[email]",
    "Email addresses"
)?;

// Phone numbers
normalizer.add_rule(
    r"\b\d{3}[-.]?\d{3}[-.]?\d{4}\b",
    "[phone]",
    "Phone numbers"
)?;

// Social Security Numbers
normalizer.add_rule(
    r"\b\d{3}-\d{2}-\d{4}\b",
    "[ssn]",
    "Social Security Numbers"
)?;
```

### Audit Trail

Always review snapshots before approving:

```bash
cargo insta review
```

This ensures:

- ✅ No sensitive data is committed
- ✅ Changes are intentional
- ✅ Normalization is working correctly

## Troubleshooting

### Issue: Data Not Normalized

**Cause**: Regex pattern doesn't match the data

**Solution**:

1. Test the regex pattern separately
2. Verify the pattern matches your data
3. Check for case sensitivity
4. Ensure special characters are escaped

**Example**:

```rust
// ❌ Pattern doesn't match uppercase UUIDs
normalizer.add_rule(
    r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
    "[uuid]",
    "UUIDs"
)?;

// ✅ Pattern matches both cases
normalizer.add_rule(
    r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
    "[uuid]",
    "UUIDs"
)?;
```

### Issue: Over-Normalization

**Cause**: Pattern is too broad and matches unintended data

**Solution**:

1. Make the pattern more specific
2. Use word boundaries (`\b`)
3. Add context to the pattern

**Example**:

```rust
// ❌ Too broad - matches any 4 digits
normalizer.add_rule(r"\d{4}", "[year]", "Years")?;

// ✅ More specific - matches year pattern
normalizer.add_rule(r"year:\s*\d{4}", "year: [year]", "Years")?;
```

### Issue: Regex Error

**Cause**: Invalid regex pattern

**Solution**:

1. Check regex syntax
2. Escape special characters
3. Use raw strings: `r"pattern"`

**Example**:

```rust
// ❌ Error: unescaped special character
normalizer.add_rule(r"price: $\d+", "price: [price]", "Prices")?;

// ✅ Correct: escaped special character
normalizer.add_rule(r"price: \$\d+", "price: [price]", "Prices")?;
```

## Best Practices

### 1. Use Default Rules First

Start with default normalization:

```rust
let normalizer = Normalizer::new();
```

Only add custom rules for data not covered by defaults.

### 2. Be Specific with Patterns

```rust
// ❌ Too broad
normalizer.add_rule(r"\d+", "[number]", "Numbers")?;

// ✅ Specific
normalizer.add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")?;
```

### 3. Document Custom Rules

```rust
// Normalize generated UUIDs in entity definitions
normalizer.add_rule(
    r#"id: "[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}""#,
    r#"id: "[uuid]""#,
    "Generated UUIDs in entity definitions"
)?;
```

### 4. Test Normalization

Run tests multiple times to verify normalization works:

```bash
for i in {1..5}; do
    cargo test || break
done
```

### 5. Review Snapshots Carefully

Always review snapshots before approving:

```bash
cargo insta review
```

Verify:

- ✅ Sensitive data is redacted
- ✅ Volatile data is normalized
- ✅ Snapshot is readable
- ✅ Changes are intentional

## Summary

Normalization ensures snapshot tests remain stable by:

- ✅ Replacing timestamps with `[timestamp]`
- ✅ Replacing UUIDs with `[uuid]`
- ✅ Replacing paths with `[home]` or `[temp]`
- ✅ Supporting custom rules for other volatile data
- ✅ Protecting sensitive data

Use normalization to:

1. Create stable, reproducible tests
2. Protect sensitive information
3. Focus on meaningful changes
4. Reduce test maintenance

For more information, see:

- [Snapshot Testing Guide](snapshot-testing-guide.md)
- [API Reference](snapshot-testing-api-reference.md)
- [Migration Guide](snapshot-testing-migration-guide.md)
