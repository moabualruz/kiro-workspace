# Ricecoder IDE Integration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The IDE Integration module provides VS Code extension, LSP server mode, and terminal editor integration for seamless IDE workflows.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    IDE Manager                               │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   VS Code   │  │    LSP      │  │    Terminal         │ │
│  │  Extension  │  │   Server    │  │    Integration      │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Command   │  │   Status    │  │    Notification     │ │
│  │   Handler   │  │   Provider  │  │    Service          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### IdeManager - Central coordinator
### VsCodeExtension - VS Code extension
### LspServer - LSP server mode
### TerminalIntegration - Terminal editor integration
### CommandHandler - Handles IDE commands
### StatusProvider - Provides status information
### NotificationService - Sends notifications

## Data Models

```rust
pub struct IdeConfig {
    pub vscode: VsCodeConfig,
    pub lsp_server: LspServerConfig,
    pub terminal: TerminalConfig,
}

pub struct VsCodeConfig {
    pub enabled: bool,
    pub features: Vec<Feature>,
}

pub struct LspServerConfig {
    pub port: u16,
    pub capabilities: Vec<Capability>,
}

pub enum Feature {
    Completion,
    Diagnostics,
    CodeActions,
    Hover,
    References,
}
```

## Correctness Properties

### Property 1: LSP Protocol Compliance
*For any* LSP request, the response SHALL comply with the LSP specification.
**Validates: Requirements 1.1, 1.2**

### Property 2: Command Execution Consistency
*For any* IDE command, execution SHALL produce consistent results.
**Validates: Requirements 2.1, 2.2**

---

## Dependencies

- `ricecoder-lsp` - LSP functionality
- `tower-lsp` - LSP server framework
