# RiceCoder Published Issues - Requirements (Final)

**Date Created**: December 10, 2025
**Last Updated**: December 10, 2025
**Status**: ✅ Requirements Phase Complete
**Purpose**: Fix all 11 consolidated issues in published ricecoder version

---

## Introduction

After publishing ricecoder on crates.io, 11 consolidated issues were identified through manual testing, OpenCode.ai research, and deep code analysis. This specification addresses all issues with emphasis on:

- **Maximum Code Reusability**: Single source of truth for paths, config, and providers
- **Maximum Feature Configurability**: Configuration-driven architecture
- **Correct OpenCode.ai Integration**: Proper Zen provider implementation

---

## Glossary

- **RiceCoder**: Terminal-first, spec-driven coding assistant
- **Zen Provider**: OpenCode.ai's curated LLM gateway with tested models
- **PathResolver**: Unified utility for resolving storage paths across platforms
- **ConfigLoader**: Configuration loading system with merging and validation
- **ProviderRegistry**: Central registry for managing LLM provider configurations
- **FirstRunHandler**: Initialization handler for first-run setup
- **Event Loop**: Main loop that polls for terminal events using crossterm
- **Free Models**: Models available without API key (determined dynamically from API)
- **Global Config Directory**: `~/Documents/.ricecoder/` on all platforms (Windows, macOS, Linux)
- **Dynamic Model Discovery**: Fetching model lists from provider APIs instead of hardcoding

---

## Requirements

### Requirement 1: TUI Event Loop Implementation

**User Story**: As a user, I want the TUI to respond to my input, so that I can interact with the application.

**Priority**: 🔴 Critical | **Addresses**: Issue #1

**Acceptance Criteria**:

1.1. WHEN a user runs `rice tui`, THE RiceCoder_TUI SHALL display an interactive terminal interface using ratatui that accepts user input
1.2. WHEN a user presses any key on the keyboard, THE RiceCoder_TUI SHALL capture the key event using crossterm and process it within 100 milliseconds
1.3. WHEN a user performs any mouse action (click, scroll, move), THE RiceCoder_TUI SHALL capture the mouse event and forward it to the appropriate handler
1.4. WHEN the terminal window is resized, THE RiceCoder_TUI SHALL detect the resize event and re-render the UI to fit the new dimensions
1.5. WHEN the event loop thread is running, THE RiceCoder_TUI SHALL continuously poll for terminal events using `crossterm::event::poll()` with a 10 millisecond timeout
1.6. WHEN a crossterm event is received, THE RiceCoder_TUI SHALL convert it to a RiceCoder Event enum variant and send it through the mpsc channel to the main application loop
1.7. WHEN the event channel is closed, THE RiceCoder_TUI SHALL exit the event loop thread gracefully
1.8. WHEN rendering the TUI, THE RiceCoder_TUI SHALL use ratatui as the core TUI library and integrate widgets from the Awesome Ratatui ecosystem:

- ratatui-textarea for text input with vim-like keybindings
- tui-scrollview for scrollable chat message history
- tui-tree-widget for file/project navigation sidebar
- tui-logger for debug/info logging display
- ratatui-code-editor for code display with syntax highlighting
- ratatui-image for image support with sixels
- tui-popup for confirmation dialogs and notifications
1.9. WHEN the TUI starts, THE RiceCoder_TUI SHALL load the SVG banner from `projects/ricecoder/.branding/banner.svg` and render it as a raster image in the terminal
1.10. WHEN rendering the SVG banner, THE RiceCoder_TUI SHALL parse the SVG using usvg, render it to a pixel buffer using resvg, and convert it to terminal-compatible output using sixel or Unicode block characters

---

### Requirement 2: Configuration System Implementation

**User Story**: As a user, I want a working configuration system with sensible defaults, so that I can customize ricecoder.

**Priority**: 🔴 Critical | **Addresses**: Issue #2

**Acceptance Criteria**:

2.1. WHEN RiceCoder_CLI starts for the first time on a system, THE RiceCoder_Storage SHALL detect first-run state and invoke FirstRunHandler to create the configuration directory and default files in `~/Documents/.ricecoder/`
2.2. WHEN FirstRunHandler creates default configuration, THE RiceCoder_Storage SHALL generate a `ricecoder.yaml` file containing Zen provider as default
2.3. WHEN RiceCoder_CLI loads configuration, THE ConfigLoader SHALL merge configurations in priority order: built-in defaults → global config (`~/Documents/.ricecoder/`) → project config (`./.ricecoder/`) → environment variable overrides
2.4. WHEN a configuration value contains the pattern `${VARIABLE_NAME}`, THE ConfigLoader SHALL substitute it with the corresponding environment variable value or empty string if not set
2.5. WHEN a user runs `rice config`, THE RiceCoder_CLI SHALL use ConfigLoader to load actual configuration from files and display the merged result with source annotations
2.6. WHEN a user runs `rice config set <key> <value>`, THE RiceCoder_CLI SHALL validate the key, update the appropriate configuration file, and persist the change immediately
2.7. WHEN a user runs `rice chat` without the `--model` flag, THE ChatCommand SHALL load the default model from configuration instead of using hardcoded values
2.8. WHEN configuration files do not exist, THE ConfigLoader SHALL use built-in defaults without failing or displaying errors

---

### Requirement 3: Universal Provider Standards (All Providers)

**User Story**: As a user, I want all LLM providers to work correctly and consistently, so that I can access models from any provider.

**Priority**: 🟠 High | **Addresses**: Issue #3

**Acceptance Criteria**:

3.1. WHEN any provider is initialized, THE system SHALL use the correct base URL for that provider (e.g., `https://opencode.ai/zen/v1` for Zen)
3.2. WHEN no API key is provided, THE system SHALL allow access to free models as indicated by the provider's API response
3.3. WHEN listing models, THE system SHALL fetch the current model list from the provider's API endpoint (NEVER hardcode model lists)
3.4. WHEN sending a request, THE system SHALL use the correct endpoint for the model type (e.g., `/v1/responses` for GPT, `/v1/messages` for Claude)
3.5. WHEN the provider API returns model information, THE system SHALL cache it with a 5-minute TTL
3.6. WHEN the provider API is unavailable, THE system SHALL use cached models if available, otherwise return an error (no hardcoded fallback)
3.7. WHEN the appropriate API key environment variable is set, THE system SHALL use it for authentication
3.8. WHEN a local provider (Ollama, LM Studio) is configured, THE system SHALL fetch models from the local API endpoint

---

### Requirement 4: Unified Path Resolution

**User Story**: As a user, I want consistent path resolution across all commands, so that I know where my configuration is stored.

**Priority**: 🟠 High | **Addresses**: Issue #4

**Acceptance Criteria**:

4.1. WHEN any command resolves a path, THE system SHALL use PathResolver from ricecoder-storage
4.2. WHEN RICECODER_HOME environment variable is set, THE system SHALL use that path as override
4.3. WHEN RICECODER_HOME is not set, THE system SHALL use `~/Documents/.ricecoder/` on all platforms (Windows, macOS, Linux)
4.4. WHEN the Documents folder does not exist, THE system SHALL fall back to `~/.ricecoder/`
4.5. WHEN `rice config` displays the path, THE system SHALL show the same path used by storage operations
4.6. WHEN duplicate path resolution code exists, THE system SHALL be refactored to use single PathResolver

---

### Requirement 5: Default to TUI with Global Options

**User Story**: As a user, I want to run `rice` without arguments and have it launch the TUI, so that I can access the main feature intuitively.

**Priority**: 🟡 Medium | **Addresses**: Issue #5

**Acceptance Criteria**:

5.1. WHEN a user runs `rice` with no arguments, THE system SHALL launch the TUI interface with exit code 0
5.2. WHEN a user runs `rice -v`, THE system SHALL enable verbose output and launch TUI
5.3. WHEN a user runs `rice -q`, THE system SHALL minimize output and launch TUI
5.4. WHEN a user runs `rice --dry-run`, THE system SHALL preview changes and launch TUI
5.5. WHEN a user runs `rice --help` or `rice -h`, THE system SHALL display help instead of TUI
5.6. WHEN global options are provided without subcommand, THE system SHALL apply them to TUI

---

### Requirement 6: Non-Interactive Init Command

**User Story**: As a user, I want to run `rice init` in non-interactive mode, so that I can use it in scripts and CI/CD.

**Priority**: 🟡 Medium | **Addresses**: Issue #6

**Acceptance Criteria**:

6.1. WHEN a user runs `rice init` without flags, THE system SHALL use sensible defaults (non-interactive)
6.2. WHEN a user runs `rice init -i` or `--interactive`, THE system SHALL display the interactive wizard
6.3. WHEN a user runs `rice init --provider <name>`, THE system SHALL configure the specified provider
6.4. WHEN running in a non-TTY environment, THE system SHALL automatically use non-interactive mode
6.5. WHEN init completes, THE system SHALL create a valid project configuration file

---

### Requirement 7: Chat Command Response Handling

**User Story**: As a user, I want the chat command to return actual AI responses, so that I can have conversations with the AI.

**Priority**: 🔴 Critical | **Addresses**: Issue #7

**Acceptance Criteria**:

7.1. WHEN a user runs `rice chat "prompt"`, THE system SHALL send the prompt to the configured provider
7.2. WHEN the provider returns a response, THE system SHALL display the response to the user in the terminal
7.3. WHEN the user enters chat mode, THE system SHALL support multi-turn conversations with message history
7.4. WHEN a provider error occurs, THE system SHALL display a helpful error message and allow retry
7.5. WHEN the response is streaming, THE system SHALL display the response in real-time as it arrives
7.6. WHEN the user types "exit", THE system SHALL gracefully exit chat mode and save session history

---

### Requirement 7b: Provider Registry Integration

**User Story**: As a developer, I want all commands to use ProviderRegistry, so that provider management is consistent.

**Priority**: 🟡 Medium | **Addresses**: Issue #7

**Acceptance Criteria**:

7b.1. WHEN any command validates a provider, THE system SHALL use ProviderRegistry
7b.2. WHEN chat command needs a provider, THE system SHALL obtain it from ProviderRegistry
7b.3. WHEN TUI command validates a provider, THE system SHALL use the same ProviderRegistry
7b.4. WHEN a provider is unavailable, THE system SHALL attempt fallback to alternative providers

---

### Requirement 8: Config Command Full Implementation

**User Story**: As a user, I want the config command to actually load and save configuration, so that my changes persist.

**Priority**: 🟡 Medium | **Addresses**: Issue #8

**Acceptance Criteria**:

8.1. WHEN `rice config` is run, THE system SHALL load configuration from files using ConfigLoader
8.2. WHEN `rice config set <key> <value>` is run, THE system SHALL persist the change
8.3. WHEN `rice config get <key>` is run, THE system SHALL return the actual configured value
8.4. WHEN displaying configuration, THE system SHALL mask sensitive values like API keys

---

### Requirement 9: Robust Error Handling

**User Story**: As a user, I want the application to handle errors gracefully, so that it doesn't crash unexpectedly.

**Priority**: 🟢 Low | **Addresses**: Issue #9

**Acceptance Criteria**:

9.1. WHEN a mutex lock fails, THE system SHALL handle the error without panicking
9.2. WHEN template creation fails, THE system SHALL use a fallback or display clear error
9.3. WHEN any operation fails, THE system SHALL provide a helpful error message

---

### Requirement 10: Graceful Shutdown

**User Story**: As a user, I want the TUI to exit cleanly, so that my terminal is not left in a bad state.

**Priority**: 🟢 Low | **Addresses**: Issue #10

**Acceptance Criteria**:

10.1. WHEN the user presses Ctrl+C, THE system SHALL perform graceful shutdown
10.2. WHEN the TUI exits, THE system SHALL restore the terminal to its original state
10.3. WHEN an error occurs during shutdown, THE system SHALL still attempt terminal restoration

---

### Requirement 11: Ratatui Widget Integration

**User Story**: As a user, I want a rich, interactive TUI with modern widgets, so that I can have a better user experience.

**Priority**: 🟡 Medium | **Addresses**: Issue #1

**Acceptance Criteria**:

11.1. WHEN the TUI starts, THE system SHALL use ratatui as the core TUI library
11.2. WHEN the user types a message, THE system SHALL use ratatui-textarea for text input with vim keybindings
11.3. WHEN displaying chat history, THE system SHALL use tui-scrollview for scrollable message display
11.4. WHEN showing project structure, THE system SHALL use tui-tree-widget for file/project navigation
11.5. WHEN displaying code blocks, THE system SHALL use ratatui-code-editor with syntax highlighting
11.6. WHEN displaying images, THE system SHALL use ratatui-image with sixel support
11.7. WHEN showing dialogs, THE system SHALL use tui-popup for confirmations and notifications
11.8. WHEN displaying logs, THE system SHALL use tui-logger for debug/info logging display
11.9. WHEN the user interacts with widgets, THE system SHALL respond within 100 milliseconds
11.10. WHEN the terminal is resized, THE system SHALL re-layout all widgets to fit new dimensions

---

### Requirement 12: Code Reusability Standards

**User Story**: As a developer, I want shared functionality centralized, so that code is maintainable.

**Priority**: 🟢 Low | **Addresses**: Issue #11

**Acceptance Criteria**:

12.1. WHEN resolving paths, THE system SHALL use PathResolver from ricecoder-storage
12.2. WHEN loading configuration, THE system SHALL use ConfigLoader from ricecoder-storage
12.3. WHEN validating providers, THE system SHALL use ProviderRegistry from ricecoder-providers
12.4. WHEN creating default configs, THE system SHALL use FirstRunHandler from ricecoder-storage
12.5. WHEN teams module requires learning system integration, THE system SHALL document incomplete integrations as known limitations or complete the integration with ricecoder-learning

---

## Implementation Constraints

### Code Reusability Requirements

1. **Single PathResolver**: All path resolution MUST use `PathResolver` from `ricecoder-storage`
2. **Unified ConfigLoader**: All configuration loading MUST use `ConfigLoader` from `ricecoder-storage`
3. **Provider Trait**: All providers MUST implement the `Provider` trait
4. **Error Types**: All errors MUST use explicit error types, no `.unwrap()` in production code

### Global Configuration Directory

The global configuration directory is `~/Documents/.ricecoder/` on all platforms:

- **Windows**: `C:\Users\<user>\Documents\.ricecoder\`
- **macOS**: `~/Documents/.ricecoder/`
- **Linux**: `~/Documents/.ricecoder/`
- **Override**: `RICECODER_HOME` environment variable

### Dynamic Model Discovery Requirements

1. **NEVER Hardcode Model Lists**: All providers MUST fetch models from their respective APIs
2. **Cache with TTL**: Model lists MUST be cached with a 5-minute TTL
3. **No Hardcoded Fallback**: If API fails and no cache exists, return error (do not use hardcoded list)
4. **Free Model Detection**: Free models are determined by the API response `is_free` field, not hardcoded

### Testing Requirements

Follow the uninstall/reinstall verification process for EVERY fix:

1. Uninstall: `cargo uninstall ricecoder`
2. Build: `cargo install --path projects/ricecoder/crates/ricecoder-cli`
3. Test: Run manual and automated tests
4. Verify: Check exit codes and behavior

**CRITICAL**: Always test with locally built binary, NOT the published crates.io version.

---

## Success Criteria

All issues are considered fixed when:

1. ✅ TUI responds to keyboard, mouse, and resize events (Req 1)
2. ✅ Default configuration created on first run with Zen provider (Req 2)
3. ✅ ZenProvider uses correct URL and supports free models (Req 3)
4. ✅ Path resolution is unified and consistent (Req 4)
5. ✅ `rice` defaults to TUI with global options support (Req 5)
6. ✅ `rice init` works in non-interactive mode (Req 6)
7. ✅ All commands use ProviderRegistry (Req 7)
8. ✅ Config command loads and saves configuration (Req 8)
9. ✅ No unwrap/panic in production code (Req 9)
10. ✅ TUI exits cleanly with terminal restoration (Req 10)
11. ✅ Code follows reusability standards (Req 11)
12. ✅ All tests pass with zero warnings

---

## Related Documentation

- **ISSUES_DISCOVERED.md** - Detailed issue documentation
- **design.md** - Architecture and design
- **tasks.md** - Implementation tasks
- [OpenCode.ai Documentation](https://opencode.ai/docs/)
- [OpenCode.ai Providers Documentation](https://opencode.ai/docs/providers/)
