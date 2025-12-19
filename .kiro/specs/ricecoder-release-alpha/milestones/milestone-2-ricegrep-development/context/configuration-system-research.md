# RiceGrep Research Results - Configuration System

## Overview
Research completed for cascading configuration system supporting TOML files, environment variables, and CLI overrides.

## Technical Approach

### Configuration Library
- **Primary Library**: `figment` crate for cascading configuration
- **Cascading Order**: CLI args → Environment variables → Local TOML → Global TOML → Defaults
- **Type Safety**: Compile-time guarantees via serde integration
- **Validation**: Runtime validation with detailed error messages

### Configuration Sources
- **TOML Files**: Hierarchical configuration with `.ricegrep.toml` and `ricegrep.toml`
- **Environment Variables**: Prefixed variables (RICEGREP_*) for CI/CD
- **CLI Overrides**: Per-invocation configuration via command-line flags
- **Defaults**: Sensible defaults for all features

## Implementation Plan

### Core Components
1. **RiceGrepConfig**: Main configuration struct with serde derives
2. **Configuration Loading**: Cascading source integration
3. **Validation Layer**: Configuration correctness checking
4. **Runtime Overrides**: Dynamic configuration updates

### Dependencies
- `figment = { version = "0.10", features = ["toml", "env"] }`
- `serde = { version = "1.0", features = ["derive"] }`
- Integration with existing `clap` argument parsing

### Configuration Schema
```rust
#[derive(Deserialize, Serialize)]
struct RiceGrepConfig {
    // Search settings
    ai_enabled: bool,
    fuzzy_distance: usize,

    // Index settings
    index_dir: PathBuf,
    max_file_size: u64,

    // Output settings
    json_output: bool,
    pretty_print: bool,

    // AI settings
    model_path: Option<PathBuf>,
    timeout_ms: u64,
}
```

## Validation
- Configuration file parsing and validation
- Environment variable precedence testing
- CLI override functionality
- Backward compatibility with existing usage patterns

## Research Sources
- figment documentation and cascading examples
- Configuration library comparisons (config, toml-env)
- TOML specification and best practices
- Environment variable handling patterns in CLI tools