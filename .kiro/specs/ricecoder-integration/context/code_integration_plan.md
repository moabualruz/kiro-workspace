# RiceCoder Code Integration Plan: Systematic Code Reuse Implementation

## Overview

This document outlines the systematic approach for integrating code from Helix, Zed, and Lapce into RiceCoder. Following the user's directive: **"remove old code that was trying to achieve something, get the new code in (copy files as is), then refactor them to fit in our standards and project"**.

## Integration Methodology

### Step 1: Remove Old Code
**Identify and remove existing implementations** that duplicate functionality from the source projects.

### Step 2: Copy Files As-Is
**Direct file copying** from source repositories without modifications to preserve working functionality.

### Step 3: Refactor to RiceCoder Standards
**Systematic adaptation** to RiceCoder's architecture, naming, error handling, and patterns.

## Component Integration Roadmap

### Phase 1A: LSP Integration (Week 1)

#### 1. Remove Old LSP Code
```bash
# Remove existing LSP implementations
rm -rf crates/ricecoder-lsp/src/
rm -rf crates/ricecoder-language-server/src/
```

#### 2. Copy Zed LSP Client (As-Is)
```bash
# Copy Zed's LSP client
cp -r projects/zed/crates/lsp/src/ crates/ricecoder-lsp/src/
cp projects/zed/crates/lsp/Cargo.toml crates/ricecoder-lsp/

# Copy Zed's language configurations
cp -r projects/zed/crates/languages/src/ crates/ricecoder-languages/src/
cp projects/zed/crates/languages/Cargo.toml crates/ricecoder-languages/
```

#### 3. Refactor to RiceCoder Standards
```rust
// Before: Zed naming and patterns
pub struct LanguageServer {
    server_id: LanguageServerId,
    name: LanguageServerName,
    capabilities: ServerCapabilities,
}

// After: RiceCoder patterns
pub struct RiceCoderLanguageServer {
    server_id: ServerId,
    name: ServerName,
    capabilities: LspCapabilities,
    ricecoder_extensions: RiceCoderLspExtensions,
}
```

### Phase 1B: Text Editing Engine (Week 2)

#### 1. Remove Old Text Editing
```bash
# Remove existing text editing implementations
rm -rf crates/ricecoder-core/src/text/
rm -rf crates/ricecoder-core/src/editor/
```

#### 2. Copy Multi-Editor Components (As-Is)
```bash
# Zed multi-buffer editor
cp -r projects/zed/crates/editor/src/ crates/ricecoder-editor/src/
cp projects/zed/crates/editor/Cargo.toml crates/ricecoder-editor/

# Helix rope and transactions
cp projects/helix/helix-core/src/rope.rs crates/ricecoder-core/src/
cp projects/helix/helix-core/src/transaction.rs crates/ricecoder-core/src/
cp projects/helix/helix-core/src/diff.rs crates/ricecoder-core/src/

# Lapce syntax highlighting
cp -r projects/lapce/lapce-core/src/syntax/ crates/ricecoder-syntax/src/
```

#### 3. Refactor Integration
```rust
// Create unified text engine
pub struct RiceCoderTextEngine {
    zed_multi_buffer: ZedMultiBufferEditor,
    helix_rope: HelixRope,
    helix_transactions: HelixTransactionManager,
    lapce_syntax: LapceSyntaxHighlighter,
}
```

### Phase 1C: TUI Components (Week 3)

#### 1. Remove Old TUI Code
```bash
# Remove existing TUI implementations
rm -rf crates/ricecoder-tui/src/widgets/
rm -rf crates/ricecoder-tui/src/components/
```

#### 2. Copy Helix TUI (As-Is)
```bash
# Copy Helix TUI widgets
cp -r projects/helix/helix-tui/src/widgets/ crates/ricecoder-tui/src/widgets/
cp projects/helix/helix-tui/src/lib.rs crates/ricecoder-tui/src/
cp projects/helix/helix-tui/Cargo.toml crates/ricecoder-tui/

# Copy Helix completion and picker
cp projects/helix/helix-term/src/ui/completion.rs crates/ricecoder-tui/src/
cp projects/helix/helix-term/src/ui/picker.rs crates/ricecoder-tui/src/
```

#### 3. Refactor for Ratatui Integration
```rust
// Adapt Helix widgets to work with Ratatui
pub struct RiceCoderWidgets {
    helix_block: HelixBlockAdapter,
    helix_paragraph: HelixParagraphAdapter,
    helix_table: HelixTableAdapter,
    ratatui_layout: RatatuiLayoutSystem,
}
```

### Phase 1D: Plugin System (Week 4)

#### 1. Remove Old Plugin Code
```bash
# Remove existing plugin implementations
rm -rf crates/ricecoder-plugins/src/
rm -rf crates/ricecoder-tools/src/
```

#### 2. Copy Lapce WASI System (As-Is)
```bash
# Copy Lapce WASI plugin system
cp -r projects/lapce/lapce-proxy/src/plugin/wasi/ crates/ricecoder-plugins/src/wasi/
cp projects/lapce/lapce-proxy/src/plugin/mod.rs crates/ricecoder-plugins/src/

# Copy Zed extension patterns (study material)
cp -r projects/zed/extensions/ docs/extension-patterns/
```

#### 3. Refactor Tool Architecture
```rust
// Create RiceCoder tool system
pub struct RiceCoderToolSystem {
    lapce_wasi_host: LapceWasiHost,
    tool_registry: ToolRegistry,
    security_manager: RiceCoderSecurityManager,
    ricecoder_extensions: RiceCoderToolExtensions,
}
```

## Refactoring Standards

### 1. Naming Conventions
```rust
// Zed → RiceCoder
LanguageServer → RiceCoderLanguageServer
ServerCapabilities → LspServerCapabilities
Editor → RiceCoderEditor

// Helix → RiceCoder
Rope → RiceCoderRope
Transaction → RiceCoderTransaction
Completion → RiceCoderCompletion

// Lapce → RiceCoder
WasiHost → RiceCoderWasiHost
PluginCatalog → ToolRegistry
```

### 2. Error Handling
```rust
// Before: Zed/Lapce error types
pub fn connect(&self) -> Result<(), anyhow::Error>

// After: RiceCoder error types
pub fn connect(&self) -> Result<(), RiceCoderError>
```

### 3. Configuration
```rust
// Before: Individual configs
pub struct LspConfig { ... }
pub struct EditorConfig { ... }

// After: Unified RiceCoder config
pub struct RiceCoderConfig {
    lsp: LspConfig,
    editor: EditorConfig,
    tools: ToolConfig,
}
```

### 4. Logging and Tracing
```rust
// Before: Various logging approaches
log::info!("Connecting to LSP server");
tracing::info!("File opened");

// After: Unified RiceCoder logging
ricecoder_core::log::info!("LSP server connected");
```

### 5. Async Runtime
```rust
// Before: Mixed async runtimes
tokio::spawn(async { ... });  // Zed
smol::spawn(async { ... });   // Lapce

// After: RiceCoder's chosen runtime
ricecoder_runtime::spawn(async { ... });
```

## Integration Testing Strategy

### 1. Component Isolation Tests
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zed_lsp_integration() {
        // Test Zed LSP client in RiceCoder context
    }

    #[test]
    fn test_helix_rope_operations() {
        // Test Helix rope with RiceCoder transactions
    }
}
```

### 2. Cross-Component Integration Tests
```rust
#[cfg(test)]
mod integration_tests {
    #[test]
    fn test_full_editing_workflow() {
        // Test Zed editor + Helix rope + Lapce syntax
    }

    #[test]
    fn test_lsp_completion_integration() {
        // Test Zed LSP + Helix completion + RiceCoder UI
    }
}
```

### 3. Performance Regression Tests
```rust
#[test]
fn test_performance_regression() {
    // Ensure copied code maintains performance
    // Compare against baseline metrics
}
```

## Dependency Management

### 1. Cargo.toml Updates
```toml
# Add new dependencies from source projects
[dependencies]
# Zed components
zed-lsp = { path = "../zed-lsp-adapter" }
zed-editor = { path = "../zed-editor-adapter" }

# Helix components  
helix-core = { path = "../helix-core-adapter" }
helix-tui = { path = "../helix-tui-adapter" }

# Lapce components
lapce-wasi = { path = "../lapce-wasi-adapter" }
```

### 2. Feature Flags
```toml
[features]
# Enable source components
zed-lsp = []
helix-tui = []
lapce-wasi = []

# Combined features
lsp-client = ["zed-lsp"]
text-editing = ["zed-editor", "helix-core"]
ui-components = ["helix-tui"]
plugin-system = ["lapce-wasi"]
```

## Quality Assurance

### 1. Code Review Checklist
- [ ] Naming follows RiceCoder conventions
- [ ] Error types use RiceCoder error hierarchy
- [ ] Logging uses unified RiceCoder logging
- [ ] Configuration integrates with RiceCoder config system
- [ ] Async code uses RiceCoder runtime
- [ ] Tests follow RiceCoder testing patterns

### 2. Integration Validation
- [ ] Component builds successfully
- [ ] Basic functionality works
- [ ] Performance meets requirements
- [ ] Memory usage is acceptable
- [ ] Error handling is comprehensive

### 3. Documentation Updates
- [ ] Update API documentation
- [ ] Add integration guides
- [ ] Update architecture diagrams
- [ ] Document configuration options

## Rollback Strategy

### 1. Component Isolation
Each copied component should be in its own crate initially:
```
crates/
├── ricecoder-lsp-zed/      # Zed LSP (to be integrated)
├── ricecoder-editor-zed/   # Zed editor (to be integrated)
├── ricecoder-tui-helix/    # Helix TUI (to be integrated)
└── ricecoder-plugins-lapce/ # Lapce plugins (to be integrated)
```

### 2. Gradual Integration
- Start with isolated components
- Add integration layers gradually
- Maintain ability to rollback individual components
- Comprehensive testing at each integration step

## Success Metrics

### Code Integration Metrics
- [ ] All copied components build successfully
- [ ] 90% of copied code refactored to RiceCoder standards
- [ ] All integration tests passing
- [ ] Performance meets or exceeds requirements

### Quality Metrics
- [ ] Zero critical bugs from copied code
- [ ] Comprehensive error handling
- [ ] Full test coverage for integrated components
- [ ] Documentation updated and accurate

### Timeline Metrics
- [ ] Phase 1 complete within 4 weeks
- [ ] All components integrated within 8 weeks
- [ ] Full system tested within 9 weeks
- [ ] Performance validated within 10 weeks

## Implementation Command Sequence

```bash
# Phase 1A: LSP Integration
./scripts/integrate-zed-lsp.sh
./scripts/refactor-lsp-standards.sh
./scripts/test-lsp-integration.sh

# Phase 1B: Text Editing
./scripts/integrate-text-engine.sh
./scripts/refactor-text-standards.sh
./scripts/test-text-integration.sh

# Phase 1C: TUI Components
./scripts/integrate-helix-tui.sh
./scripts/refactor-tui-standards.sh
./scripts/test-tui-integration.sh

# Phase 1D: Plugin System
./scripts/integrate-lapce-wasi.sh
./scripts/refactor-plugin-standards.sh
./scripts/test-plugin-integration.sh
```

This systematic approach ensures clean integration of battle-tested code while maintaining RiceCoder's architectural integrity and standards.</content>
<parameter name="filePath">D:\work\kiro-workspace\.kiro\specs\ricecoder-release-alpha\context\code_integration_plan.md