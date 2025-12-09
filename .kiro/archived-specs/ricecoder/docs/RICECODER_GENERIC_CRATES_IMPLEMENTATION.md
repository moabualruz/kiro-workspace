# RiceCoder Generic Crates Implementation Guide

**Status**: ACTIVE - Detailed Implementation Plan

**Date**: December 4, 2025

**Purpose**: Provide step-by-step implementation guide for creating 7 generic foundation crates that maximize code reuse and eliminate circular dependencies.

---

## Overview

This guide provides detailed implementation specifications for 7 generic crates that form the foundation of the ricecoder architecture:

1. **ricecoder-core** - Core types, traits, and error handling
2. **ricecoder-config** - Configuration management
3. **ricecoder-telemetry** - Logging, metrics, and tracing
4. **ricecoder-validation** - Input validation and sanitization
5. **ricecoder-async** - Async utilities and patterns
6. **ricecoder-diff** - Diff generation and application
7. **ricecoder-analysis** - Code analysis and AST utilities

---

## 1. ricecoder-core

### Purpose

Foundation crate with zero external dependencies (except std). Provides common types, traits, and error handling used by all other crates.

### Module Structure

```
ricecoder-core/
├── src/
│   ├── lib.rs              # Re-exports
│   ├── error.rs            # Error types
│   ├── types.rs            # Common types
│   ├── traits.rs           # Common traits
│   └── util.rs             # Utility functions
├── tests/
│   ├── error_tests.rs
│   ├── types_tests.rs
│   └── traits_tests.rs
└── Cargo.toml
```

### Cargo.toml

```toml
[package]
name = "ricecoder-core"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
description = "Core types, traits, and error handling for RiceCoder"

[dependencies]
thiserror = { workspace = true }
serde = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
```

### Key Types and Traits

```rust
// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Analysis failed: {0}")]
    Analysis(String),

    #[error("Validation failed: {0}")]
    Validation(String),

    #[error("Async error: {0}")]
    Async(String),

    #[error("Diff error: {0}")]
    Diff(String),

    #[error("Timeout")]
    Timeout,

    #[error("Cancelled")]
    Cancelled,

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Already exists: {0}")]
    AlreadyExists(String),

    #[error("Invalid state: {0}")]
    InvalidState(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, Error>;

// src/types.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub range: Range,
    pub documentation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SymbolKind {
    Function,
    Type,
    Variable,
    Constant,
    Module,
    Class,
    Interface,
    Trait,
    Enum,
    Struct,
    Method,
    Property,
    Field,
    Parameter,
    Other,
}

// src/traits.rs
pub trait Provider: Send + Sync {
    fn analyze(&self, code: &str, language: &str) -> Result<Analysis>;
}

pub trait Analyzer: Send + Sync {
    fn analyze(&self, code: &str) -> Result<Analysis>;
}

pub trait Transformer: Send + Sync {
    fn transform(&self, input: &str) -> Result<String>;
}

pub trait Validator: Send + Sync {
    fn validate(&self, input: &str) -> Result<()>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub symbols: Vec<Symbol>,
    pub diagnostics: Vec<Diagnostic>,
    pub metrics: AnalysisMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    pub range: Range,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetrics {
    pub symbol_count: usize,
    pub diagnostic_count: usize,
    pub complexity: f64,
}
```

### Tests

```rust
// tests/error_tests.rs
#[test]
fn test_error_display() {
    let err = Error::Config("test".to_string());
    assert_eq!(err.to_string(), "Configuration error: test");
}

#[test]
fn test_result_type() {
    let result: Result<i32> = Ok(42);
    assert_eq!(result.unwrap(), 42);
}

// tests/types_tests.rs
#[test]
fn test_position_equality() {
    let p1 = Position { line: 1, column: 2 };
    let p2 = Position { line: 1, column: 2 };
    assert_eq!(p1, p2);
}

#[test]
fn test_range_creation() {
    let range = Range {
        start: Position { line: 1, column: 0 },
        end: Position { line: 1, column: 10 },
    };
    assert!(range.start.line < range.end.line || 
            (range.start.line == range.end.line && range.start.column < range.end.column));
}
```

---

## 2. ricecoder-config

### Purpose

Unified configuration management with hierarchy support (Runtime → Project → User → Built-in).

### Module Structure

```
ricecoder-config/
├── src/
│   ├── lib.rs              # Re-exports
│   ├── manager.rs          # Configuration manager
│   ├── loader.rs           # Configuration loading
│   ├── hierarchy.rs        # Configuration hierarchy
│   ├── types.rs            # Configuration types
│   └── validation.rs       # Configuration validation
├── tests/
│   ├── manager_tests.rs
│   ├── loader_tests.rs
│   └── hierarchy_tests.rs
└── Cargo.toml
```

### Cargo.toml

```toml
[package]
name = "ricecoder-config"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
description = "Configuration management for RiceCoder"

[dependencies]
ricecoder-core = { path = "../ricecoder-core", version = "0" }
serde = { workspace = true }
serde_json = { workspace = true }
serde_yaml = { workspace = true }
toml = { workspace = true }
thiserror = { workspace = true }
tracing = { workspace = true }
dirs = { workspace = true }
tokio = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
tempfile = { workspace = true }
```

### Key Implementation

```rust
// src/manager.rs
use ricecoder_core::{Error, Result};
use std::path::{Path, PathBuf};
use serde::de::DeserializeOwned;

pub struct ConfigManager {
    project_root: Option<PathBuf>,
    user_home: PathBuf,
}

impl ConfigManager {
    pub fn new(project_root: Option<PathBuf>) -> Result<Self> {
        let user_home = dirs::home_dir()
            .ok_or_else(|| Error::Config("Cannot determine home directory".into()))?;

        Ok(Self {
            project_root,
            user_home,
        })
    }

    pub fn load<T: DeserializeOwned>(&self, name: &str) -> Result<T> {
        // Try project-level first
        if let Some(project_root) = &self.project_root {
            let project_config = project_root.join(".agent").join(format!("{}.yaml", name));
            if project_config.exists() {
                return self.load_from_file(&project_config);
            }
        }

        // Try user-level
        let user_config = self.user_home.join(".ricecoder").join(format!("{}.yaml", name));
        if user_config.exists() {
            return self.load_from_file(&user_config);
        }

        // Fall back to built-in
        self.load_builtin(name)
    }

    fn load_from_file<T: DeserializeOwned>(&self, path: &Path) -> Result<T> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| Error::Config(format!("Failed to read config: {}", e)))?;

        serde_yaml::from_str(&content)
            .map_err(|e| Error::Config(format!("Failed to parse config: {}", e)))
    }

    fn load_builtin<T: DeserializeOwned>(&self, name: &str) -> Result<T> {
        // Load from built-in defaults
        Err(Error::NotFound(format!("Configuration not found: {}", name)))
    }
}

// src/hierarchy.rs
pub struct ConfigHierarchy {
    runtime: Option<serde_json::Value>,
    project: Option<serde_json::Value>,
    user: Option<serde_json::Value>,
    builtin: serde_json::Value,
}

impl ConfigHierarchy {
    pub fn merge(&self) -> serde_json::Value {
        let mut result = self.builtin.clone();

        if let Some(user) = &self.user {
            result = merge_json(result, user.clone());
        }

        if let Some(project) = &self.project {
            result = merge_json(result, project.clone());
        }

        if let Some(runtime) = &self.runtime {
            result = merge_json(result, runtime.clone());
        }

        result
    }
}

fn merge_json(mut base: serde_json::Value, override_val: serde_json::Value) -> serde_json::Value {
    match (&mut base, override_val) {
        (serde_json::Value::Object(base_map), serde_json::Value::Object(override_map)) => {
            for (key, value) in override_map {
                base_map.insert(key, value);
            }
            base
        }
        (_, override_val) => override_val,
    }
}
```

### Tests

```rust
// tests/manager_tests.rs
#[tokio::test]
async fn test_config_loading() {
    let manager = ConfigManager::new(None).unwrap();
    // Test configuration loading
}

#[tokio::test]
async fn test_config_hierarchy() {
    let manager = ConfigManager::new(None).unwrap();
    // Test configuration hierarchy
}
```

---

## 3. ricecoder-telemetry

### Purpose

Unified logging, metrics, and tracing across all crates.

### Module Structure

```
ricecoder-telemetry/
├── src/
│   ├── lib.rs              # Re-exports
│   ├── tracing.rs          # Tracing setup
│   ├── metrics.rs          # Metrics collection
│   └── logging.rs          # Logging setup
├── tests/
│   ├── tracing_tests.rs
│   └── metrics_tests.rs
└── Cargo.toml
```

### Cargo.toml

```toml
[package]
name = "ricecoder-telemetry"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
description = "Telemetry, logging, and metrics for RiceCoder"

[dependencies]
ricecoder-core = { path = "../ricecoder-core", version = "0" }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }
tokio = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
```

### Key Implementation

```rust
// src/tracing.rs
use ricecoder_core::Result;
use tracing::Level;

pub fn init_tracing(level: Level) -> Result<()> {
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(level)
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .json()
        .init();

    Ok(())
}

// src/metrics.rs
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub struct Metrics {
    pub request_count: Arc<AtomicU64>,
    pub error_count: Arc<AtomicU64>,
    pub total_duration_ms: Arc<AtomicU64>,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            request_count: Arc::new(AtomicU64::new(0)),
            error_count: Arc::new(AtomicU64::new(0)),
            total_duration_ms: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn record_request(&self) {
        self.request_count.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_error(&self) {
        self.error_count.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_duration(&self, duration_ms: u64) {
        self.total_duration_ms.fetch_add(duration_ms, Ordering::Relaxed);
    }

    pub fn average_duration_ms(&self) -> f64 {
        let count = self.request_count.load(Ordering::Relaxed);
        if count == 0 {
            return 0.0;
        }
        self.total_duration_ms.load(Ordering::Relaxed) as f64 / count as f64
    }
}
```

---

## 4. ricecoder-validation

### Purpose

Unified input validation and sanitization.

### Module Structure

```
ricecoder-validation/
├── src/
│   ├── lib.rs              # Re-exports
│   ├── path.rs             # Path validation
│   ├── string.rs           # String validation
│   ├── identifier.rs       # Identifier validation
│   └── sanitization.rs     # Input sanitization
├── tests/
│   ├── path_tests.rs
│   ├── string_tests.rs
│   └── identifier_tests.rs
└── Cargo.toml
```

### Cargo.toml

```toml
[package]
name = "ricecoder-validation"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
description = "Input validation and sanitization for RiceCoder"

[dependencies]
ricecoder-core = { path = "../ricecoder-core", version = "0" }
regex = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
```

### Key Implementation

```rust
// src/path.rs
use ricecoder_core::{Error, Result};
use std::path::{Component, Path, PathBuf};

pub fn validate_path(path: &Path) -> Result<PathBuf> {
    // Prevent directory traversal
    if path.components().any(|c| c == Component::ParentDir) {
        return Err(Error::Validation("Path traversal not allowed".into()));
    }

    // Prevent absolute paths
    if path.is_absolute() {
        return Err(Error::Validation("Absolute paths not allowed".into()));
    }

    Ok(path.to_path_buf())
}

pub fn validate_file_path(path: &Path) -> Result<PathBuf> {
    let validated = validate_path(path)?;

    // Ensure it's a file path (not a directory)
    if validated.ends_with("/") {
        return Err(Error::Validation("Expected file path, got directory".into()));
    }

    Ok(validated)
}

// src/identifier.rs
use regex::Regex;

pub fn validate_identifier(name: &str) -> Result<String> {
    let re = Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]*$")
        .map_err(|e| Error::Validation(format!("Regex error: {}", e)))?;

    if re.is_match(name) {
        Ok(name.to_string())
    } else {
        Err(Error::Validation(format!("Invalid identifier: {}", name)))
    }
}

// src/sanitization.rs
pub fn sanitize_string(input: &str, max_length: usize) -> String {
    input
        .chars()
        .take(max_length)
        .filter(|c| !c.is_control())
        .collect()
}
```

---

## 5. ricecoder-async

### Purpose

Unified async utilities and patterns.

### Module Structure

```
ricecoder-async/
├── src/
│   ├── lib.rs              # Re-exports
│   ├── timeout.rs          # Timeout utilities
│   ├── cancellation.rs     # Cancellation token
│   ├── stream.rs           # Stream utilities
│   └── concurrent.rs       # Concurrent execution
├── tests/
│   ├── timeout_tests.rs
│   ├── cancellation_tests.rs
│   └── concurrent_tests.rs
└── Cargo.toml
```

### Cargo.toml

```toml
[package]
name = "ricecoder-async"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
description = "Async utilities for RiceCoder"

[dependencies]
ricecoder-core = { path = "../ricecoder-core", version = "0" }
tokio = { workspace = true }
futures = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
tokio-test = { workspace = true }
```

### Key Implementation

```rust
// src/timeout.rs
use ricecoder_core::{Error, Result};
use std::future::Future;
use std::time::Duration;

pub async fn with_timeout<F, T>(duration: Duration, f: F) -> Result<T>
where
    F: Future<Output = Result<T>>,
{
    tokio::time::timeout(duration, f)
        .await
        .map_err(|_| Error::Timeout)?
}

// src/cancellation.rs
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub async fn cancelled(&self) {
        while !self.is_cancelled() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }
}

// src/concurrent.rs
use futures::future::join_all;

pub async fn execute_concurrent<F, T>(tasks: Vec<F>) -> Result<Vec<T>>
where
    F: Future<Output = Result<T>>,
{
    let results = join_all(tasks).await;
    results.into_iter().collect()
}
```

---

## 6. ricecoder-diff

### Purpose

Unified diff generation and application.

### Module Structure

```
ricecoder-diff/
├── src/
│   ├── lib.rs              # Re-exports
│   ├── generator.rs        # Diff generation
│   ├── applier.rs          # Diff application
│   ├── types.rs            # Diff types
│   └── parser.rs           # Diff parsing
├── tests/
│   ├── generator_tests.rs
│   ├── applier_tests.rs
│   └── parser_tests.rs
└── Cargo.toml
```

### Cargo.toml

```toml
[package]
name = "ricecoder-diff"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
description = "Diff generation and application for RiceCoder"

[dependencies]
ricecoder-core = { path = "../ricecoder-core", version = "0" }
similar = { workspace = true }
syntect = { workspace = true }
serde = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
```

### Key Implementation

```rust
// src/generator.rs
use ricecoder_core::Result;
use similar::{ChangeTag, TextDiff};

pub struct DiffGenerator;

impl DiffGenerator {
    pub fn generate(old: &str, new: &str) -> Result<String> {
        let diff = TextDiff::from_lines(old, new);
        let mut result = String::new();

        for change in diff.iter_all_changes() {
            match change.tag() {
                ChangeTag::Delete => result.push_str(&format!("- {}", change)),
                ChangeTag::Insert => result.push_str(&format!("+ {}", change)),
                ChangeTag::Equal => result.push_str(&format!("  {}", change)),
            }
        }

        Ok(result)
    }
}

// src/applier.rs
pub struct DiffApplier;

impl DiffApplier {
    pub fn apply_hunk(source: &str, hunk: &str) -> Result<String> {
        // Parse hunk and apply to source
        let lines: Vec<&str> = source.lines().collect();
        let mut result = lines.clone();

        for line in hunk.lines() {
            if line.starts_with('+') {
                result.push(&line[1..]);
            } else if line.starts_with('-') {
                // Remove line
            }
        }

        Ok(result.join("\n"))
    }
}
```

---

## 7. ricecoder-analysis

### Purpose

Unified code analysis and AST utilities.

### Module Structure

```
ricecoder-analysis/
├── src/
│   ├── lib.rs              # Re-exports
│   ├── analyzer.rs         # Code analyzer
│   ├── symbol_extractor.rs # Symbol extraction
│   ├── dependency_graph.rs # Dependency analysis
│   └── metrics.rs          # Code metrics
├── tests/
│   ├── analyzer_tests.rs
│   ├── symbol_tests.rs
│   └── dependency_tests.rs
└── Cargo.toml
```

### Cargo.toml

```toml
[package]
name = "ricecoder-analysis"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
description = "Code analysis utilities for RiceCoder"

[dependencies]
ricecoder-core = { path = "../ricecoder-core", version = "0" }
tree-sitter = "0.20"
tree-sitter-rust = "0.20"
tree-sitter-typescript = "0.20"
tree-sitter-python = "0.20"
serde = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
```

### Key Implementation

```rust
// src/analyzer.rs
use ricecoder_core::{Analysis, Result, Symbol};

pub struct CodeAnalyzer;

impl CodeAnalyzer {
    pub fn analyze(code: &str, language: &str) -> Result<Analysis> {
        let symbols = Self::extract_symbols(code, language)?;
        let diagnostics = vec![];
        let metrics = ricecoder_core::AnalysisMetrics {
            symbol_count: symbols.len(),
            diagnostic_count: diagnostics.len(),
            complexity: 0.0,
        };

        Ok(Analysis {
            symbols,
            diagnostics,
            metrics,
        })
    }

    pub fn extract_symbols(code: &str, language: &str) -> Result<Vec<Symbol>> {
        // Use tree-sitter to extract symbols
        Ok(vec![])
    }
}

// src/dependency_graph.rs
use std::collections::{HashMap, HashSet};

pub struct DependencyGraph {
    pub nodes: HashSet<String>,
    pub edges: HashMap<String, Vec<String>>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashSet::new(),
            edges: HashMap::new(),
        }
    }

    pub fn add_dependency(&mut self, from: String, to: String) {
        self.nodes.insert(from.clone());
        self.nodes.insert(to.clone());
        self.edges.entry(from).or_insert_with(Vec::new).push(to);
    }

    pub fn has_cycle(&self) -> bool {
        // Detect cycles using DFS
        false
    }
}
```

---

## Integration Checklist

### Before Creating Generic Crates

- [ ] Review all 18 existing crates for duplicated code
- [ ] Identify common patterns and utilities
- [ ] Design generic crate interfaces
- [ ] Plan dependency hierarchy
- [ ] Verify no circular dependencies

### During Implementation

- [ ] Create ricecoder-core with zero external dependencies
- [ ] Create ricecoder-config with ricecoder-core dependency
- [ ] Create ricecoder-telemetry with ricecoder-core dependency
- [ ] Create ricecoder-validation with ricecoder-core dependency
- [ ] Create ricecoder-async with ricecoder-core dependency
- [ ] Create ricecoder-diff with ricecoder-core dependency
- [ ] Create ricecoder-analysis with ricecoder-core dependency
- [ ] Write comprehensive tests for each crate
- [ ] Verify no clippy warnings
- [ ] Verify no circular dependencies

### After Implementation

- [ ] Refactor existing crates to use generic crates
- [ ] Remove duplicated code from existing crates
- [ ] Update all tests
- [ ] Verify all tests pass
- [ ] Measure code duplication reduction
- [ ] Update documentation
- [ ] Verify dependency graph

---

## Success Metrics

- [ ] 7 generic crates created
- [ ] Zero circular dependencies
- [ ] 60% reduction in code duplication
- [ ] All tests passing
- [ ] No clippy warnings
- [ ] Comprehensive documentation
- [ ] Clear dependency hierarchy

---

*Created: December 4, 2025*
*Status: Ready for Implementation*
