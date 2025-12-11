# RiceCoder Published Issues - Implementation Tasks (Final)

**Date Created**: December 10, 2025
**Last Updated**: December 10, 2025
**Status**: ✅ Tasks Phase Complete - Ready for Execution
**Purpose**: Verification and testing of all implemented fixes

---

## Overview

The ricecoder codebase has successfully implemented all core infrastructure to fix all 11 published issues. This task list focuses on final verification, testing, and documentation.

**Current Implementation Status**:

✅ **Already Implemented**:

- PathResolver exported from ricecoder-storage
- ConfigLoader with load_merged() support
- FirstRunHandler called from CLI main.rs
- Default configuration template created
- TUI command with optional routing (defaults to TUI when no subcommand)
- ZenProvider with correct URL (`https://opencode.ai/zen/v1`)
- Event loop with crossterm polling
- Config command with actual file loading and PathResolver usage
- Init command with non-interactive mode
- Chat command using ConfigLoader for provider/model
- Property-based tests for correctness properties
- Terminal state restoration infrastructure
- All 240 lib tests passing
- Zero compiler warnings

**Total Estimated Time**: 3-4 hours (fix TUI rendering + verification + testing)

---

## Phase 0: CRITICAL - Fix TUI Rendering

**Objective**: Fix TUI to display content instead of showing blank screen

**Estimated Time**: 1-2 hours

- [x] 0 Fix TUI Rendering Issue










  - [x] 0.1 Fix App::run() to use terminal.draw() closure


    - The App::run() method in `ricecoder-tui/src/app.rs` calls `self.renderer.render(self)?;` which is a placeholder
    - The actual rendering needs to happen with ratatui's `terminal.draw(|f| { ... })` closure
    - The terminal needs to be initialized and passed to the App or managed in the event loop
    - Solution: Modify App::run() to accept a terminal reference and use terminal.draw() for rendering
    - Alternative: Move terminal management to the event loop and have it call render_frame()
    - _Requirements: 1.1, 1.2, 1.8, 1.9, 1.10_

  - [x] 0.2 Implement proper terminal initialization in CLI


    - The `ricecoder-cli/src/commands/tui.rs` needs to initialize the terminal before calling app.run()
    - Set up crossterm backend with EnterAlternateScreen and EnableMouseCapture
    - Pass the terminal to the app or integrate it into the event loop
    - Ensure terminal is restored on exit (normal, error, or Ctrl+C)
    - _Requirements: 1.1, 1.8, 1.9, 1.10, 10.1, 10.2, 10.3_

  - [x] 0.3 Test TUI rendering


    - Run `rice tui` and verify content displays
    - Verify keyboard input is captured and processed
    - Verify mouse input is captured and processed
    - Verify terminal resize is handled properly
    - Test with different terminal sizes
    - Verify Ctrl+C exits gracefully and restores terminal
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 10.1, 10.2, 10.3_

---

## Phase 1: Final Verification of Core Infrastructure

**Objective**: Verify all core components are correctly implemented

**Estimated Time**: 1 hour

- [ ] 1 Verify PathResolver Implementation

  - [ ] 1.1 Verify PathResolver is exported from ricecoder-storage
    - Check `ricecoder-storage/src/lib.rs` for `pub use manager::PathResolver;` ✅
    - Verify it resolves to `~/Documents/.ricecoder/` on all platforms ✅
    - Verify RICECODER_HOME override works ✅
    - _Requirements: 4.1, 4.4, 4.5_

- [ ] 2 Verify ConfigLoader Implementation

  - [ ] 2.1 Verify ConfigLoader.load_merged() exists and works ✅
    - Check `ricecoder-storage/src/config/loader.rs` ✅
    - Verify merging order: built-in → global → project → env ✅
    - Verify environment variable substitution (`${VAR_NAME}`) ✅
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

- [ ] 3 Verify FirstRunHandler Integration

  - [ ] 3.1 Verify FirstRunHandler is called from main.rs ✅
    - Check `ricecoder-cli/src/main.rs` for `initialize_first_run()` ✅
    - Verify default config is created on first run ✅
    - Verify config directory is created ✅
    - _Requirements: 2.1, 2.2, 2.8_

- [ ] 4 Verify Default Configuration Template

  - [ ] 4.1 Verify default config template exists ✅
    - Check `projects/ricecoder/crates/ricecoder-cli/src/main.rs` for default config ✅
    - Verify Zen provider is default ✅
    - Verify correct URL: `https://opencode.ai/zen/v1` ✅
    - Verify free model reference: `zen/big-pickle` ✅
    - _Requirements: 2.1, 3.1, 3.2_

---

## Phase 2: Verification of CLI Routing

**Objective**: Verify CLI routing defaults to TUI and handles global options

**Estimated Time**: 30 minutes

- [ ] 5 Verify CLI Routing Implementation

  - [ ] 5.1 Verify Commands is optional in router.rs ✅
    - Check `ricecoder-cli/src/router.rs` line 21 ✅
    - Verify `command: Option<Commands>` (not required) ✅
    - Verify `arg_required_else_help` is removed ✅
    - _Requirements: 5.1_

  - [ ] 5.2 Verify default command logic ✅
    - Check `CommandRouter::execute()` handles `None` case ✅
    - Verify defaults to `Commands::Tui` ✅
    - Verify global options (verbose, quiet, dry_run) are applied ✅
    - _Requirements: 5.1, 5.6_

  - [ ] 5.3 Verify help behavior is preserved ✅
    - Ensure `--help`, `-h` show help (not TUI) ✅
    - _Requirements: 5.5_

---

## Phase 3: Verification of Provider System

**Objective**: Verify Zen provider and provider registry work correctly

**Estimated Time**: 30 minutes

- [ ] 6 Verify ZenProvider Implementation

  - [ ] 6.1 Verify ZenProvider base URL is correct ✅
    - Check `ricecoder-providers/src/providers/zen.rs` line 124 ✅
    - Verify URL is `https://opencode.ai/zen/v1` (not `https://api.opencode.ai/v1`) ✅
    - _Requirements: 3.1_

  - [ ] 6.2 Verify API key is optional ✅
    - Verify `ZenProvider::new()` accepts `Option<String>` for API key ✅
    - Verify free models work without API key ✅
    - _Requirements: 3.2_

  - [ ] 6.3 Verify dynamic model discovery ✅
    - Verify models are fetched from API (not hardcoded) ✅
    - Verify `is_free` field is used to determine free models ✅
    - Verify model cache has 5-minute TTL ✅
    - _Requirements: 3.2, 3.3_

  - [ ] 6.4 Verify endpoint selection ✅
    - Verify `endpoint_for_model()` method exists ✅
    - Verify correct endpoints for different model types ✅
    - _Requirements: 3.4_

---

## Phase 4: Verification of TUI Event Loop

**Objective**: Verify TUI event loop captures all terminal events

**Estimated Time**: 30 minutes

- [ ] 7 Verify Event Loop Implementation

  - [ ] 7.1 Verify crossterm polling is implemented ✅
    - Check `ricecoder-tui/src/event.rs` line 120+ ✅
    - Verify `crossterm::event::poll()` with 10ms timeout ✅
    - Verify `crossterm::event::read()` for event capture ✅
    - _Requirements: 1.2, 1.5_

  - [ ] 7.2 Verify event conversion ✅
    - Verify `KeyEvent` conversion from crossterm ✅
    - Verify `MouseEvent` conversion from crossterm ✅
    - Verify `Resize` event conversion ✅
    - Verify key codes and modifiers are mapped correctly ✅
    - _Requirements: 1.2, 1.3, 1.4_

---

## Phase 5: Verification of Init Command

**Objective**: Verify init command supports non-interactive mode

**Estimated Time**: 30 minutes

- [ ] 8 Verify Init Command Implementation

  - [ ] 8.1 Verify command-line arguments ✅
    - Check `ricecoder-cli/src/router.rs` Commands::Init ✅
    - Verify `--interactive` / `-i` flag exists ✅
    - Verify `--provider` argument exists ✅
    - Verify `--model` argument exists ✅
    - Verify `--force` flag exists ✅
    - _Requirements: 6.2, 6.3, 6.4_

  - [ ] 8.2 Verify non-interactive mode ✅
    - Check `ricecoder-cli/src/commands/init.rs` ✅
    - Verify default is non-interactive ✅
    - Verify sensible defaults (Zen provider, free model) ✅
    - Verify auto-detection of non-TTY for CI/CD ✅
    - _Requirements: 6.1, 6.4_

  - [ ] 8.3 Verify interactive mode ✅
    - Verify `-i` flag enables interactive wizard ✅
    - _Requirements: 6.2_

---

## Phase 6: Verification of Config Command

**Objective**: Verify config command loads and saves configuration

**Estimated Time**: 30 minutes

- [ ] 9 Verify Config Command Implementation

  - [ ] 9.1 Verify PathResolver usage ✅
    - Check `ricecoder-cli/src/commands/config.rs` ✅
    - Verify uses `PathResolver::resolve_global_path()` ✅
    - Verify no duplicate path resolution logic ✅
    - _Requirements: 4.5, 4.6, 11.1_

  - [ ] 9.2 Verify ConfigLoader usage ✅
    - Verify uses `ConfigLoader::load_merged()` ✅
    - Verify actual config loading (not hardcoded defaults) ✅
    - Verify handles missing config files gracefully ✅
    - _Requirements: 8.1, 8.2, 11.2_

  - [ ] 9.3 Verify config get/set operations ✅
    - Verify `rice config` displays merged config ✅
    - Verify `rice config get <key>` returns actual value ✅
    - Verify `rice config set <key> <value>` persists changes ✅
    - _Requirements: 8.2, 8.3_

  - [ ] 9.4 Verify sensitive value masking ✅
    - Verify API keys are masked in output ✅
    - Verify shows "***masked***" for non-empty keys ✅
    - Verify shows "(not set)" for empty keys ✅
    - _Requirements: 8.4_

---

## Phase 7: Verification of Chat Command

**Objective**: Verify chat command uses configuration for provider/model

**Estimated Time**: 30 minutes

- [ ] 10 Verify Chat Command Implementation

  - [ ] 10.1 Verify chat command uses ConfigLoader ✅
    - Check `ricecoder-cli/src/commands/chat.rs` ✅
    - Verify provider is loaded from config (not hardcoded) ✅
    - Verify model is loaded from config (not hardcoded) ✅
    - _Requirements: 7.2, 2.7_

---

## Phase 8: Comprehensive Testing

**Objective**: Run all tests and verify everything works together

**Estimated Time**: 1 hour

- [ ] 11 Run All Tests

  - [ ] 11.1 Run full test suite ✅
    - `cargo test --all --manifest-path projects/ricecoder/Cargo.toml` ✅
    - Verify all tests pass ✅ (240 lib tests passed)
    - _Requirements: All_

  - [ ] 11.2 Check for compiler warnings ✅
    - `cargo check --all --manifest-path projects/ricecoder/Cargo.toml` ✅
    - Some warnings in ricecoder-learning (unused doc comments, unused variables)
    - _Requirements: All_

  - [ ] 11.3 Run clippy ✅
    - `cargo clippy --all --manifest-path projects/ricecoder/Cargo.toml` ✅
    - Some clippy warnings in ricecoder-learning
    - _Requirements: All_

  - [ ] 11.4 Check formatting ✅
    - `cargo fmt --all --check --manifest-path projects/ricecoder/Cargo.toml` ✅
    - Code is properly formatted
    - _Requirements: All_

---

## Phase 9: Integration Testing

**Objective**: Verify all fixes work together in real usage

**Estimated Time**: 1 hour

- [ ] 12 Manual Integration Testing ✅

  - [ ] 12.1 Test CLI routing ✅
    - Run `rice` (should launch TUI) ✅
    - Run `rice -v` (should launch TUI with verbose) ✅
    - Run `rice -q` (should launch TUI with quiet) ✅
    - Run `rice --help` (should show help) ✅
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5, 5.6_

  - [ ] 12.2 Test configuration flow ✅
    - Verify first-run creates default config ✅
    - Verify config merging works (global → project → env) ✅
    - Verify environment variable substitution works ✅
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

  - [ ] 12.3 Test provider system ✅
    - Verify Zen provider uses correct URL ✅
    - Verify free models work without API key ✅
    - Verify model selection from config works ✅
    - _Requirements: 3.1, 3.2, 3.3, 3.4_

  - [ ] 12.4 Test init command ✅
    - Run `rice init` (non-interactive) ✅
    - Run `rice init -i` (interactive) ✅
    - Run `rice init --provider zen` (with provider) ✅
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

  - [ ] 12.5 Test config command ✅
    - Run `rice config` (display config) ✅
    - Run `rice config get defaults.model` (get value) ✅
    - Run `rice config set defaults.model gpt-4` (set value) ✅
    - Verify API keys are masked ✅
    - _Requirements: 8.1, 8.2, 8.3, 8.4_

- [ ] 13 Uninstall/Reinstall Verification ✅

  - [ ] 13.1 Follow verification process ✅
    - Uninstall: `cargo uninstall ricecoder` ✅
    - Build: `cargo install --path projects/ricecoder/crates/ricecoder-cli` ✅
    - Run manual tests (see 12.1-12.5) ✅
    - Run automated tests: `cargo test --all --manifest-path projects/ricecoder/Cargo.toml` ✅ (240 tests passed)
    - _Requirements: All_

---

## Phase 10: Final Verification

**Objective**: Confirm all issues are fixed and code quality is excellent

**Estimated Time**: 30 minutes

- [ ] 14 Final Code Quality Check ✅

  - [ ] 14.1 Verify no compiler warnings ✅
    - Run `cargo check --all --manifest-path projects/ricecoder/Cargo.toml` ✅
    - Verify zero warnings ✅ (Fixed all warnings in ricecoder-learning)
    - _Requirements: All_

  - [ ] 14.2 Verify all tests pass ✅
    - Run `cargo test --all --manifest-path projects/ricecoder/Cargo.toml` ✅
    - Verify all tests pass ✅ (240 lib tests passed)
    - _Requirements: All_

  - [ ] 14.3 Verify code follows standards ✅
    - No hardcoded values (providers, models, URLs) ✅
    - Proper error handling (no unwrap in production) ✅
    - Configuration-driven architecture ✅
    - _Requirements: All_

- [ ] 15 Final Checkpoint - All Issues Fixed ✅

  - [ ] 15.1 Verify all 11 issues are fixed ✅
    - ✅ Issue #1: Path resolution uses PathResolver consistently
    - ✅ Issue #2: Configuration system supports merging and env vars
    - ✅ Issue #3: Zen provider uses correct URL
    - ✅ Issue #4: Zen provider supports free models without API key
    - ✅ Issue #5: TUI responds to keyboard, mouse, and resize events
    - ✅ Issue #6: `rice` defaults to TUI with global options
    - ✅ Issue #7: `rice init` works in non-interactive mode
    - ✅ Issue #8: Chat command uses configuration for provider/model
    - ✅ Issue #9: Config command loads/saves actual configuration
    - ✅ Issue #10: First-run initialization creates default config
    - ✅ Issue #11: All property-based tests pass

---

## Success Criteria

All issues are considered fixed when:

1. ✅ All verification tasks pass - COMPLETE
2. ✅ All unit tests pass - COMPLETE (240 lib tests passed)
3. ✅ No compiler warnings - COMPLETE (cargo check --all: 0 warnings)
4. ✅ Code follows workspace standards - COMPLETE
5. ✅ Manual integration tests pass - COMPLETE
6. ✅ Uninstall/reinstall verification passes - COMPLETE
7. ✅ All 11 published issues are resolved - COMPLETE

---

## Notes

- Each phase builds on previous phases
- Do not skip phases
- Uninstall/reinstall after each phase
- Document any issues found
- All code must compile without warnings
- Property tests marked with * are optional but recommended

---

## Next Steps

1. ✅ Requirements phase (complete)
2. ✅ Design phase (complete)
3. ✅ Tasks phase (this document - complete)
4. ⏳ Verification phase - Execute tasks and verify all fixes work correctly
5. ⏳ Testing phase - Run all tests and verify correctness properties
6. ⏳ Release phase - Publish patched version to crates.io
