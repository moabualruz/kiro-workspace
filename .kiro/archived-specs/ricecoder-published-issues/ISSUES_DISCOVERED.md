# RiceCoder Published Version - Issues Discovered (Final)

**Date Created**: December 10, 2025
**Last Updated**: December 10, 2025
**Status**: � Issues DDocumented, Analyzed, and Prioritized
**Purpose**: Comprehensive issue tracking for published ricecoder version

---

## Executive Summary

After publishing ricecoder on crates.io, a comprehensive analysis was conducted including:

1. Manual testing of the published version
2. Research of OpenCode.ai's Zen provider and configuration patterns
3. Deep code analysis of the ricecoder codebase
4. Identification of code quality and reusability issues

**Total Issues Found: 15** (consolidated from 22 raw findings)

---

## Issues Summary (Ordered by Criticality)

| Priority | # | Title | Category | Related Issues |
|----------|---|-------|----------|----------------|
| 🔴 Critical | 1 | TUI Event Loop Not Implemented | Event Loop | - |
| 🔴 Critical | 2 | Configuration System Not Functional | Configuration | #17 merged |
| 🟠 High | 3 | ZenProvider Implementation Incorrect | Provider System | #11-14 merged |
| 🟠 High | 4 | Path Resolution Inconsistent | Path Resolution | - |
| 🟡 Medium | 5 | CLI Routing Requires Subcommand | CLI Routing | #4, #5 merged |
| 🟡 Medium | 6 | Init Command Blocks in Non-Interactive Mode | Interactive Mode | - |
| 🟡 Medium | 7 | Provider Registry Not Used by Commands | Code Reusability | #15, #18 merged |
| 🟡 Medium | 8 | Config Command Has Unimplemented Features | Configuration | - |
| 🟢 Low | 9 | Error Handling Uses Unwrap/Panic | Error Handling | #20, #21 merged |
| 🟢 Low | 10 | No Graceful Shutdown Handling | TUI | - |
| 🟢 Low | 11 | Teams Module Incomplete Integration | Incomplete Feature | - |

---

## Detailed Issue Descriptions

### 🔴 CRITICAL ISSUES

---

### Issue #1: TUI Event Loop Not Implemented

**Severity**: 🔴 Critical
**Category**: Event Loop
**Impact**: TUI is completely unusable - blocks all users from core functionality

**Description**:
The TUI application starts but is completely unresponsive to any user input. The event loop in `ricecoder-tui/src/event.rs` only sends tick events every 250ms but never captures actual terminal events (keyboard, mouse, resize). This is a critical blocker that makes the TUI feature completely non-functional.

**Root Cause Analysis**:

The event loop spawns a thread that only sleeps and sends tick events:

```rust
// ricecoder-tui/src/event.rs (line 119)
thread::spawn(move || {
    let tick_interval = Duration::from_millis(250);
    let mut last_tick = std::time::Instant::now();

    loop {
        if last_tick.elapsed() >= tick_interval {
            let _ = tx_clone.send(Event::Tick);
            last_tick = std::time::Instant::now();
        }

        // TODO: Poll for actual terminal events with crossterm
        thread::sleep(Duration::from_millis(10));
    }
});
```

The TODO comment explicitly states that crossterm polling is not implemented.

**Verification**:

- Ran `rice tui` - application starts but produces no output
- No response to keyboard input
- No response to mouse input
- Must press Ctrl+C to exit (forceful termination)

**Solution**:
Implement crossterm event polling using `crossterm::event::poll()` and `crossterm::event::read()` to capture keyboard, mouse, and resize events.

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-tui/src/event.rs` (lines 93-152)
- `projects/ricecoder/crates/ricecoder-tui/src/app.rs` (lines 188-204)

---

### Issue #2: Configuration System Not Functional

**Severity**: 🔴 Critical
**Category**: Configuration
**Impact**: Users cannot configure ricecoder, no sensible defaults provided
**Merged Issues**: Original #2, #17 (FirstRunHandler not used)

**Description**:
The configuration system is fundamentally broken in multiple ways:

1. **No default configuration files created on first run**: The `FirstRunHandler` exists in `ricecoder-storage/src/first_run.rs` but is never called from the CLI entry point.

2. **Config loading not implemented**: The `ConfigCommand` has TODO comments where config loading should be:

   ```rust
   // ricecoder-cli/src/commands/config.rs (lines 54-60)
   // TODO: Load from config file if it exists
   ```

3. **Hardcoded model default**: The chat command hardcodes "gpt-4" instead of loading from config:

   ```rust
   // ricecoder-cli/src/commands/chat.rs (line 47)
   self.model.as_deref().unwrap_or("gpt-4").to_string()
   ```

4. **No environment variable substitution**: Configuration values cannot reference environment variables like `${OPENCODE_API_KEY}`.

5. **No schema validation**: Invalid configuration may cause runtime errors without helpful messages.

**Verification**:

- After `cargo install ricecoder`, config directory only contains team data
- No `ricecoder.yaml` or similar config file exists
- `rice config` shows hardcoded defaults, not loaded from file
- `rice chat` shows hardcoded "gpt-4" model

**Solution**:

1. Call `FirstRunHandler` from CLI main.rs on startup
2. Implement config loading in `ConfigCommand`
3. Create default configuration template with Zen provider
4. Implement environment variable substitution
5. Add JSON Schema validation

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-cli/src/main.rs`
- `projects/ricecoder/crates/ricecoder-cli/src/commands/config.rs`
- `projects/ricecoder/crates/ricecoder-cli/src/commands/chat.rs`
- `projects/ricecoder/crates/ricecoder-storage/src/first_run.rs`

---

### 🟠 HIGH SEVERITY ISSUES

---

### Issue #3: ZenProvider Implementation Incorrect

**Severity**: 🟠 High
**Category**: Provider System
**Impact**: Zen provider doesn't work correctly with OpenCode.ai
**Merged Issues**: Original #11, #12, #13, #14

**Description**:
The ZenProvider implementation has multiple issues that prevent it from working correctly with OpenCode.ai's Zen service:

1. **Wrong Base URL**: Uses `https://api.opencode.ai/v1` but correct URL is `https://opencode.ai/zen/v1`

   ```rust
   // ricecoder-providers/src/providers/zen.rs (line 129)
   base_url: "https://api.opencode.ai/v1".to_string(),
   ```

2. **Requires API Key for All Models**: Constructor returns error if API key is empty, but OpenCode.ai offers free models (Big Pickle, Grok Code Fast 1, GPT 5 Nano) that don't require an API key.

   ```rust
   // ricecoder-providers/src/providers/zen.rs (lines 109-113)
   if api_key.is_empty() {
       return Err(ProviderError::ConfigError("Zen API key is required".to_string()));
   }
   ```

3. **Outdated Model List**: Only lists `zen-gpt4` and `zen-gpt4-turbo`, missing all new models:
   - GPT 5.1, GPT 5.1 Codex, GPT 5.1 Codex Max
   - Claude Sonnet 4.5, Claude Haiku 4.5, Claude Opus 4.5
   - Gemini 3 Pro, Kimi K2, GLM 4.6, Qwen3 Coder

4. **Single Endpoint for All Models**: Uses only `/chat/completions` but OpenCode.ai uses different endpoints:
   - `/v1/responses` - OpenAI-compatible (GPT models)
   - `/v1/messages` - Anthropic-compatible (Claude models)
   - `/v1/chat/completions` - Generic OpenAI-compatible
   - `/v1/models/{model}` - Google-compatible (Gemini models)

**Solution**:

1. Update base URL to `https://opencode.ai/zen/v1`
2. Make API key optional, restrict paid models when no key
3. Fetch models from API endpoint instead of hardcoding
4. Implement endpoint selection based on model type

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-providers/src/providers/zen.rs`

---

### Issue #4: Path Resolution Inconsistent

**Severity**: 🟠 High
**Category**: Path Resolution
**Impact**: Users see wrong config path, confusion about where config is stored

**Description**:
Two different path resolvers exist in the codebase, causing the `rice config` command to report a different path than where configuration is actually stored:

1. **Storage Manager** (`ricecoder-storage/src/manager.rs`):
   - Tries: `~/Documents/.ricecoder/` (primary)
   - Falls back to: `~/.ricecoder/`
   - **Actually creates config at**: `F:\MyWindowsFiles\Documents\.ricecoder`

2. **Config Command** (`ricecoder-cli/src/commands/config.rs`):
   - Only tries: `~/.ricecoder/` (WRONG!)
   - Skips Documents folder entirely
   - **Reports path as**: `C:\Users\mkh\.ricecoder`

**Verification**:

- Ran `rice config` → Shows: `C:\Users\mkh\.ricecoder` ❌
- Actual storage location: `F:\MyWindowsFiles\Documents\.ricecoder` ✅
- Both directories exist on the system

**Solution**:
Remove duplicate path logic from `config.rs` and use `PathResolver::resolve_global_path()` from `ricecoder-storage`.

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-cli/src/commands/config.rs` (lines 30-42)
- `projects/ricecoder/crates/ricecoder-storage/src/manager.rs` (lines 38-57)

---

### 🟡 MEDIUM SEVERITY ISSUES

---

### Issue #5: CLI Routing Requires Subcommand

**Severity**: 🟡 Medium
**Category**: CLI Routing
**Impact**: Poor UX - users must type `rice tui` instead of just `rice`
**Merged Issues**: Original #4, #5

**Description**:
Running `rice` with no arguments or with only global options shows an error instead of launching the TUI:

1. **No Default Command**: `rice` alone shows help and exits with code 1
2. **Global Options Require Subcommand**: `rice -v`, `rice -q`, `rice --dry-run` all fail with "requires a subcommand"

**Root Cause**:

```rust
// ricecoder-cli/src/router.rs (line 16)
#[command(arg_required_else_help = true)]
```

**Solution**:

1. Remove `arg_required_else_help = true`
2. Make `Commands` enum optional
3. Default to TUI when no command provided
4. Apply global options to default command

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-cli/src/router.rs`

---

### Issue #6: Init Command Blocks in Non-Interactive Mode

**Severity**: 🟡 Medium
**Category**: Interactive Mode
**Impact**: Cannot use `rice init` in scripts or CI/CD

**Description**:
The `rice init` command is always interactive and blocks waiting for user input. There is no way to run it non-interactively with command-line arguments.

**Root Cause**:

- No `--non-interactive` flag
- No command-line arguments for wizard options
- No TTY detection for automatic non-interactive mode

**Solution**:

1. Add `--interactive` / `-i` flag (default to non-interactive)
2. Add command-line arguments for all wizard options
3. Auto-detect non-TTY for CI/CD environments

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-cli/src/commands/init.rs`

---

### Issue #7: Provider Registry Not Used by Commands

**Severity**: 🟡 Medium
**Category**: Code Reusability
**Impact**: Duplicated code, inconsistent provider validation
**Merged Issues**: Original #15, #18

**Description**:
Both the chat command and TUI command have their own hardcoded lists of supported providers instead of using the ProviderRegistry:

```rust
// ricecoder-cli/src/commands/chat.rs (lines 28-40)
let supported = ["openai", "anthropic", "local"];

// ricecoder-cli/src/commands/tui.rs (lines 107-119)
let supported_providers = ["openai", "anthropic", "ollama", "google", "zen"];
```

Note: The lists are different! Chat doesn't include "ollama", "google", or "zen".

**Solution**:
Use `ProviderRegistry` from `ricecoder-providers` for all provider validation.

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-cli/src/commands/chat.rs`
- `projects/ricecoder/crates/ricecoder-cli/src/commands/tui.rs`

---

### Issue #8: Config Command Has Unimplemented Features

**Severity**: 🟡 Medium
**Category**: Configuration
**Impact**: Config set/get don't actually persist changes

**Description**:
The config command has TODO comments for key functionality:

```rust
// ricecoder-cli/src/commands/config.rs
// TODO: Load from config file if it exists
// TODO: Validate key format
// TODO: Write to config file
```

**Solution**:
Implement config loading and saving using `ConfigLoader` from `ricecoder-storage`.

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-cli/src/commands/config.rs`

---

### 🟢 LOW SEVERITY ISSUES

---

### Issue #9: Error Handling Uses Unwrap/Panic

**Severity**: 🟢 Low
**Category**: Error Handling
**Impact**: Potential panics in edge cases
**Merged Issues**: Original #20, #21

**Description**:
Several places use `.unwrap()` which could panic:

1. **Memory Optimization** (`memory_optimization.rs`):

   ```rust
   self.strings.lock().unwrap()  // Could panic if mutex poisoned
   ```

2. **Progress Spinner** (`progress.rs`):

   ```rust
   .template("{spinner:.cyan} {msg}").unwrap()  // Could panic if template invalid
   ```

**Solution**:
Handle errors gracefully or use `parking_lot::Mutex` which doesn't poison.

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-cli/src/memory_optimization.rs`
- `projects/ricecoder/crates/ricecoder-cli/src/progress.rs`

---

### Issue #10: No Graceful Shutdown Handling

**Severity**: 🟢 Low
**Category**: TUI
**Impact**: Terminal may be left in bad state on Ctrl+C

**Description**:
The TUI application doesn't have explicit graceful shutdown handling. If the user presses Ctrl+C, the terminal may be left in raw mode.

**Solution**:
Add signal handlers and ensure terminal state is restored on exit.

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-tui/src/app.rs`

---

### Issue #11: Teams Module Incomplete Integration

**Severity**: 🟢 Low
**Category**: Incomplete Feature
**Impact**: Teams features may not work as expected

**Description**:
The teams module has TODO comments indicating incomplete integration:

```rust
// ricecoder-teams/src/rules.rs
// TODO: Integrate with ricecoder-learning versioning system

// ricecoder-teams/src/manager.rs
// TODO: Replace with actual ricecoder-learning implementations
```

**Solution**:
Complete integration or document as known limitation.

**Affected Files**:

- `projects/ricecoder/crates/ricecoder-teams/src/rules.rs`
- `projects/ricecoder/crates/ricecoder-teams/src/manager.rs`

---

## Resolution Priority

Based on severity and dependencies:

**Phase 1: Critical Fixes** (Must fix before release)

1. Issue #1: TUI Event Loop
2. Issue #2: Configuration System

**Phase 2: High Priority Fixes**
3. Issue #3: ZenProvider Implementation
4. Issue #4: Path Resolution

**Phase 3: Medium Priority Fixes**
5. Issue #5: CLI Routing
6. Issue #6: Init Command
7. Issue #7: Provider Registry Usage
8. Issue #8: Config Command Implementation

**Phase 4: Low Priority Fixes** (Can defer)
9. Issue #9: Error Handling
10. Issue #10: Graceful Shutdown
11. Issue #11: Teams Integration

---

## Related Documentation

- **requirements.md** - Refined requirements
- **design.md** - Architecture and design
- **tasks.md** - Implementation tasks
- **OpenCode.ai Zen**: <https://opencode.ai/docs/zen/>
- **OpenCode.ai Config**: <https://opencode.ai/docs/config/>
- **OpenCode.ai Providers**: <https://opencode.ai/docs/providers/>

## Testing Requirements

**CRITICAL**: All testing must follow this process:

1. **Uninstall**: `cargo uninstall ricecoder`
2. **Build**: `cargo install --path projects/ricecoder/crates/ricecoder-cli`
3. **Test**: Run manual and automated tests
4. **Verify**: Check exit codes and behavior
5. **Repeat**: After each phase

---

## Related Documentation

- **requirements.md** - Refined requirements
- **design.md** - Architecture and design
- **tasks.md** - Implementation tasks
- **OpenCode.ai Zen**: [https://opencode.ai/docs/zen/](https://opencode.ai/docs/zen/)
- **OpenCode.ai Config**: [https://opencode.ai/docs/config/](https://opencode.ai/docs/config/)
- **OpenCode.ai Providers**: [https://opencode.ai/docs/providers/](https://opencode.ai/docs/providers/)

---

**Created**: December 10, 2025
**Last Updated**: December 10, 2025
**Status**: 🟡 Issues Documented and Analyzed
