# Ricecoder Storage & Configuration - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

This implementation plan follows the design document and implements the Storage & Configuration module in incremental steps. Each task builds on previous tasks, with property-based tests placed close to implementation for early error detection.

## Milestone Dependencies

```text
1. Core Storage Infrastructure (includes first-run confirmation)
    ↓
2. Checkpoint
    ↓
3. Configuration System
    ↓
4. Checkpoint
    ↓
5. Industry File Support (Beta)
    ↓
6. Cache, Migration, and Offline Support
    ↓
7. Final Checkpoint
```

---

## Implementation Plan

- [x] 1. Core Storage Infrastructure

  - Set up crate structure for ricecoder-storage and implement core storage components
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 2.1, 6.1, 6.2, 6.3_

  - [x] 1.1 Create crate structure and core types

    - Create `projects/ricecoder/crates/ricecoder-storage/` directory with Cargo.toml
    - Set up lib.rs with module structure
    - Define `StorageConfig`, `StorageMode`, `ResourceType`, `ConfigFormat` types in `types.rs`
    - Define `StorageError` enum with all error variants in `error.rs`
    - Reuse patterns from `automation/src/infrastructure/storage/error.rs`
    - _Requirements: 1.1, 6.1_

  - [x] 1.2 Implement StorageManager trait and path resolution

    - Define `StorageManager` trait with storage operations interface in `manager.rs`
    - Implement OS-specific path resolution for global storage (Windows, macOS, Linux)
    - Handle `RICECODER_HOME` environment variable override
    - Implement Documents folder fallback to home directory (`~/.ricecoder/`)
    - Reuse patterns from `automation/src/infrastructure/storage/filesystem.rs`
    - _Requirements: 6.1, 6.2, 6.3_

  - [x] 1.3 Write property test for RICECODER_HOME override

    - **Property 10: RICECODER_HOME Override**
    - Generate valid directory paths, verify override behavior
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 6.2**

  - [x] 1.4 Implement GlobalStore

    - Create `global_store.rs` module
    - Implement `~/Documents/.ricecoder/` directory structure creation
    - Implement resource storage for templates, standards, specs, steering
    - Generate knowledge base directory structure dynamically on first init
    - Reuse patterns from `automation/src/infrastructure/storage/storage_provider_impl.rs`
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6_

  - [x] 1.5 Write property test for global resource storage

    - **Property 1: Global Resource Storage Consistency**
    - Generate random resources, store, retrieve, verify equality
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 1.2, 1.3, 1.4, 1.5**

  - [x] 1.6 Implement ProjectStore

    - Create `project_store.rs` module
    - Implement `./.agent/` directory structure creation
    - Implement project configuration storage
    - Implement on-demand folder creation (templates, boilerplates, standards)
    - _Requirements: 2.1, 2.2, 2.5, 2.6_

  - [x] 1.7 Write property tests for project storage

    - **Property 2: Project Resource Storage Consistency**
    - **Property 12: Folder Creation On-Demand**
    - Generate random configs and folder requests, verify storage
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 2.2, 2.5, 2.6**

  - [x] 1.8 Implement first-run storage confirmation

    - Create `first_run.rs` module
    - Detect first-time initialization (check for marker file or empty directory)
    - Implement user prompt to confirm or change global storage location
    - Create directory structure only after confirmation
    - _Requirements: 6.4_

  - [x] 1.9 Write property test for first-run confirmation

    - **Property 14: First-Run Storage Confirmation**
    - Verify first-run prompts user for confirmation before creating directories
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 6.4**

- [x] 2. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 3. Configuration System

  - Implement config loading, format support, and merging
  - _Requirements: 2.3, 2.4, 2.7, 3.1, 3.2, 3.3, 3.4, 4.1, 4.2, 4.3, 4.4_

  - [x] 3.1 Implement ConfigLoader with format support

    - Create `config/mod.rs` and `config/loader.rs` modules
    - Support YAML format (`.yaml`, `.yml` extensions) using `serde_yaml`
    - Support TOML format (`.toml` extension) using `toml`
    - Support JSON format (`.json` extension) using `serde_json`
    - Reuse patterns from `automation/src/infrastructure/config/configuration_manager.rs`
    - _Requirements: 4.1, 4.2, 4.3_

  - [x] 3.2 Write property test for configuration format round-trip

    - **Property 3: Configuration Format Round-Trip**
    - Generate random configs, serialize/deserialize, verify equality
    - Test all three formats (YAML, TOML, JSON)
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 4.1, 4.2, 4.3**

  - [x] 3.3 Implement document format support (YAML and Markdown)

    - Create `config/documents.rs` module
    - Support steering documents in YAML and Markdown formats
    - Support specs in YAML and Markdown formats
    - Implement format detection based on file extension
    - _Requirements: 2.3, 2.4_

  - [x] 3.4 Write property test for document format support

    - **Property 4: Document Format Support**
    - Generate documents in both formats, verify storage/retrieval
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 2.3, 2.4**

  - [x] 3.5 Implement environment variable overrides

    - Create `config/env.rs` module
    - Parse environment variables with `RICECODER_` prefix
    - Apply environment values over file-based configuration
    - Support nested config paths (e.g., `RICECODER_PROVIDERS_DEFAULT`)
    - _Requirements: 4.4_

  - [x] 3.6 Write property test for environment variable override

    - **Property 8: Environment Variable Override**
    - Generate env vars and configs, verify override behavior
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 4.4**

  - [x] 3.7 Implement configuration precedence and merging

    - Create `config/merge.rs` module
    - Implement precedence: env > project > legacy > global > defaults
    - Implement merge logic with project overriding global
    - Log merge decisions for user inspection using `tracing`
    - _Requirements: 2.7, 3.3, 3.4_

  - [x] 3.8 Write property tests for configuration merging

    - **Property 5: Configuration Merge Precedence**
    - **Property 13: Merge Decision Logging**
    - Generate config pairs, verify merge behavior and logging
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 2.7, 3.3, 3.4**

  - [x] 3.9 Implement storage modes

    - Create `modes.rs` module
    - Implement GlobalOnly mode (only global directory)
    - Implement ProjectOnly mode (only `./.agent/` directory)
    - Implement Merged mode (global + project with overrides)
    - _Requirements: 3.1, 3.2, 3.3_

  - [x] 3.10 Write property tests for storage modes

    - **Property 6: Project-Isolated Mode Isolation**
    - **Property 7: Global-Only Mode Isolation**
    - Generate configs with modes, verify isolation
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 3.1, 3.2**

- [x] 4. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 5. Industry File Support (Beta Phase)

  - Read and convert other tools' config files
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7, 5.8, 5.9, 5.10_

  - [x] 5.1 Create IndustryFileAdapter interface

    - Create `industry/mod.rs` and `industry/adapter.rs` modules
    - Define adapter trait interface for industry file reading
    - Implement file detection logic (check for existence of known files)
    - _Requirements: 5.10_

  - [x] 5.2 Implement Cursor support

    - Create `industry/cursor.rs` module
    - Read `.cursorrules` file (plain text rules)
    - Read `.cursor/` directory settings
    - Convert to internal configuration format
    - _Requirements: 5.1_

  - [x] 5.3 Implement Claude and generic agent support

    - Create `industry/claude.rs` and `industry/agents.rs` modules
    - Read `CLAUDE.md` file
    - Read `AGENTS.md` file
    - Parse markdown instructions into configuration
    - _Requirements: 5.4, 5.5_

  - [x] 5.4 Implement other tool support

    - Create modules for each tool:
      - `industry/windsurf.rs` - Read `.windsurfrules`
      - `industry/cline.rs` - Read `.clinerules`
      - `industry/aider.rs` - Read `.aider.conf.yml`
      - `industry/copilot.rs` - Read `.github/copilot-instructions.md`
      - `industry/continue_dev.rs` - Read `.continue/`
      - `industry/kiro.rs` - Read `.kiro/`
    - _Requirements: 5.2, 5.3, 5.6, 5.7, 5.8, 5.9_

  - [x] 5.5 Write property test for industry file merge precedence

    - **Property 9: Industry File Merge Precedence**
    - Generate combinations of industry files, verify precedence
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 5.10**

- [x] 6. Cache, Migration, and Offline Support

  - Implement caching, relocation, and offline mode support
  - _Requirements: 1.6, 6.4, 6.5, 6.6_

  - [x] 6.1 Implement CacheManager

    - Create `cache/mod.rs` and `cache/manager.rs` modules
    - Define cache interface with get/set/invalidate operations
    - Implement file-based cache storage in `{GLOBAL_CONFIG}/cache/`
    - Implement cache invalidation strategies (TTL, manual)
    - Reuse patterns from `automation/src/infrastructure/cache/cache_manager.rs`
    - _Requirements: 1.6_

  - [x] 6.2 Implement relocation command

    - Create `relocation.rs` module
    - Implement move global directory to new location
    - Update configuration pointer (write new path to marker file)
    - Validate data integrity after move (checksum verification)
    - _Requirements: 6.5_

  - [x] 6.3 Write property test for relocation

    - **Property 11: Relocation Round-Trip**
    - Generate storage with data, relocate, verify integrity
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 6.5**

  - [x] 6.4 Implement offline mode handling

    - Create `offline.rs` module
    - Detect when storage is unavailable (network drive, external storage)
    - Operate with cached data in read-only mode
    - Log warnings for unavailable storage using `tracing`
    - _Requirements: 6.6_

  - [x] 6.5 Write property test for offline mode

    - **Property 15: Offline Mode Graceful Degradation**
    - Generate unavailable storage scenarios, verify read-only mode with cached data
    - Use `proptest` crate with minimum 100 iterations
    - **Validates: Requirements 6.6**

- [x] 7. Final Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.
