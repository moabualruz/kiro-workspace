# Ricecoder Storage & Configuration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The Storage module provides the foundation for all RiceCoder data persistence, configuration management, and cross-tool compatibility.

## Architecture

```text
┌─────────────────────────────────────────────────────────┐
│                    Storage Manager                       │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐ │
│  │   Global    │  │   Project   │  │  Industry File  │ │
│  │   Store     │  │   Store     │  │    Adapter      │ │
│  └─────────────┘  └─────────────┘  └─────────────────┘ │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐ │
│  │   Config    │  │    Cache    │  │   Migration     │ │
│  │   Loader    │  │   Manager   │  │    Service      │ │
│  └─────────────┘  └─────────────┘  └─────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

## Components

### StorageManager
- Central coordinator for all storage operations
- Handles path resolution based on OS and environment
- Manages configuration precedence

### GlobalStore
- Manages `~/Documents/.ricecoder/` directory
- Handles templates, standards, specs, steering, rules
- Supports relocation via `RICECODER_HOME`

### ProjectStore
- Manages `./.agent/` directory
- Project-specific overrides
- History and cache

### IndustryFileAdapter
- Reads `.cursorrules`, `CLAUDE.md`, `AGENTS.md`, etc.
- Converts to internal format
- Merges with RiceCoder config

### ConfigLoader
- Supports YAML, TOML, JSON formats
- Environment variable overrides
- Precedence: env > project > legacy > global > defaults

### CacheManager
- Embeddings cache
- Summary cache
- Invalidation strategies

## Data Models

```rust
pub struct StorageConfig {
    pub global_path: PathBuf,
    pub project_path: Option<PathBuf>,
    pub mode: StorageMode,
}

pub enum StorageMode {
    GlobalOnly,
    ProjectOnly,
    Merged,
}

pub struct Config {
    pub providers: ProvidersConfig,
    pub defaults: DefaultsConfig,
    pub steering: Vec<SteeringRule>,
}
```

## Key Decisions

1. **Documents folder for global storage** - User-accessible, movable, syncable
2. **`.agent/` for project storage** - Generic, not tool-specific
3. **Industry file support** - Easy migration from other tools
4. **Environment variable override** - `RICECODER_HOME` for full control

---

## Dependencies

- `dirs` crate for cross-platform paths
- `serde` for serialization
- `config` crate for config loading
