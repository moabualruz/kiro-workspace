# Ricecoder IDE Integration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Last Updated**: December 9, 2025

**Phase**: Phase 2

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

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

---

## Overview

The IDE Integration module connects ricecoder to popular IDEs and editors (VS Code, vim, neovim, emacs). Ricecoder queries external LSP servers for semantic intelligence and passes results to IDE extensions. This enables IDE users to access ricecoder's AI-powered features while leveraging specialized, maintained language tools.

**Key Principle**: Ricecoder does NOT implement LSP servers. Instead, it integrates with external LSP servers (rust-analyzer, typescript-language-server, pylsp) and passes their semantic intelligence to IDEs.

**Critical Requirements**:
- All path resolution MUST use `ricecoder_storage::PathResolver` - no hardcoded paths
- All IDE configuration must be validated with clear error messages and remediation steps
- Provider chain must support hot-reload without restart
- Graceful fallback must preserve functionality through entire chain

## Architecture

```text
┌─────────────────────────────────────────────────────────────────────────┐
│                         IDE Extensions Layer                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌────────────┐  │
│  │  VS Code     │  │  Vim/Neovim  │  │  Emacs       │  │  Other     │  │
│  │  Extension   │  │  Plugin      │  │  Integration │  │  IDEs      │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  └────────────┘  │
└─────────────────────────────────────────────────────────────────────────┘
                                    │
                    IDE-specific communication protocols
                    (JSON-RPC, stdio, sockets, etc.)
                                    │
┌─────────────────────────────────────────────────────────────────────────┐
│                    IDE Integration Manager                               │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │  IDE Request Handler                                             │  │
│  │  - Receives requests from IDE extensions                         │  │
│  │  - Routes to appropriate provider chain                          │  │
│  │  - Formats responses for IDE consumption                         │  │
│  └──────────────────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │  Provider Chain Manager                                          │  │
│  │  - Priority 1: External LSP Servers (rust-analyzer, tsserver)   │  │
│  │  - Priority 2: Configured IDE Rules (YAML/JSON)                 │  │
│  │  - Priority 3: Built-in Language Providers                      │  │
│  │  - Priority 4: Generic Text-based Features                      │  │
│  └──────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────┘
                                    │
┌─────────────────────────────────────────────────────────────────────────┐
│                    External LSP Integration Layer                        │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │  ricecoder-external-lsp (Tier 1 Support)                         │  │
│  │  - rust-analyzer (Rust)                                          │  │
│  │  - typescript-language-server (TypeScript/JavaScript)            │  │
│  │  - pylsp (Python)                                                │  │
│  │  - Process management, health checks, restart policies           │  │
│  └──────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. IDE Integration Manager
Central coordinator for IDE communication and provider chain management.

**Responsibilities**:
- Receive requests from IDE extensions
- Route requests through provider chain
- Format responses for IDE consumption
- Manage IDE-specific communication protocols
- Establish and maintain IDE connections
- Handle IDE-specific communication protocols (JSON-RPC, stdio, sockets)

**Interface**:
```rust
pub trait IdeIntegrationManager: Send + Sync {
    async fn handle_completion_request(&self, params: CompletionParams) -> Result<Vec<CompletionItem>>;
    async fn handle_diagnostics_request(&self, params: DiagnosticsParams) -> Result<Vec<Diagnostic>>;
    async fn handle_hover_request(&self, params: HoverParams) -> Result<Option<Hover>>;
    async fn handle_definition_request(&self, params: DefinitionParams) -> Result<Option<Location>>;
    async fn establish_connection(&self, ide_type: &str) -> Result<()>;
    async fn close_connection(&self, ide_type: &str) -> Result<()>;
}
```

### 2. Provider Chain Manager
Implements the LSP-first provider priority chain with hot-reload support.

**Responsibilities**:
- Query external LSP servers first (Priority 1)
- Fall back to configured rules if LSP unavailable (Priority 2)
- Fall back to built-in providers if rules unavailable (Priority 3)
- Fall back to generic features if all else fails (Priority 4)
- Handle provider availability changes without restart (hot-reload)
- Automatically switch providers when availability changes
- Preserve functionality through entire fallback chain

**Interface**:
```rust
pub trait ProviderChain: Send + Sync {
    async fn get_completions(&self, language: &str, context: &Context) -> Result<Vec<CompletionItem>>;
    async fn get_diagnostics(&self, language: &str, source: &str) -> Result<Vec<Diagnostic>>;
    async fn get_hover(&self, language: &str, context: &Context) -> Result<Option<Hover>>;
    async fn get_definition(&self, language: &str, context: &Context) -> Result<Option<Location>>;
    fn on_provider_availability_changed(&self, callback: Box<dyn Fn(ProviderChange)>);
    async fn reload_configuration(&self) -> Result<()>;
}
```

### 3. VS Code Extension Handler
Manages VS Code-specific integration and communication.

**Responsibilities**:
- Receive requests from VS Code extension via JSON-RPC
- Translate VS Code protocol to ricecoder protocol
- Format responses for VS Code consumption
- Manage VS Code settings and configuration
- Support command palette integration
- Support custom panels and views
- Handle VS Code-specific settings (from `settings.json`)
- Support automatic extension updates

**Key Features**:
- JSON-RPC communication protocol
- VS Code settings integration
- Command palette commands
- Custom UI panels and views
- Keyboard shortcuts and keybindings

### 4. Terminal Editor Integration Handler
Manages vim/neovim/emacs integration.

**Responsibilities**:
- Receive requests from terminal editor plugins
- Translate editor-specific protocols to ricecoder protocol
- Format responses for editor consumption
- Manage editor-specific configuration
- Support vim/neovim plugin manager integration
- Support emacs package manager integration

**Key Features**:
- Vim/Neovim plugin support (VimScript/Lua)
- Emacs integration (Elisp)
- Editor-specific configuration files
- Plugin manager compatibility

### 5. Configuration Manager
Manages IDE integration configuration with validation and hot-reload.

**Responsibilities**:
- Load IDE configuration from YAML/JSON files
- Validate configuration against schema
- Support hot-reload of configuration without restart
- Provide clear error messages with remediation steps
- Use `ricecoder_storage::PathResolver` for all path resolution
- Support IDE-specific settings per IDE type
- Monitor configuration files for changes

**Configuration Sources** (priority order):
1. Runtime overrides (CLI flags, API calls)
2. IDE-specific settings (VS Code settings.json, vim config, etc.)
3. Project-level configuration (`projects/ricecoder/config/ide-integration.yaml`)
4. User-level configuration (`~/.ricecoder/ide-integration.yaml`)
5. Built-in defaults

## Data Models

```rust
pub struct IdeIntegrationConfig {
    pub vscode: Option<VsCodeConfig>,
    pub terminal: Option<TerminalConfig>,
    pub providers: ProviderChainConfig,
}

pub struct VsCodeConfig {
    pub enabled: bool,
    pub port: u16,
    pub features: Vec<String>,
    pub settings: serde_json::Value,  // VS Code settings
}

pub struct TerminalConfig {
    pub vim: Option<VimConfig>,
    pub neovim: Option<NeovimConfig>,
    pub emacs: Option<EmacsConfig>,
}

pub struct VimConfig {
    pub enabled: bool,
    pub plugin_manager: String,  // vim-plug, packer, etc.
}

pub struct NeovimConfig {
    pub enabled: bool,
    pub plugin_manager: String,  // packer, lazy.nvim, etc.
}

pub struct EmacsConfig {
    pub enabled: bool,
    pub package_manager: String,  // use-package, straight.el, etc.
}

pub struct ProviderChainConfig {
    pub external_lsp: ExternalLspConfig,
    pub configured_rules: Option<ConfiguredRulesConfig>,
    pub builtin_providers: BuiltinProvidersConfig,
}

pub struct ExternalLspConfig {
    pub enabled: bool,
    pub servers: HashMap<String, LspServerConfig>,
    pub health_check_interval_ms: u64,
}

pub struct LspServerConfig {
    pub language: String,
    pub command: String,
    pub args: Vec<String>,
    pub timeout_ms: u64,
}

pub struct ConfiguredRulesConfig {
    pub enabled: bool,
    pub rules_path: String,  // Resolved via ricecoder_storage::PathResolver
}

pub struct BuiltinProvidersConfig {
    pub enabled: bool,
    pub languages: Vec<String>,
}

pub struct CompletionParams {
    pub language: String,
    pub file_path: String,  // Resolved via ricecoder_storage::PathResolver
    pub position: Position,
    pub context: String,
}

pub struct DiagnosticsParams {
    pub language: String,
    pub file_path: String,  // Resolved via ricecoder_storage::PathResolver
    pub source: String,
}

pub struct HoverParams {
    pub language: String,
    pub file_path: String,  // Resolved via ricecoder_storage::PathResolver
    pub position: Position,
}

pub struct DefinitionParams {
    pub language: String,
    pub file_path: String,  // Resolved via ricecoder_storage::PathResolver
    pub position: Position,
}

pub struct Diagnostic {
    pub range: Range,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: String,
}

pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionItemKind,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub insert_text: String,
}

pub struct Hover {
    pub contents: String,
    pub range: Option<Range>,
}

pub struct Location {
    pub file_path: String,  // Resolved via ricecoder_storage::PathResolver
    pub range: Range,
}

pub struct Position {
    pub line: u32,
    pub character: u32,
}

pub struct Range {
    pub start: Position,
    pub end: Position,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: External LSP-First Provider Chain
*For any* IDE feature request (completion, diagnostics, hover, definition), the system SHALL attempt to use external LSP servers first, then fall back through the provider chain in order: LSP → Configured Rules → Built-in Providers → Generic Features.
**Validates: Requirements 2.1, 2.2, 2.3, 2.4, 2.5**

### Property 2: Graceful Fallback on LSP Failure
*For any* external LSP server failure, the system SHALL gracefully fall back to the next available provider without losing functionality. The IDE SHALL receive a valid response from some provider in the chain.
**Validates: Requirements 2.6**

### Property 3: Hot-Reload Configuration
*For any* IDE configuration change, the system SHALL reload configuration without restarting. When LSP server availability changes, the system SHALL automatically switch providers without restart.
**Validates: Requirements 2.7, 2.9, 2.10**

### Property 4: Configuration Validation
*For any* invalid IDE configuration, the system SHALL report errors with clear remediation steps. Error messages SHALL include the specific field, the invalid value, and instructions to fix it.
**Validates: Requirements 2.8**

### Property 5: IDE Request Handling
*For any* IDE request, the system SHALL establish communication, process the request through the provider chain, and return results in IDE-specific format. All file paths SHALL be resolved using `ricecoder_storage::PathResolver`.
**Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5**

### Property 6: IDE-Specific Configuration
*For any* IDE-specific setting (VS Code settings, vim config, emacs config), the system SHALL support IDE-specific configuration and apply it correctly without affecting other IDEs.
**Validates: Requirements 1.6, 3.1, 3.5, 4.1, 4.4**

### Property 7: Path Resolution
*For any* file path operation, the system SHALL use `ricecoder_storage::PathResolver` for resolution. No hardcoded paths are permitted.
**Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5**

## Error Handling

**Provider Chain Errors** (Graceful Fallback):
- External LSP unavailable → Fall back to configured rules (preserve functionality)
- Configured rules unavailable → Fall back to built-in providers (preserve functionality)
- Built-in providers unavailable → Fall back to generic features (preserve functionality)
- All providers unavailable → Return generic error with fallback suggestion
- LSP server failure → Automatically switch to next provider without restart

**Configuration Errors** (Clear Remediation):
- Invalid YAML/JSON → Report parse error with line number and remediation steps
- Missing required fields → Report missing field with example configuration
- Invalid values → Report invalid value with list of valid options
- Path resolution errors → Report path error with remediation (use `ricecoder_storage::PathResolver`)
- LSP server not found → Report with instructions to install/configure LSP server

**IDE Communication Errors**:
- Connection lost → Attempt reconnect with exponential backoff (max 5 retries)
- Request timeout → Return timeout error to IDE with configurable timeout
- Protocol mismatch → Log error and attempt recovery
- IDE extension disconnected → Clean up resources and prepare for reconnection

**Error Response Format**:
All errors must include:
- Error code (for IDE-specific handling)
- Human-readable message
- Remediation steps (for configuration errors)
- Fallback suggestion (for provider chain errors)

## Testing Strategy

### Unit Testing

Unit tests verify specific components in isolation:

- Provider chain selection logic (verify correct provider is selected for each language)
- Configuration loading and validation (verify valid/invalid configs are handled correctly)
- IDE request parsing and response formatting (verify IDE-specific formats are correct)
- Error handling and fallback behavior (verify graceful degradation through chain)
- Path resolution using `ricecoder_storage::PathResolver` (verify no hardcoded paths)
- IDE-specific configuration application (verify settings are applied per IDE)

### Property-Based Testing

Property-based tests verify universal properties across all inputs (100+ iterations each):

- **Property 1**: External LSP-first provider chain - verify LSP is queried first for all feature types
- **Property 2**: Graceful fallback on LSP failure - verify functionality preserved through chain
- **Property 3**: Hot-reload configuration - verify configuration reloads without restart
- **Property 4**: Configuration validation - verify invalid configs are rejected with clear errors
- **Property 5**: IDE request handling - verify requests are processed and responses formatted correctly
- **Property 6**: IDE-specific configuration - verify IDE-specific settings are applied correctly
- **Property 7**: Path resolution - verify all paths use `ricecoder_storage::PathResolver`

### Integration Testing

Integration tests verify component interactions:

- IDE extension → IDE Integration Manager → Provider Chain → External LSP
- Configuration changes → Provider chain updates → IDE notification
- IDE request → Response formatting → IDE consumption
- LSP server availability changes → Automatic provider switching
- Multiple IDE connections → Isolated configuration per IDE
- Error scenarios → Graceful fallback through provider chain

### Test Coverage Requirements

- Minimum 80% code coverage for core components
- 100% coverage for error handling paths
- All public APIs must have tests
- All provider chain transitions must be tested
- All IDE-specific features must be tested

## Dependencies

- `ricecoder-external-lsp` - External LSP server integration (Tier 1: rust-analyzer, typescript-language-server, pylsp)
- `ricecoder-completion` - Code completion engine
- `ricecoder-storage` - Path resolution and storage abstraction
- `serde` - Configuration serialization/deserialization
- `tokio` - Async runtime
- `thiserror` - Error handling
