# External LSP Integration - Requirements

**Status**: Phase 4 - Beta Polishing (End of Phase)

**Date**: December 4, 2025

**Purpose**: Integrate with external Language Server Protocol (LSP) servers to provide real semantic intelligence for code completion, diagnostics, hover, and navigation.

**Architecture**: Language-Agnostic, Configuration-Driven, Process-Managed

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

---

## Introduction

The current ricecoder LSP and completion systems use internal, hardcoded rules that provide basic keyword completions but lack real semantic understanding. This spec defines the integration with external LSP servers (rust-analyzer, tsserver, pylsp, gopls, etc.) to provide production-quality semantic intelligence including type inference, go-to-definition, find references, and project-aware completions.

## Glossary

- **External LSP Server**: A standalone language server process (e.g., rust-analyzer, tsserver) that implements the Language Server Protocol
- **LSP Client**: The ricecoder component that communicates with external LSP servers
- **Process Manager**: Component responsible for spawning, monitoring, and terminating external LSP server processes
- **LSP Proxy**: Middleware that routes requests between ricecoder and appropriate external LSP servers
- **Capability Negotiation**: LSP handshake process to determine supported features
- **Workspace Root**: The root directory of the project being analyzed
- **Language Server Registry**: Configuration mapping languages to their LSP server executables and transformation rules
- **Fallback Provider**: Internal completion/diagnostics provider used when external LSP is unavailable
- **Health Check**: Periodic verification that external LSP servers are responsive
- **Graceful Degradation**: Falling back to internal providers when external LSP fails
- **Output Mapping**: Configuration-driven transformation rules that convert LSP server responses to ricecoder internal models
- **Transformation Rule**: A rule that extracts and transforms fields from LSP server responses using JSON path expressions
- **JSON Path Expression**: A query language for extracting values from JSON structures (e.g., `$.result.items[*].label`)

---

## Requirements

### Requirement 0: Code Reusability Across Ricecoder Crates

**User Story:** As a developer, I want to reuse common code patterns across ricecoder crates, so that I can reduce duplication and maintain consistency.

#### Acceptance Criteria (ELSP-0)

1. WHEN implementing external LSP features THEN the system SHALL reuse existing LSP types from `ricecoder-lsp`
2. WHEN implementing process management THEN the system SHALL use common patterns from `ricecoder-commands`
3. WHEN implementing configuration loading THEN the system SHALL use `ricecoder-storage` crate
4. WHEN implementing error handling THEN the system SHALL use common error types from shared crates
5. WHEN code is duplicated across crates THEN the system SHALL refactor to shared modules

### Requirement 1: External LSP Server Process Management

**User Story:** As a developer, I want ricecoder to automatically manage external LSP server processes, so that I get semantic intelligence without manual server management.

#### Acceptance Criteria (ELSP-1)

1. WHEN a file is opened THEN the system SHALL spawn the appropriate external LSP server if not already running
2. WHEN spawning an LSP server THEN the system SHALL use the configured executable path and arguments
3. WHEN an LSP server crashes THEN the system SHALL attempt automatic restart with exponential backoff
4. WHEN ricecoder shuts down THEN the system SHALL gracefully terminate all managed LSP server processes
5. WHEN an LSP server is unresponsive THEN the system SHALL detect via health checks and restart
6. WHEN multiple files of the same language are open THEN the system SHALL reuse the same LSP server instance

### Requirement 2: LSP Server Registry and Configuration

**User Story:** As a system administrator, I want to configure which LSP servers to use for each language and map their output to ricecoder models, so that I can support unlimited LSP servers and customize the development environment.

#### Acceptance Criteria (ELSP-2)

1. WHEN loading configuration THEN the system SHALL read LSP server definitions from configuration files (YAML)
2. WHEN a language has no configured LSP server THEN the system SHALL fall back to internal providers
3. WHEN configuration specifies a custom LSP server THEN the system SHALL use the custom executable
4. WHEN configuration changes THEN the system SHALL reload without restarting ricecoder
5. WHEN an LSP server executable is not found THEN the system SHALL report clear error with installation instructions
6. WHEN multiple LSP servers are configured for a language THEN the system SHALL use the first available
7. WHEN an LSP server is not in the built-in list THEN the system SHALL support configuring it via configuration files
8. WHEN LSP server output needs mapping to ricecoder models THEN the system SHALL use configured transformation rules

### Requirement 2.5: LSP Output Mapping and Transformation

**User Story:** As a developer, I want to map external LSP server output to ricecoder's internal models, so that I can support any LSP server regardless of its response format variations.

#### Acceptance Criteria (ELSP-2.5)

1. WHEN an LSP server returns completion items THEN the system SHALL apply configured transformation rules to map to ricecoder CompletionItem
2. WHEN an LSP server returns diagnostics THEN the system SHALL apply configured transformation rules to map to ricecoder Diagnostic
3. WHEN an LSP server returns hover information THEN the system SHALL apply configured transformation rules to map to ricecoder HoverInfo
4. WHEN transformation rules are not defined THEN the system SHALL use default LSP-compliant mapping
5. WHEN transformation rules contain invalid expressions THEN the system SHALL report clear error with rule location
6. WHEN LSP server response structure differs from standard THEN the system SHALL support custom JSON path expressions for field extraction
7. WHEN multiple transformation rules apply THEN the system SHALL apply them in order with output of one feeding into next

### Requirement 3: LSP Client Communication

**User Story:** As a developer, I want ricecoder to communicate with external LSP servers using the standard protocol, so that I get accurate semantic information.

#### Acceptance Criteria (ELSP-3)

1. WHEN connecting to an LSP server THEN the system SHALL perform capability negotiation
2. WHEN sending requests THEN the system SHALL use JSON-RPC 2.0 over stdio
3. WHEN receiving responses THEN the system SHALL parse and validate against LSP specification
4. WHEN a request times out THEN the system SHALL return graceful error and continue operation
5. WHEN the LSP server sends notifications THEN the system SHALL process them asynchronously
6. WHEN document changes occur THEN the system SHALL send incremental sync updates to LSP server

### Requirement 4: Semantic Completion Integration

**User Story:** As a developer, I want code completions from external LSP servers, so that I get accurate, project-aware suggestions.

#### Acceptance Criteria (ELSP-4)

1. WHEN requesting completions THEN the system SHALL forward to external LSP server if available
2. WHEN external LSP returns completions THEN the system SHALL merge with internal completions
3. WHEN external LSP is unavailable THEN the system SHALL fall back to internal completion provider
4. WHEN completions include snippets THEN the system SHALL preserve snippet syntax
5. WHEN completions include documentation THEN the system SHALL display in hover/detail
6. WHEN completion is selected THEN the system SHALL apply any additional text edits from LSP

### Requirement 5: Semantic Diagnostics Integration

**User Story:** As a developer, I want real-time diagnostics from external LSP servers, so that I see actual compiler errors and warnings.

#### Acceptance Criteria (ELSP-5)

1. WHEN document changes THEN the system SHALL request diagnostics from external LSP server
2. WHEN external LSP returns diagnostics THEN the system SHALL display in editor
3. WHEN diagnostics include code actions THEN the system SHALL make them available as quick fixes
4. WHEN external LSP is unavailable THEN the system SHALL fall back to internal diagnostics
5. WHEN diagnostics are stale THEN the system SHALL clear and refresh on next change
6. WHEN multiple diagnostic sources exist THEN the system SHALL merge and deduplicate

### Requirement 6: Hover and Navigation Integration

**User Story:** As a developer, I want hover information and navigation from external LSP servers, so that I can explore code semantically.

#### Acceptance Criteria (ELSP-6)

1. WHEN hovering over a symbol THEN the system SHALL request hover info from external LSP
2. WHEN requesting go-to-definition THEN the system SHALL forward to external LSP
3. WHEN requesting find-references THEN the system SHALL forward to external LSP
4. WHEN external LSP returns locations THEN the system SHALL navigate to them
5. WHEN external LSP is unavailable THEN the system SHALL fall back to internal providers
6. WHEN hover includes markdown THEN the system SHALL render it properly

### Requirement 7: Storage Integration

**User Story:** As a developer, I want the external LSP integration to use the centralized storage system, so that configuration management is consistent.

#### Acceptance Criteria (ELSP-7)

1. WHEN loading configuration THEN the system SHALL use `ricecoder-storage` crate for path resolution
2. WHEN resolving LSP server paths THEN the system SHALL use `PathResolver` for cross-platform compatibility
3. WHEN managing configurations THEN the system SHALL support configuration hierarchy (Runtime → Project → User → Built-in → Fallback)
4. WHEN discovering LSP servers THEN the system SHALL check common installation paths
5. WHEN caching LSP server state THEN the system SHALL use storage manager

### Requirement 8: Module Organization and Documentation

**User Story:** As a developer, I want the external LSP integration to follow consistent module organization, so that the codebase is easy to navigate.

#### Acceptance Criteria (ELSP-8)

1. WHEN organizing modules THEN the system SHALL use `mod.rs` for parent modules with re-exports
2. WHEN defining public APIs THEN the system SHALL re-export all public types in `mod.rs`
3. WHEN documenting features THEN the system SHALL place documentation in `projects/ricecoder.wiki/`
4. WHEN creating feature guides THEN the system SHALL create main guide and configuration guide
5. WHEN updating documentation THEN the system SHALL update wiki home page with links

### Requirement 9: Documentation Updates and Migration

**User Story:** As a developer, I want existing documentation to be updated to reflect the new external LSP architecture, so that documentation remains accurate and helpful.

#### Acceptance Criteria (ELSP-9)

1. WHEN external LSP is integrated THEN the system SHALL update `Code-Completion.md` wiki page to document external LSP integration
2. WHEN external LSP is integrated THEN the system SHALL update `Architecture-Overview.md` wiki page with new LSP proxy layer
3. WHEN external LSP is integrated THEN the system SHALL update `LSP-Integration.md` wiki page (or create if not exists)
4. WHEN architecture changes THEN the system SHALL add migration notes for users upgrading from internal-only providers
5. WHEN documentation is updated THEN the system SHALL ensure all cross-references and links are valid
6. WHEN documentation is updated THEN the system SHALL include "Last Updated" date

### Requirement 10: Code Cleanup and Refactoring

**User Story:** As a developer, I want the codebase to be cleaned up after external LSP integration, so that the code is maintainable and clearly organized.

#### Acceptance Criteria (ELSP-10)

1. WHEN external LSP is integrated THEN internal providers SHALL be marked as "fallback" in code comments and documentation
2. WHEN external LSP is integrated THEN redundant code paths SHALL be identified and removed or consolidated
3. WHEN internal providers are used as fallback THEN the system SHALL add clear documentation explaining when fallback is used
4. WHEN code is refactored THEN the system SHALL maintain backward compatibility for existing APIs
5. WHEN code is cleaned up THEN the system SHALL ensure all tests pass and no new warnings are introduced
6. WHEN providers are marked as fallback THEN the system SHALL update module-level documentation to reflect the new architecture

---

## Non-Functional Requirements

### NFR-1: Performance

1. WHEN spawning LSP servers THEN the system SHALL complete in < 5s
2. WHEN forwarding requests THEN the system SHALL add < 50ms latency
3. WHEN processing completions THEN the system SHALL return in < 500ms
4. WHEN processing diagnostics THEN the system SHALL update in < 1s after typing stops

### NFR-2: Reliability

1. WHEN an LSP server crashes THEN the system SHALL recover within 10s
2. WHEN network issues occur THEN the system SHALL retry with exponential backoff
3. WHEN configuration is invalid THEN the system SHALL provide clear error messages
4. WHEN LSP server is unavailable THEN the system SHALL gracefully degrade to internal providers

### NFR-3: Resource Management

1. WHEN managing LSP servers THEN the system SHALL limit concurrent processes to configurable maximum
2. WHEN LSP servers are idle THEN the system SHALL terminate after configurable timeout
3. WHEN memory usage is high THEN the system SHALL restart LSP servers to reclaim memory
4. WHEN CPU usage is high THEN the system SHALL throttle requests to LSP servers

---

## Supported External LSP Servers

### Unlimited LSP Support

The system supports **any** LSP server that implements the Language Server Protocol, regardless of whether it's in the built-in list. Configuration-driven output mapping enables support for LSP servers with non-standard response formats.

### Built-in Tier 1 (Pre-configured)

| Language | LSP Server | Executable | Notes |
|----------|------------|------------|-------|
| Rust | rust-analyzer | `rust-analyzer` | Primary Rust LSP |
| TypeScript/JavaScript | tsserver | `typescript-language-server` | Via typescript-language-server wrapper |
| Python | pylsp | `pylsp` | Python Language Server |

### Built-in Tier 2 (Pre-configured)

| Language | LSP Server | Executable | Notes |
|----------|------------|------------|-------|
| Go | gopls | `gopls` | Official Go LSP |
| Java | jdtls | `jdtls` | Eclipse JDT Language Server |
| Kotlin | kotlin-language-server | `kotlin-language-server` | JetBrains Kotlin LSP |
| Dart | dart-language-server | `dart language-server` | Dart SDK LSP |

### Built-in Tier 3 (Pre-configured)

| Language | LSP Server | Executable | Notes |
|----------|------------|------------|-------|
| C/C++ | clangd | `clangd` | LLVM-based LSP |
| C# | OmniSharp | `OmniSharp` | .NET LSP |
| Ruby | solargraph | `solargraph` | Ruby LSP |
| PHP | intelephense | `intelephense` | PHP LSP |

### Custom LSP Servers

Any LSP server can be configured via `lsp-servers.yaml` with optional output mapping rules. Examples:

- Custom language-specific LSP servers
- Proprietary LSP implementations
- LSP servers with non-standard response formats
- LSP servers with custom extensions

---

## Success Criteria

- [ ] External LSP servers can be spawned and managed automatically
- [ ] LSP server registry is configurable via YAML
- [ ] Unlimited LSP servers are supported (not limited to built-in list)
- [ ] Output mapping rules can be configured for LSP server responses
- [ ] Completions from external LSP servers are integrated
- [ ] Diagnostics from external LSP servers are displayed
- [ ] Hover and navigation work with external LSP servers
- [ ] Graceful degradation to internal providers works
- [ ] Custom LSP servers can be added without code changes
- [ ] LSP server output can be transformed to ricecoder models via configuration
- [ ] Performance targets are met
- [ ] All tests pass (unit, integration, property-based)
- [ ] Documentation is complete
- [ ] Existing wiki documentation is updated (Code-Completion.md, Architecture-Overview.md, LSP-Integration.md)
- [ ] Internal providers are marked as fallback with clear documentation
- [ ] Code cleanup is complete with no redundant code paths
- [ ] Migration notes are available for users
- [ ] Configuration examples for custom LSP servers are provided

---

## Related Documents

- **Design**: `.kiro/specs/ricecoder-external-lsp/design.md`
- **Tasks**: `.kiro/specs/ricecoder-external-lsp/tasks.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Current LSP Spec**: `.kiro/specs/ricecoder-lsp/`
- **Current Completion Spec**: `.kiro/specs/ricecoder-completion/`
