# Ricecoder IDE Integration - Requirements

**Status**: REQUIREMENTS PHASE

**Date**: December 1, 2025

**Phase**: Phase 2

**Parent Spec**: `.kiro/specs/ricecoder/`

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

**Reference**: Prespec F21, IDE Integration

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Introduction

The IDE Integration module provides seamless integration with popular IDEs and editors. Ricecoder integrates with external LSP servers (rust-analyzer, typescript-language-server, pylsp, etc.) and passes their semantic intelligence to IDEs through extensions and direct integrations. This enables IDE users to access ricecoder's AI-powered features while leveraging specialized, maintained language tools.

**CRITICAL ARCHITECTURE NOTE**: Ricecoder does NOT supply LSP servers itself. Instead, it:

1. Discovers and connects to external LSP servers (rust-analyzer, tsserver, pylsp, etc.)
2. Queries these servers for semantic information (completions, diagnostics, hover, etc.)
3. Passes this information to IDEs through extensions and integrations
4. Falls back to configured rules or built-in providers when external LSP is unavailable

**CRITICAL PATH RESOLUTION REQUIREMENT**: All path resolution MUST use `ricecoder_storage::PathResolver`. No hardcoded paths are permitted. Every file operation must resolve paths through the storage abstraction layer.

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **LSP Server**: Language Server Protocol server for IDE integration
- **IDE Extension**: Native IDE plugin or extension
- **Editor Integration**: Direct integration with text editors
- **Inline Assistance**: AI assistance directly in the editor

---

## Requirements

### Requirement 1: IDE Integration Foundation

**User Story:** As a developer, I want ricecoder to integrate with my IDE, so that I can access AI-powered features without leaving my editor.

#### Acceptance Criteria

1. WHEN an IDE extension connects THEN the system SHALL establish communication with ricecoder
2. WHEN requesting IDE features THEN the system SHALL query external LSP servers for semantic information
3. WHEN external LSP provides completions THEN the system SHALL forward them to the IDE
4. WHEN external LSP provides diagnostics THEN the system SHALL forward them to the IDE
5. WHEN handling IDE requests THEN the system SHALL respond efficiently with semantic data
6. WHEN configuring IDE integration THEN the system SHALL support IDE-specific settings

**Priority**: MUST

**Phase**: Phase 2

**Note**: This requirement focuses on IDE integration, not LSP server implementation. Ricecoder queries external LSP servers (rust-analyzer, tsserver, pylsp) and passes their results to IDEs.

---

### Requirement 2: External LSP-First Provider Chain for IDE Features

**User Story:** As a system administrator, I want IDE integration to prioritize external LSP servers for semantic intelligence, so that I can leverage specialized, maintained language tools instead of building them into ricecoder.

#### Acceptance Criteria

1. WHEN requesting IDE features (completion, diagnostics, hover) THEN the system SHALL first attempt to use external LSP servers
2. WHEN external LSP is available THEN the system SHALL query it for semantic information and forward results to IDE
3. WHEN external LSP is unavailable THEN the system SHALL fall back to configured IDE rules (YAML/JSON)
4. WHEN configured rules are unavailable THEN the system SHALL fall back to built-in language-specific providers
5. WHEN built-in providers are unavailable THEN the system SHALL provide generic text-based IDE features
6. WHEN LSP server fails THEN the system SHALL gracefully fall back to next available provider
7. WHEN IDE configuration changes THEN the system SHALL reload without restarting
8. WHEN configuration is invalid THEN the system SHALL report errors with clear remediation steps
9. WHEN LSP server becomes available THEN the system SHALL automatically use it without restart
10. WHEN LSP server becomes unavailable THEN the system SHALL automatically fall back to next provider

**Priority**: MUST

**Phase**: Phase 2

**Provider Priority (Highest to Lowest)**:

1. External LSP servers (rust-analyzer, typescript-language-server, pylsp, etc. - maintained by language communities)
2. Configured IDE rules (YAML/JSON configuration files for custom IDE behavior)
3. Built-in language-specific providers (Rust, TypeScript, Python - internal implementations)
4. Generic text-based IDE features (fallback for any language)

**Implementation Note**: Ricecoder already has `ricecoder-external-lsp` crate with Tier 1 server support (rust-analyzer, typescript-language-server, pylsp). IDE integration must leverage this existing infrastructure.

### Requirement 3: VS Code Extension

**User Story:** As a VS Code user, I want native ricecoder integration, so that I can access all features seamlessly.

#### Acceptance Criteria

1. WHEN installing THEN the system SHALL provide VS Code extension
2. WHEN using THEN the system SHALL integrate with VS Code UI
3. WHEN commanding THEN the system SHALL support command palette integration
4. WHEN viewing THEN the system SHALL provide custom panels and views
5. WHEN configuring THEN the system SHALL use VS Code settings
6. WHEN updating THEN the system SHALL support automatic updates

**Priority**: SHOULD

**Phase**: Phase 2

### Requirement 4: Terminal Editor Integration

**User Story:** As a terminal editor user, I want ricecoder integration, so that I can use AI assistance in vim/neovim/emacs.

#### Acceptance Criteria

1. WHEN integrating THEN the system SHALL support vim/neovim plugins
2. WHEN providing THEN the system SHALL offer emacs integration
3. WHEN communicating THEN the system SHALL use editor-specific protocols
4. WHEN configuring THEN the system SHALL support editor configuration files
5. WHEN updating THEN the system SHALL support plugin manager updates

**Priority**: SHOULD

**Phase**: Phase 2

---

## Dependencies

- `ricecoder-external-lsp` crate - External LSP server integration (Tier 1: rust-analyzer, typescript-language-server, pylsp)
- `ricecoder-completion` crate - Code completion engine
- `ricecoder-cli` crate - CLI backend
- `ricecoder-storage` crate - Path resolution and storage abstraction

## Related Specs

- `.kiro/specs/ricecoder-tui/` - Terminal interface
- `.kiro/specs/ricecoder-sessions/` - Session management
- `.kiro/specs/ricecoder-completion/` - Code completion system

## Architecture Notes

**Ricecoder's LSP Integration Strategy**:

Ricecoder does NOT implement LSP servers. Instead, it:

1. **Discovers External LSP Servers**: Uses `ricecoder-external-lsp` to find and connect to external LSP servers (rust-analyzer, tsserver, pylsp, etc.)
2. **Queries for Semantic Intelligence**: Sends requests to external LSP servers for completions, diagnostics, hover information, etc.
3. **Passes Results to IDEs**: IDE extensions receive semantic data from ricecoder and display it to users
4. **Graceful Fallback**: Falls back to configured rules or built-in providers when external LSP is unavailable

**Existing Infrastructure**:

- `ricecoder-external-lsp` crate already implements Tier 1 server support with 38 tests
- Supports: rust-analyzer, typescript-language-server, pylsp
- Includes process management, health checks, restart policies
- Provides consistent interface for querying external LSP servers

**IDE Integration Scope**:

This spec focuses on connecting ricecoder to IDEs (VS Code, vim, neovim, emacs), not on implementing LSP servers. The IDE integration layer:

1. Receives requests from IDE extensions
2. Queries `ricecoder-external-lsp` for semantic information
3. Forwards results back to IDE extensions
4. Manages IDE-specific communication protocols
