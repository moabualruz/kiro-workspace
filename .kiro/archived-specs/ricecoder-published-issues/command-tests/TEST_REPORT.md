# RiceCoder Command Testing Report

**Date**: December 10, 2025

**Version**: rice 0.1.72

**Purpose**: Comprehensive testing of all `rice` command combinations and options

---

## Test Summary

| Test # | Command | Exit Code | Status | Issue |
|--------|---------|-----------|--------|-------|
| 1 | `rice` (no command) | 1 | ❌ FAIL | Should default to TUI, not show error |
| 2 | `rice --help` | 0 | ✅ PASS | Works correctly |
| 3 | `rice -h` | 0 | ✅ PASS | Works correctly |
| 4 | `rice --version` | 0 | ✅ PASS | Works correctly |
| 5 | `rice -V` | 0 | ✅ PASS | Works correctly |
| 6 | `rice help` | 0 | ✅ PASS | Works correctly |
| 7 | `rice init --help` | 0 | ✅ PASS | Works correctly |
| 8 | `rice gen --help` | 0 | ✅ PASS | Works correctly |
| 9 | `rice chat --help` | 0 | ✅ PASS | Works correctly |
| 10 | `rice refactor --help` | 0 | ✅ PASS | Works correctly |
| 11 | `rice review --help` | 0 | ✅ PASS | Works correctly |
| 12 | `rice config --help` | 0 | ✅ PASS | Works correctly |
| 13 | `rice tui --help` | 0 | ✅ PASS | Works correctly |
| 14 | `rice sessions --help` | 0 | ✅ PASS | Works correctly |
| 15 | `rice lsp --help` | 0 | ✅ PASS | Works correctly |
| 16 | `rice hooks --help` | 0 | ✅ PASS | Works correctly |
| 17 | `rice completions --help` | 0 | ✅ PASS | Works correctly |
| 18 | `rice custom --help` | 0 | ✅ PASS | Works correctly |
| 19 | `rice invalid-command` | 1 | ✅ PASS | Correctly rejects invalid command |
| 20 | `rice -v` (verbose only) | 1 | ❌ FAIL | Requires subcommand, should work with options |
| 21 | `rice -q` (quiet only) | 1 | ❌ FAIL | Requires subcommand, should work with options |
| 22 | `rice --dry-run` (dry-run only) | 1 | ❌ FAIL | Requires subcommand, should work with options |
| 23 | `rice config` (no subcommand) | 0 | ✅ PASS | Defaults to list, works correctly |
| 24 | `rice config list` | 0 | ✅ PASS | Works correctly |

---

## Detailed Test Results

### Test 1: `rice` (no command)

**Command**: `rice`

**Exit Code**: 1 (ERROR)

**Output**:
```
Terminal-first, spec-driven coding assistant

Usage: rice [OPTIONS] <COMMAND>

Commands:
  init         Initialize a new ricecoder project with default configuration
  gen          Generate code from a specification file
  chat         Enter interactive chat mode for free-form coding assistance
  refactor     Refactor existing code using AI assistance
  review       Review code for improvements and best practices
  config       View and manage ricecoder configuration
  completions  Generate shell completion scripts
  custom       Manage and execute custom commands
  tui          Launch the beautiful terminal user interface
  sessions     Manage ricecoder sessions
  lsp          Start the Language Server Protocol server for IDE integration
  hooks        Manage hooks for event-driven automation
  help         Show help, tutorials, and troubleshooting guides

Options:
  -v, --verbose  Enable verbose output
  -q, --quiet    Minimize output
      --dry-run  Preview changes without applying them
  -h, --help     Print help (see more with '--help')
  -V, --version  Print version
```

**Expected**: Should launch TUI interface (Issue #4)

**Actual**: Shows help/usage and exits with error

**Status**: ❌ FAIL

---

### Test 2: `rice --help`

**Command**: `rice --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Full help with detailed descriptions

**Status**: ✅ PASS

---

### Test 3: `rice -h`

**Command**: `rice -h`

**Exit Code**: 0 (SUCCESS)

**Output**: Short help format

**Status**: ✅ PASS

---

### Test 4: `rice --version`

**Command**: `rice --version`

**Exit Code**: 0 (SUCCESS)

**Output**: `rice 0.1.72`

**Status**: ✅ PASS

---

### Test 5: `rice -V`

**Command**: `rice -V`

**Exit Code**: 0 (SUCCESS)

**Output**: `rice 0.1.72`

**Status**: ✅ PASS

---

### Test 6: `rice help`

**Command**: `rice help`

**Exit Code**: 0 (SUCCESS)

**Output**: Comprehensive help with tutorials, resources, and getting started guide

**Status**: ✅ PASS

---

### Test 7: `rice init --help`

**Command**: `rice init --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for init command with arguments and options

**Status**: ✅ PASS

---

### Test 8: `rice gen --help`

**Command**: `rice gen --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for gen command

**Status**: ✅ PASS

---

### Test 9: `rice chat --help`

**Command**: `rice chat --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for chat command with provider and model options

**Status**: ✅ PASS

---

### Test 10: `rice refactor --help`

**Command**: `rice refactor --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for refactor command

**Status**: ✅ PASS

---

### Test 11: `rice review --help`

**Command**: `rice review --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for review command

**Status**: ✅ PASS

---

### Test 12: `rice config --help`

**Command**: `rice config --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for config command with subcommands (list, get, set)

**Status**: ✅ PASS

---

### Test 13: `rice tui --help`

**Command**: `rice tui --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for tui command with theme, vim-mode, provider, and model options

**Status**: ✅ PASS

---

### Test 14: `rice sessions --help`

**Command**: `rice sessions --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for sessions command with multiple subcommands

**Status**: ✅ PASS

---

### Test 15: `rice lsp --help`

**Command**: `rice lsp --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for lsp command with log-level and port options

**Status**: ✅ PASS

---

### Test 16: `rice hooks --help`

**Command**: `rice hooks --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for hooks command with subcommands

**Status**: ✅ PASS

---

### Test 17: `rice completions --help`

**Command**: `rice completions --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for completions command with shell argument

**Status**: ✅ PASS

---

### Test 18: `rice custom --help`

**Command**: `rice custom --help`

**Exit Code**: 0 (SUCCESS)

**Output**: Help for custom command with subcommands

**Status**: ✅ PASS

---

### Test 19: `rice invalid-command`

**Command**: `rice invalid-command`

**Exit Code**: 1 (ERROR)

**Output**:
```
error: unrecognized subcommand 'invalid-command'

Usage: rice [OPTIONS] <COMMAND>

For more information, try '--help'.
```

**Expected**: Should reject invalid command

**Actual**: Correctly rejects with error message

**Status**: ✅ PASS

---

### Test 20: `rice -v` (verbose only)

**Command**: `rice -v`

**Exit Code**: 1 (ERROR)

**Output**:
```
error: 'rice' requires a subcommand but one was not provided
  [subcommands: init, gen, chat, refactor, review, config, completions, custom, tui, sessions, lsp, hooks, help]

Usage: rice [OPTIONS] <COMMAND>

For more information, try '--help'.
```

**Expected**: Should work with verbose flag (or default to TUI with verbose enabled)

**Actual**: Requires subcommand, rejects with error

**Status**: ❌ FAIL - Options should work without explicit subcommand

---

### Test 21: `rice -q` (quiet only)

**Command**: `rice -q`

**Exit Code**: 1 (ERROR)

**Output**:
```
error: 'rice' requires a subcommand but one was not provided
  [subcommands: init, gen, chat, refactor, review, config, completions, custom, tui, sessions, lsp, hooks, help]

Usage: rice [OPTIONS] <COMMAND>

For more information, try '--help'.
```

**Expected**: Should work with quiet flag (or default to TUI with quiet enabled)

**Actual**: Requires subcommand, rejects with error

**Status**: ❌ FAIL - Options should work without explicit subcommand

---

### Test 22: `rice --dry-run` (dry-run only)

**Command**: `rice --dry-run`

**Exit Code**: 1 (ERROR)

**Output**:
```
error: 'rice' requires a subcommand but one was not provided
  [subcommands: init, gen, chat, refactor, review, config, completions, custom, tui, sessions, lsp, hooks, help]

Usage: rice [OPTIONS] <COMMAND>

For more information, try '--help'.
```

**Expected**: Should work with dry-run flag (or default to TUI with dry-run enabled)

**Actual**: Requires subcommand, rejects with error

**Status**: ❌ FAIL - Options should work without explicit subcommand

---

### Test 23: `rice config` (no subcommand)

**Command**: `rice config`

**Exit Code**: 0 (SUCCESS)

**Output**:
```
RiceCoder Configuration

  chat.history = true
  output.colors = auto
  provider.default = openai
  storage.mode = merged

ℹ Config directory: C:\Users\mkh\.ricecoder
```

**Expected**: Should show configuration (defaults to list)

**Actual**: Shows configuration correctly

**Status**: ✅ PASS - Good default behavior

---

### Test 24: `rice config list`

**Command**: `rice config list`

**Exit Code**: 0 (SUCCESS)

**Output**: Same as Test 23

**Status**: ✅ PASS

---

## Issues Found

### Issue #1: No Default Command (CRITICAL)
- **Test**: Test 1
- **Problem**: `rice` with no command shows error instead of launching TUI
- **Expected**: Should default to `rice tui`
- **Actual**: Shows help and exits with error code 1
- **Severity**: Medium (already documented as Issue #4)

### Issue #2: Global Options Don't Work Without Subcommand (NEW)
- **Tests**: Tests 20, 21, 22
- **Problem**: Global options like `-v`, `-q`, `--dry-run` require a subcommand
- **Expected**: Should work with options alone (or default to TUI with options applied)
- **Actual**: Rejects with "requires a subcommand" error
- **Severity**: Medium
- **Impact**: Users cannot use global options without specifying a command

### Issue #3: Config Directory Path Still Wrong (EXISTING)
- **Test**: Test 24
- **Problem**: Config directory shows `C:\Users\mkh\.ricecoder` instead of Documents
- **Expected**: Should show `C:\Users\mkh\Documents\.ricecoder`
- **Actual**: Shows wrong path (already documented as Issue #1)
- **Severity**: High

---

## Summary

**Total Tests**: 24

**Passed**: 20 (83%)

**Failed**: 4 (17%)

**Critical Issues**: 0

**High Issues**: 1 (Issue #1 - Config path)

**Medium Issues**: 2 (Issue #4 - No default command, Issue #5 - Global options)

---

## Recommendations

1. **Fix Issue #4**: Make `tui` the default command when no command is provided
2. **Fix Issue #5**: Allow global options to work without explicit subcommand (or default to TUI)
3. **Fix Issue #1**: Use `PathResolver` from storage crate in config command
4. **Consider**: Making `config` default to `list` is good UX - consider applying same pattern to other commands with subcommands

---

## Next Steps

1. Create specs for fixing these issues
2. Implement fixes
3. Re-run tests to verify fixes
4. Update documentation

