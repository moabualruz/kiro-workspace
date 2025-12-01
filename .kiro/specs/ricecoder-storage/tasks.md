# Ricecoder Storage & Configuration - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Implementation Plan

- [ ] 1. Core Storage Infrastructure
  - Set up crate structure for ricecoder-storage
  - Define core traits and types
  - _Requirements: 1.1, 1.2, 2.1_

  - [ ] 1.1 Create StorageManager trait and implementation
    - Define storage operations interface
    - Implement path resolution logic
    - Handle OS-specific paths
    - _Requirements: 6.1, 6.2, 6.3_

  - [ ] 1.2 Implement GlobalStore
    - Create `~/Documents/.ricecoder/` structure
    - Handle `RICECODER_HOME` override
    - Implement directory creation and validation
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5_

  - [ ] 1.3 Implement ProjectStore
    - Create `./.agent/` structure
    - Handle project detection
    - Implement project initialization
    - _Requirements: 2.1, 2.2, 2.5, 2.6_

- [ ] 2. Configuration System
  - Implement config loading and merging
  - _Requirements: 3.1, 3.2, 3.3, 4.1, 4.2, 4.3_

  - [ ] 2.1 Create ConfigLoader
    - Support YAML, TOML, JSON formats
    - Implement environment variable overrides
    - Handle missing config gracefully
    - _Requirements: 4.1, 4.2, 4.3, 4.4_

  - [ ] 2.2 Implement configuration precedence
    - Environment > Project > Legacy > Global > Defaults
    - Merge configurations correctly
    - Handle conflicts
    - _Requirements: 3.1, 3.2, 3.3, 3.4_

  - [ ] 2.3 Implement storage modes
    - GlobalOnly mode
    - ProjectOnly mode
    - Merged mode
    - _Requirements: 3.1, 3.2, 3.3_

- [ ] 3. Industry File Support
  - Read and convert other tools' config files
  - _Requirements: 5.1-5.10_

  - [ ] 3.1 Create IndustryFileAdapter
    - Define adapter interface
    - Implement file detection
    - _Requirements: 5.10_

  - [ ] 3.2 Implement Cursor support
    - Read `.cursorrules`
    - Read `.cursor/` directory
    - Convert to internal format
    - _Requirements: 5.1_

  - [ ] 3.3 Implement Claude/generic support
    - Read `CLAUDE.md`
    - Read `AGENTS.md`
    - Parse markdown instructions
    - _Requirements: 5.4, 5.5_

  - [ ] 3.4 Implement other tool support
    - Windsurf, Cline, Aider, Copilot, Continue, Kiro
    - _Requirements: 5.2, 5.3, 5.6, 5.7, 5.8, 5.9_

- [ ] 4. Cache Management
  - Implement caching for performance
  - _Requirements: 1.6_

  - [ ] 4.1 Create CacheManager
    - Define cache interface
    - Implement file-based cache
    - Handle invalidation
    - _Requirements: 1.6_

- [ ] 5. Migration and Relocation
  - Support moving global directory
  - _Requirements: 6.4, 6.5_

  - [ ] 5.1 Implement relocation command
    - Move global directory
    - Update config pointer
    - Validate after move
    - _Requirements: 6.5_

  - [ ] 5.2 Handle offline/network storage
    - Graceful degradation
    - Sync status indicators
    - _Requirements: 6.6_

- [ ]* 6. Testing
  - Unit and integration tests
  
  - [ ]* 6.1 Unit tests for storage operations
  - [ ]* 6.2 Integration tests for config loading
  - [ ]* 6.3 Cross-platform path tests
