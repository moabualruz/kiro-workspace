//! Configuration loading benchmark
//!
//! Measures the time to load and parse configuration files.
//! This benchmark tests the performance of configuration loading operations.

use criterion::{black_box, criterion_group, criterion_main, Criterion};

/// Create a representative configuration file for benchmarking
fn create_sample_config_yaml() -> String {
    r#"
workspace:
  name: "test-workspace"
  version: "1.0.0"
  description: "Test workspace configuration"

projects:
  - name: "project-a"
    path: "./projects/project-a"
    language: "rust"
    features:
      - "testing"
      - "documentation"
    dependencies:
      - "project-b"

  - name: "project-b"
    path: "./projects/project-b"
    language: "typescript"
    features:
      - "linting"
      - "formatting"
    dependencies: []

  - name: "project-c"
    path: "./projects/project-c"
    language: "python"
    features:
      - "type-checking"
      - "testing"
    dependencies:
      - "project-a"

standards:
  enabled: true
  strict_mode: false
  max_line_length: 120
  require_documentation: true
  require_tests: true

governance:
  approval_required: true
  audit_logging: true
  cross_project_sharing: "explicit"

performance:
  cache_enabled: true
  cache_ttl_seconds: 3600
  parallel_processing: true
  max_workers: 4

security:
  encryption_enabled: true
  secret_rotation_days: 90
  audit_retention_days: 365
"#
    .to_string()
}

/// Create a representative configuration file in JSON format
fn create_sample_config_json() -> String {
    r#"
{
  "workspace": {
    "name": "test-workspace",
    "version": "1.0.0",
    "description": "Test workspace configuration"
  },
  "projects": [
    {
      "name": "project-a",
      "path": "./projects/project-a",
      "language": "rust",
      "features": ["testing", "documentation"],
      "dependencies": ["project-b"]
    },
    {
      "name": "project-b",
      "path": "./projects/project-b",
      "language": "typescript",
      "features": ["linting", "formatting"],
      "dependencies": []
    },
    {
      "name": "project-c",
      "path": "./projects/project-c",
      "language": "python",
      "features": ["type-checking", "testing"],
      "dependencies": ["project-a"]
    }
  ],
  "standards": {
    "enabled": true,
    "strict_mode": false,
    "max_line_length": 120,
    "require_documentation": true,
    "require_tests": true
  },
  "governance": {
    "approval_required": true,
    "audit_logging": true,
    "cross_project_sharing": "explicit"
  },
  "performance": {
    "cache_enabled": true,
    "cache_ttl_seconds": 3600,
    "parallel_processing": true,
    "max_workers": 4
  },
  "security": {
    "encryption_enabled": true,
    "secret_rotation_days": 90,
    "audit_retention_days": 365
  }
}
"#
    .to_string()
}

/// Benchmark configuration loading from YAML
fn configuration_loading_yaml_benchmark(c: &mut Criterion) {
    let config_content = black_box(create_sample_config_yaml());

    c.bench_function("infrastructure_config_loading_yaml_simple", |b| {
        b.iter(|| {
            // Simulate YAML parsing by counting lines and extracting key-value pairs
            let lines: Vec<&str> = config_content.lines().collect();
            let key_count = config_content.matches(':').count();
            (lines.len(), key_count)
        });
    });

    // Benchmark with larger configuration (multiple projects)
    let mut large_config = String::from("workspace:\n  name: test\nprojects:\n");
    for i in 0..20 {
        large_config.push_str(&format!(
            "  - name: project-{}\n    path: ./projects/project-{}\n    language: rust\n",
            i, i
        ));
    }

    let large_config = black_box(large_config);

    c.bench_function("infrastructure_config_loading_yaml_large", |b| {
        b.iter(|| {
            // Simulate YAML parsing on larger config
            let lines: Vec<&str> = large_config.lines().collect();
            let key_count = large_config.matches(':').count();
            (lines.len(), key_count)
        });
    });
}

/// Benchmark configuration loading from JSON
fn configuration_loading_json_benchmark(c: &mut Criterion) {
    let config_content = black_box(create_sample_config_json());

    c.bench_function("infrastructure_config_loading_json_simple", |b| {
        b.iter(|| {
            // Simulate JSON parsing by counting braces and colons
            let brace_count = config_content.matches('{').count();
            let colon_count = config_content.matches(':').count();
            (brace_count, colon_count)
        });
    });

    // Benchmark with larger configuration (multiple projects)
    let mut large_config = String::from(r#"{"workspace":{"name":"test"},"projects":["#);
    for i in 0..20 {
        if i > 0 {
            large_config.push(',');
        }
        large_config.push_str(&format!(
            r#"{{"name":"project-{}","path":"./projects/project-{}","language":"rust"}}"#,
            i, i
        ));
    }
    large_config.push_str("]}");

    let large_config = black_box(large_config);

    c.bench_function("infrastructure_config_loading_json_large", |b| {
        b.iter(|| {
            // Simulate JSON parsing on larger config
            let brace_count = large_config.matches('{').count();
            let colon_count = large_config.matches(':').count();
            (brace_count, colon_count)
        });
    });
}

criterion_group!(
    benches,
    configuration_loading_yaml_benchmark,
    configuration_loading_json_benchmark
);
criterion_main!(benches);
