# Design Document: Regression Testing System

## Overview

This document provides the technical design for a snapshot-based regression testing system for the Rust CLI automation tool (`wst`). The system extends the existing test infrastructure with automatic output capture, comparison against approved baselines, and an explicit approval workflow.

### Design Goals

1. **Seamless Integration**: Work with existing `cargo test` and `E2ETestWorkspace`
2. **Developer-Friendly**: Simple API, clear diffs, easy approval
3. **Reliable**: Minimize false positives through normalization
4. **Performant**: < 10% overhead vs. current tests
5. **Maintainable**: Clear organization, self-documenting

### Technology Stack

- **Snapshot Library**: `insta` v1.34+ (industry standard)
- **CLI Testing**: `assert_cmd` v2.0+ (already in use)
- **Diff Generation**: `similar` v2.3+ (used by insta)
- **File System**: Custom snapshot handler extending `E2ETestWorkspace`
- **Serialization**: `serde_json` and `serde_yaml` (already in use)

### Architecture Approach

**Hybrid Solution**: Combine `insta` for value/text snapshots with custom file system snapshot handling.

**Rationale**:

- `insta` is mature and proven for value snapshots
- Custom code needed for directory tree snapshots
- Leverage existing `assert_cmd` and `E2ETestWorkspace`
- Maintain compatibility with Rust testing conventions

---

## Architecture

### System Components

```
┌─────────────────────────────────────────────────────────────┐
│                    Test Layer                                │
│  (Rust #[test] functions using cargo test)                  │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                 Snapshot Test API                            │
│  (assert_snapshot!, assert_file_snapshot!)                   │
└────────────────────────┬────────────────────────────────────┘
                         │
         ┌───────────────┴───────────────┐
         ▼                               ▼
┌──────────────────┐          ┌──────────────────────┐
│  Value Snapshots │          │  File System         │
│  (insta crate)   │          │  Snapshots (custom)  │
└────────┬─────────┘          └──────────┬───────────┘
         │                               │
         └───────────────┬───────────────┘
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              Normalization Layer                             │
│  (Timestamps, UUIDs, Paths, Custom Rules)                    │
└────────────────────────┬────────────────────────────────────┘
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              Comparison Engine                               │
│  (Diff generation, Change detection)                         │
└────────────────────────┬────────────────────────────────────┘
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              Approval Workflow                               │
│  (cargo insta review, Manual approval)                       │
└─────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

**Test Layer**:

- Execute CLI commands via `assert_cmd`
- Capture outputs
- Call snapshot assertion APIs
- Define test scenarios

**Snapshot Test API**:

- Provide ergonomic macros for snapshot assertions
- Route to appropriate snapshot handler (value vs. file)
- Apply normalization rules
- Trigger comparison

**Value Snapshots (insta)**:

- Handle stdout/stderr snapshots
- Store snapshots in `.snap` files
- Generate diffs
- Integrate with cargo

**File System Snapshots (custom)**:

- Capture directory trees
- Store file snapshots
- Compare file contents and structure
- Handle binary files

**Normalization Layer**:

- Apply regex-based replacements
- Handle timestamps, UUIDs, paths
- Support custom rules per test
- Preserve readability

**Comparison Engine**:

- Generate unified diffs
- Detect changes
- Report differences
- Calculate statistics

**Approval Workflow**:

- Review pending changes
- Accept/reject snapshots
- Update approved baselines
- Log approval history

---

## Components and Interfaces

### 1. Snapshot Test API

**Purpose**: Provide ergonomic macros for snapshot assertions in tests

**Public API**:

```rust
// Value snapshot (stdout/stderr)
assert_snapshot!(name, value);
assert_snapshot!(name, value, @"inline snapshot");

// File snapshot
assert_file_snapshot!(name, path);

// Directory snapshot
assert_dir_snapshot!(name, dir_path);

// With normalization
assert_snapshot!(name, value, {
    ".timestamp" => "[timestamp]",
    ".uuid" => "[uuid]"
});

// With settings
let mut settings = insta::Settings::clone_current();
settings.add_filter(r"\d{4}-\d{2}-\d{2}", "[date]");
settings.bind(|| {
    assert_snapshot!(name, value);
});
```

**Implementation**:

```rust
// src/testing/snapshot.rs

pub use insta::{assert_snapshot, Settings};

/// Assert that a file matches its snapshot
#[macro_export]
macro_rules! assert_file_snapshot {
    ($name:expr, $path:expr) => {{
        let content = std::fs::read_to_string($path)
            .expect("Failed to read file for snapshot");
        $crate::testing::snapshot::assert_snapshot!($name, content);
    }};
}

/// Assert that a directory structure matches its snapshot
#[macro_export]
macro_rules! assert_dir_snapshot {
    ($name:expr, $dir:expr) => {{
        let snapshot = $crate::testing::snapshot::capture_dir_snapshot($dir);
        $crate::testing::snapshot::assert_snapshot!($name, snapshot);
    }};
}

/// Capture directory structure as a snapshot string
pub fn capture_dir_snapshot(dir: &Path) -> String {
    let mut output = String::new();
    capture_dir_recursive(dir, dir, &mut output, 0);
    output
}

fn capture_dir_recursive(base: &Path, current: &Path, output: &mut String, depth: usize) {
    let entries = std::fs::read_dir(current)
        .expect("Failed to read directory")
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to collect entries");
    
    let mut entries: Vec<_> = entries.iter().collect();
    entries.sort_by_key(|e| e.path());
    
    for entry in entries {
        let path = entry.path();
        let relative = path.strip_prefix(base).unwrap();
        let indent = "  ".repeat(depth);
        
        if path.is_dir() {
            output.push_str(&format!("{}📁 {}/\n", indent, relative.display()));
            capture_dir_recursive(base, &path, output, depth + 1);
        } else {
            let size = entry.metadata().unwrap().len();
            output.push_str(&format!("{}📄 {} ({} bytes)\n", indent, relative.display(), size));
            
            // For text files, include content
            if is_text_file(&path) {
                let content = std::fs::read_to_string(&path).unwrap();
                let content_lines: Vec<_> = content.lines().take(10).collect();
                for line in content_lines {
                    output.push_str(&format!("{}  | {}\n", indent, line));
                }
                if content.lines().count() > 10 {
                    output.push_str(&format!("{}  | ... ({} more lines)\n", 
                        indent, content.lines().count() - 10));
                }
            }
        }
    }
}

fn is_text_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|s| s.to_str()),
        Some("rs" | "toml" | "md" | "txt" | "json" | "yaml" | "yml")
    )
}
```

---

### 2. Normalization System

**Purpose**: Replace volatile data with stable placeholders

**Architecture**:

```rust
// src/testing/normalization.rs

pub struct Normalizer {
    rules: Vec<NormalizationRule>,
}

pub struct NormalizationRule {
    pattern: Regex,
    replacement: String,
    description: String,
}

impl Normalizer {
    /// Create normalizer with default rules
    pub fn new() -> Self {
        Self {
            rules: vec![
                // Timestamps
                NormalizationRule {
                    pattern: Regex::new(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z?").unwrap(),
                    replacement: "[timestamp]".to_string(),
                    description: "ISO 8601 timestamps".to_string(),
                },
                // UUIDs
                NormalizationRule {
                    pattern: Regex::new(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}").unwrap(),
                    replacement: "[uuid]".to_string(),
                    description: "UUIDs".to_string(),
                },
                // Absolute paths (Unix)
                NormalizationRule {
                    pattern: Regex::new(r"/(?:home|Users)/[^/\s]+").unwrap(),
                    replacement: "[home]".to_string(),
                    description: "Home directory paths".to_string(),
                },
                // Absolute paths (Windows)
                NormalizationRule {
                    pattern: Regex::new(r"C:\\Users\\[^\\]+").unwrap(),
                    replacement: "[home]".to_string(),
                    description: "Windows home directory".to_string(),
                },
                // Temp directories
                NormalizationRule {
                    pattern: Regex::new(r"/tmp/[a-zA-Z0-9_-]+").unwrap(),
                    replacement: "[temp]".to_string(),
                    description: "Temporary directories".to_string(),
                },
            ],
        }
    }
    
    /// Add custom normalization rule
    pub fn add_rule(&mut self, pattern: &str, replacement: &str, description: &str) -> Result<()> {
        self.rules.push(NormalizationRule {
            pattern: Regex::new(pattern)?,
            replacement: replacement.to_string(),
            description: description.to_string(),
        });
        Ok(())
    }
    
    /// Apply all normalization rules to text
    pub fn normalize(&self, text: &str) -> String {
        let mut result = text.to_string();
        for rule in &self.rules {
            result = rule.pattern.replace_all(&result, &rule.replacement).to_string();
        }
        result
    }
}

/// Helper to create insta settings with normalization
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

**Usage Example**:

```rust
#[test]
fn test_with_normalization() {
    let normalizer = Normalizer::new();
    
    with_normalization(&normalizer, || {
        let output = run_command_that_outputs_timestamps();
        assert_snapshot!("command_output", output);
    });
}
```

---

### 3. File System Snapshot Handler

**Purpose**: Capture and compare directory structures

**Architecture**:

```rust
// src/testing/fs_snapshot.rs

pub struct FileSystemSnapshot {
    root: PathBuf,
    entries: Vec<SnapshotEntry>,
}

pub enum SnapshotEntry {
    File {
        path: PathBuf,
        content: FileContent,
        metadata: FileMetadata,
    },
    Directory {
        path: PathBuf,
        children: Vec<SnapshotEntry>,
    },
}

pub enum FileContent {
    Text(String),
    Binary(Vec<u8>),
    Hash(String), // For large binary files
}

pub struct FileMetadata {
    size: u64,
    permissions: Option<u32>,
}

impl FileSystemSnapshot {
    /// Capture snapshot of directory
    pub fn capture(root: &Path) -> Result<Self> {
        let entries = Self::capture_recursive(root, root)?;
        Ok(Self {
            root: root.to_path_buf(),
            entries,
        })
    }
    
    fn capture_recursive(base: &Path, current: &Path) -> Result<Vec<SnapshotEntry>> {
        let mut entries = Vec::new();
        
        for entry in std::fs::read_dir(current)? {
            let entry = entry?;
            let path = entry.path();
            let relative = path.strip_prefix(base).unwrap().to_path_buf();
            
            if path.is_dir() {
                let children = Self::capture_recursive(base, &path)?;
                entries.push(SnapshotEntry::Directory {
                    path: relative,
                    children,
                });
            } else {
                let metadata = FileMetadata {
                    size: entry.metadata()?.len(),
                    permissions: None, // Platform-specific
                };
                
                let content = if Self::is_text_file(&path) {
                    FileContent::Text(std::fs::read_to_string(&path)?)
                } else if metadata.size < 1024 * 1024 {
                    // Small binary files
                    FileContent::Binary(std::fs::read(&path)?)
                } else {
                    // Large files: just hash
                    FileContent::Hash(Self::hash_file(&path)?)
                };
                
                entries.push(SnapshotEntry::File {
                    path: relative,
                    content,
                    metadata,
                });
            }
        }
        
        entries.sort_by(|a, b| a.path().cmp(b.path()));
        Ok(entries)
    }
    
    fn is_text_file(path: &Path) -> bool {
        // Check extension
        matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("rs" | "toml" | "md" | "txt" | "json" | "yaml" | "yml" | "js" | "ts")
        )
    }
    
    fn hash_file(path: &Path) -> Result<String> {
        use sha2::{Sha256, Digest};
        let mut file = std::fs::File::open(path)?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher)?;
        Ok(format!("{:x}", hasher.finalize()))
    }
    
    /// Serialize to string for snapshot comparison
    pub fn to_snapshot_string(&self) -> String {
        let mut output = String::new();
        self.write_entries(&self.entries, &mut output, 0);
        output
    }
    
    fn write_entries(&self, entries: &[SnapshotEntry], output: &mut String, depth: usize) {
        for entry in entries {
            match entry {
                SnapshotEntry::Directory { path, children } => {
                    let indent = "  ".repeat(depth);
                    output.push_str(&format!("{}📁 {}/\n", indent, path.display()));
                    self.write_entries(children, output, depth + 1);
                }
                SnapshotEntry::File { path, content, metadata } => {
                    let indent = "  ".repeat(depth);
                    output.push_str(&format!("{}📄 {} ({} bytes)\n", 
                        indent, path.display(), metadata.size));
                    
                    match content {
                        FileContent::Text(text) => {
                            for line in text.lines().take(20) {
                                output.push_str(&format!("{}  | {}\n", indent, line));
                            }
                            if text.lines().count() > 20 {
                                output.push_str(&format!("{}  | ... ({} more lines)\n",
                                    indent, text.lines().count() - 20));
                            }
                        }
                        FileContent::Binary(_) => {
                            output.push_str(&format!("{}  [binary content]\n", indent));
                        }
                        FileContent::Hash(hash) => {
                            output.push_str(&format!("{}  [hash: {}]\n", indent, hash));
                        }
                    }
                }
            }
        }
    }
}
```

---

### 4. Test Workspace Integration

**Purpose**: Extend `E2ETestWorkspace` with snapshot capabilities

**Architecture**:

```rust
// Extend existing E2ETestWorkspace in tests/common/mod.rs

impl E2ETestWorkspace {
    /// Capture workspace state as snapshot
    pub fn capture_snapshot(&self) -> FileSystemSnapshot {
        FileSystemSnapshot::capture(&self.root)
            .expect("Failed to capture workspace snapshot")
    }
    
    /// Assert workspace matches snapshot
    pub fn assert_workspace_snapshot(&self, name: &str) {
        let snapshot = self.capture_snapshot();
        assert_snapshot!(name, snapshot.to_snapshot_string());
    }
    
    /// Run command and capture output
    pub fn run_command(&self, args: &[&str]) -> CommandOutput {
        let mut cmd = Command::cargo_bin("wst").unwrap();
        cmd.args(args)
            .current_dir(&self.root);
        
        let output = cmd.output().expect("Failed to execute command");
        
        CommandOutput {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
        }
    }
    
    /// Run command and assert output snapshot
    pub fn assert_command_snapshot(&self, name: &str, args: &[&str]) {
        let output = self.run_command(args);
        
        // Normalize output
        let normalizer = Normalizer::new();
        let normalized_stdout = normalizer.normalize(&output.stdout);
        let normalized_stderr = normalizer.normalize(&output.stderr);
        
        // Create combined snapshot
        let snapshot = format!(
            "Exit Code: {}\n\n--- STDOUT ---\n{}\n\n--- STDERR ---\n{}",
            output.exit_code,
            normalized_stdout,
            normalized_stderr
        );
        
        assert_snapshot!(name, snapshot);
    }
}

pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
```

**Usage Example**:

```rust
#[test]
fn test_scaffold_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Run command and snapshot output
    workspace.assert_command_snapshot(
        "scaffold_typescript_nestjs",
        &["scaffold", "--name", "test-api", "--technology", "typescript-nestjs"]
    );
    
    // Snapshot generated files
    workspace.assert_workspace_snapshot("scaffold_typescript_nestjs_files");
}
```

---

### 5. Approval Workflow

**Purpose**: Review and approve snapshot changes

**Integration with cargo insta**:

The system leverages `cargo insta` for the approval workflow:

```bash
# Run tests (will fail if snapshots don't match)
cargo test

# Review pending snapshots
cargo insta review

# Accept all pending snapshots
cargo insta accept

# Reject all pending snapshots
cargo insta reject
```

**Custom Approval Commands** (optional enhancement):

```rust
// src/commands/snapshot.rs

pub fn review_snapshots() -> Result<()> {
    // Launch cargo insta review
    let status = Command::new("cargo")
        .args(&["insta", "review"])
        .status()?;
    
    if !status.success() {
        return Err(anyhow!("Snapshot review failed"));
    }
    
    Ok(())
}

pub fn accept_snapshots(pattern: Option<&str>) -> Result<()> {
    let mut args = vec!["insta", "accept"];
    if let Some(p) = pattern {
        args.push(p);
    }
    
    let status = Command::new("cargo")
        .args(&args)
        .status()?;
    
    if !status.success() {
        return Err(anyhow!("Snapshot acceptance failed"));
    }
    
    Ok(())
}
```

---

## Data Models

### Snapshot Storage Format

**Value Snapshots** (via insta):

```
tests/snapshots/
├── module_name/
│   ├── test_function_name.snap
│   ├── test_function_name@another_snapshot.snap
│   └── ...
└── ...
```

**Snapshot File Format** (`.snap`):

```yaml
---
source: tests/integration_tests.rs
expression: output
---
Exit Code: 0

--- STDOUT ---
✓ Project scaffolded successfully
  Created: test-api/
  Created: test-api/src/
  Created: test-api/Cargo.toml

--- STDERR ---
```

**File System Snapshots**:

```
tests/snapshots/
├── module_name/
│   ├── test_workspace_snapshot.snap
│   └── ...
```

**File System Snapshot Format**:

```
📁 test-api/
  📁 src/
    📄 main.rs (245 bytes)
      | use axum::{Router, routing::get};
      | 
      | #[tokio::main]
      | async fn main() {
      |     let app = Router::new()
      |         .route("/", get(|| async { "Hello, World!" }));
      |     
      |     axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
      |         .serve(app.into_make_service())
      |         .await
      |         .unwrap();
      | }
  📄 Cargo.toml (312 bytes)
    | [package]
    | name = "test-api"
    | version = "0.1.0"
    | edition = "2021"
    | 
    | [dependencies]
    | axum = "0.7"
    | tokio = { version = "1", features = ["full"] }
```

---

## Error Handling

### Error Categories

1. **Snapshot Mismatch**: Expected vs. actual difference
2. **Missing Snapshot**: No approved baseline exists
3. **Capture Failure**: Cannot read file or directory
4. **Normalization Failure**: Invalid regex pattern
5. **Approval Failure**: Cannot update snapshot file

### Error Handling Strategy

```rust
// src/testing/error.rs

#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    #[error("Snapshot mismatch for '{name}': {diff}")]
    Mismatch {
        name: String,
        diff: String,
    },
    
    #[error("No approved snapshot found for '{name}'. Run `cargo insta review` to approve.")]
    MissingSnapshot {
        name: String,
    },
    
    #[error("Failed to capture snapshot: {0}")]
    CaptureFailure(#[from] std::io::Error),
    
    #[error("Invalid normalization pattern: {0}")]
    NormalizationFailure(#[from] regex::Error),
    
    #[error("Failed to approve snapshot: {0}")]
    ApprovalFailure(String),
}
```

### Error Messages

**Snapshot Mismatch**:

```
---- test_scaffold_command stdout ----
Snapshot mismatch for 'scaffold_typescript_nestjs':

--- Expected
+++ Actual
@@ -1,5 +1,5 @@
 Exit Code: 0
 
 --- STDOUT ---
-✓ Project scaffolded successfully
+✓ Project created successfully
   Created: test-api/

Run `cargo insta review` to review and approve changes.
```

**Missing Snapshot**:

```
---- test_new_feature stdout ----
No approved snapshot found for 'new_feature_output'.

This is a new test. Run `cargo insta review` to approve the initial snapshot.
```

---

## Testing Strategy

### Unit Tests

**Test Normalization**:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_timestamp_normalization() {
        let normalizer = Normalizer::new();
        let input = "Created at 2024-11-18T10:30:00Z";
        let output = normalizer.normalize(input);
        assert_eq!(output, "Created at [timestamp]");
    }
    
    #[test]
    fn test_uuid_normalization() {
        let normalizer = Normalizer::new();
        let input = "ID: 550e8400-e29b-41d4-a716-446655440000";
        let output = normalizer.normalize(input);
        assert_eq!(output, "ID: [uuid]");
    }
    
    #[test]
    fn test_path_normalization() {
        let normalizer = Normalizer::new();
        let input = "/home/user/project/file.txt";
        let output = normalizer.normalize(input);
        assert_eq!(output, "[home]/project/file.txt");
    }
}
```

**Test File System Snapshot**:

```rust
#[test]
fn test_capture_directory_snapshot() {
    let temp_dir = TempDir::new().unwrap();
    let root = temp_dir.path();
    
    // Create test structure
    std::fs::create_dir(root.join("src")).unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"test\"").unwrap();
    
    // Capture snapshot
    let snapshot = FileSystemSnapshot::capture(root).unwrap();
    let snapshot_str = snapshot.to_snapshot_string();
    
    // Verify structure
    assert!(snapshot_str.contains("📁 src/"));
    assert!(snapshot_str.contains("📄 src/main.rs"));
    assert!(snapshot_str.contains("📄 Cargo.toml"));
}
```

### Integration Tests

**Test Complete Workflow**:

```rust
#[test]
fn test_snapshot_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // First run: creates pending snapshot
    workspace.assert_command_snapshot(
        "scaffold_basic",
        &["scaffold", "--name", "test", "--skip-deps"]
    );
    
    // Snapshot should be pending (test would fail here in real scenario)
    // After approval with `cargo insta accept`, test passes
    
    // Second run: matches approved snapshot
    workspace.assert_command_snapshot(
        "scaffold_basic",
        &["scaffold", "--name", "test", "--skip-deps"]
    );
}
```

### Snapshot Tests for Snapshot System

**Meta-Testing**:

```rust
#[test]
fn test_normalizer_output() {
    let normalizer = Normalizer::new();
    let input = "Timestamp: 2024-11-18T10:30:00Z, UUID: 550e8400-e29b-41d4-a716-446655440000";
    let output = normalizer.normalize(input);
    
    // Snapshot the normalizer output itself
    assert_snapshot!("normalizer_output", output);
}
```

---

## Performance Considerations

### Optimization Strategies

1. **Lazy Snapshot Loading**: Only load snapshots when needed
2. **Parallel Test Execution**: Tests remain independent
3. **Incremental Comparison**: Only compare changed files
4. **Snapshot Caching**: Cache parsed snapshots
5. **Binary File Hashing**: Hash instead of storing large binaries

### Performance Targets

| Operation | Target | Measurement |
|-----------|--------|-------------|
| Snapshot capture | < 100ms | Per test |
| Snapshot comparison | < 50ms | Per snapshot |
| Normalization | < 10ms | Per string |
| File system snapshot | < 200ms | Per directory |
| Total overhead | < 10% | vs. current tests |

### Benchmarking

```rust
#[bench]
fn bench_snapshot_capture(b: &mut Bencher) {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    b.iter(|| {
        workspace.capture_snapshot()
    });
}

#[bench]
fn bench_normalization(b: &mut Bencher) {
    let normalizer = Normalizer::new();
    let input = "Timestamp: 2024-11-18T10:30:00Z, UUID: 550e8400-e29b-41d4-a716-446655440000";
    
    b.iter(|| {
        normalizer.normalize(input)
    });
}
```

---

## Security Considerations

### Sensitive Data Protection

1. **No Secrets in Snapshots**: Normalize API keys, passwords, tokens
2. **Path Sanitization**: Remove user-specific paths
3. **Git Ignore**: Ensure `.snap.new` files are gitignored
4. **Review Process**: Manual review before approval

### Normalization for Security

```rust
// Add security-focused normalization rules
normalizer.add_rule(
    r"(api[_-]?key|token|password)[\s:=]+[^\s]+",
    "$1: [REDACTED]",
    "API keys and passwords"
)?;

normalizer.add_rule(
    r"Bearer [A-Za-z0-9\-._~+/]+=*",
    "Bearer [REDACTED]",
    "Bearer tokens"
)?;
```

---

## Migration Strategy

### Phase 1: Foundation (Week 1)

**Goal**: Basic snapshot testing infrastructure

**Tasks**:

1. Add `insta` dependency to `Cargo.toml`
2. Create `src/testing/snapshot.rs` module
3. Implement basic normalization
4. Convert 2-3 simple tests

**Success Criteria**:

- `cargo test` runs with snapshots
- `cargo insta review` works
- Basic normalization functional

### Phase 2: File System Support (Week 2)

**Goal**: Directory and file snapshots

**Tasks**:

1. Implement `FileSystemSnapshot`
2. Extend `E2ETestWorkspace`
3. Add file format validation
4. Convert 5+ tests with file generation

**Success Criteria**:

- File snapshots work
- Directory structure captured
- Validation catches format errors

### Phase 3: Polish and Documentation (Week 3)

**Goal**: Production-ready system

**Tasks**:

1. Performance optimization
2. Comprehensive documentation
3. Migration guide
4. Convert remaining tests

**Success Criteria**:

- < 10% performance overhead
- Complete documentation
- All tests migrated

---

## Competitive Differentiation

### Advantages Over Manual Assertions

| Aspect | Manual Assertions | Snapshot Testing |
|--------|-------------------|------------------|
| Coverage | Partial (what you check) | Complete (everything captured) |
| Maintenance | High (update each assertion) | Low (approve changes) |
| Review | Difficult (code changes) | Easy (visual diffs) |
| Regressions | Easy to miss | Automatically detected |
| Setup Time | High (write assertions) | Low (capture output) |

### Integration with Existing Tools

- **cargo test**: Seamless integration
- **cargo insta**: Leverages mature tooling
- **assert_cmd**: Builds on existing usage
- **E2ETestWorkspace**: Extends current pattern

---

## Future Enhancements

### Phase 4+ (Optional)

1. **Binary Diff Visualization**: Visual diffs for images
2. **Snapshot Compression**: Reduce storage for large snapshots
3. **Snapshot Expiration**: Automatic stale snapshot detection
4. **Custom Diff Algorithms**: Semantic diffs for specific formats
5. **IDE Integration**: VS Code extension for snapshot review
6. **Snapshot Analytics**: Track snapshot size, change frequency
7. **Parallel Approval**: Approve multiple snapshots simultaneously
8. **Snapshot Versioning**: Track snapshot history over time

---

## Appendices

### A. Dependencies

```toml
[dev-dependencies]
insta = { version = "1.34", features = ["yaml", "json", "redactions"] }
assert_cmd = "2.0"  # Already present
predicates = "3.0"  # Already present
tempfile = "3.8"    # Already present
similar = "2.3"     # Used by insta
regex = "1.10"      # Already present
sha2 = "0.10"       # For file hashing
```

### B. File Structure

```
automation/
├── src/
│   └── testing/
│       ├── mod.rs
│       ├── snapshot.rs          # Snapshot API
│       ├── normalization.rs     # Normalization rules
│       ├── fs_snapshot.rs       # File system snapshots
│       └── error.rs             # Error types
├── tests/
│   ├── common/
│   │   └── mod.rs              # E2ETestWorkspace extensions
│   ├── snapshots/              # Approved snapshots
│   │   ├── integration_tests/
│   │   ├── end_to_end_workflows_test/
│   │   └── ...
│   ├── integration_tests.rs
│   ├── end_to_end_workflows_test.rs
│   └── ...
└── Cargo.toml
```

### C. Configuration

**insta.yaml** (optional):

```yaml
# Snapshot configuration
snapshot_path: "tests/snapshots"
snapshot_update: "new"  # or "always", "unseen"
prepend_module_to_snapshot: true
```

### D. CI/CD Integration

**GitHub Actions**:

```yaml
- name: Run Tests
  run: cargo test
  
- name: Check for Pending Snapshots
  run: |
    if cargo insta test --check; then
      echo "All snapshots approved"
    else
      echo "Pending snapshots detected. Run 'cargo insta review' locally."
      exit 1
    fi
```

---

## Summary

This design provides a comprehensive snapshot-based regression testing system that:

1. **Integrates Seamlessly**: Works with existing `cargo test` and test infrastructure
2. **Captures Everything**: stdout, stderr, files, directories
3. **Normalizes Intelligently**: Handles timestamps, UUIDs, paths automatically
4. **Approves Explicitly**: Clear review and approval workflow
5. **Performs Well**: < 10% overhead vs. current tests
6. **Scales Gracefully**: Supports growing test suite

The hybrid approach leveraging `insta` for value snapshots and custom code for file system snapshots provides the best balance of maturity, flexibility, and maintainability.
