# RiceCoder Issues - Code Analysis

**Date**: December 10, 2025

**Purpose**: Analyze root causes and affected code areas for all discovered issues

---

## Issue #1: Config Directory Path Mismatch

### Root Cause
Two different path resolvers in the codebase:

1. **Correct**: `ricecoder-storage/src/manager.rs` - Uses `PathResolver::resolve_global_path()`
   - Tries: `~/Documents/.ricecoder/` (primary)
   - Falls back to: `~/.ricecoder/`

2. **Wrong**: `ricecoder-cli/src/commands/config.rs` - Duplicates path resolution
   - Only tries: `~/.ricecoder/` (WRONG!)
   - Skips Documents folder entirely

### Affected Files
- `projects/ricecoder/crates/ricecoder-cli/src/commands/config.rs` (lines 30-42)
- `projects/ricecoder/crates/ricecoder-storage/src/manager.rs` (lines 38-57)

### Fix Strategy
- Import `PathResolver` from `ricecoder-storage` crate
- Replace duplicate logic with call to `PathResolver::resolve_global_path()`
- Ensure consistency across all commands

### Code Location
```rust
// WRONG (current):
fn get_config_dir() -> CliResult<PathBuf> {
    if let Ok(path) = std::env::var("RICECODER_HOME") {
        return Ok(PathBuf::from(path));
    }
    if let Some(home) = dirs::home_dir() {
        return Ok(home.join(".ricecoder"));
    }
    Err(CliError::Config("Could not determine configuration directory".to_string()))
}

// CORRECT (should be):
fn get_config_dir() -> CliResult<PathBuf> {
    PathResolver::resolve_global_path()
        .map_err(|e| CliError::Config(e.to_string()))
}
```

---

## Issue #2: No Default Configuration Files and Hardcoded Model

### Root Cause 1: Hardcoded Model
- **File**: `ricecoder-cli/src/commands/chat.rs` (line 47)
- **Code**: `self.model.as_deref().unwrap_or("gpt-4").to_string()`
- **Problem**: Model is hardcoded instead of loading from config

### Root Cause 2: No Default Config Creation
- **File**: `ricecoder-storage/src/first_run.rs` (exists but not used)
- **Problem**: First-run detection exists but is never called
- **Missing**: No code creates default config files on installation
- **Missing**: No initialization logic in CLI main.rs

### Root Cause 3: Config Loading Not Implemented
- **File**: `ricecoder-cli/src/commands/config.rs` (lines 54-60)
- **Code**: Has TODO comments: "// TODO: Load from config file if it exists"
- **Problem**: Config loading is not implemented

### Affected Files
- `projects/ricecoder/crates/ricecoder-cli/src/commands/chat.rs` (line 47)
- `projects/ricecoder/crates/ricecoder-cli/src/commands/config.rs` (lines 54-60)
- `projects/ricecoder/crates/ricecoder-storage/src/first_run.rs` (not used)
- `projects/ricecoder/crates/ricecoder-cli/src/main.rs` (no initialization)

### Fix Strategy
1. Implement first-run initialization to create default config files
2. Implement config file loading
3. Replace hardcoded "gpt-4" with config-based default
4. Create default config templates with sensible defaults

### Code Locations
```rust
// WRONG (current):
fn get_model(&self) -> String {
    self.model.as_deref().unwrap_or("gpt-4").to_string()
}

// CORRECT (should be):
fn get_model(&self) -> String {
    self.model.as_deref()
        .or_else(|| self.load_default_model_from_config())
        .unwrap_or("gpt-3.5-turbo")
        .to_string()
}
```

---

## Issue #3: TUI Command Gets Stuck - No Input Handling

### Root Cause
Event loop not polling terminal events with crossterm

### Affected Files
- `projects/ricecoder/crates/ricecoder-tui/src/event.rs` (line 119)
- `projects/ricecoder/crates/ricecoder-tui/src/app.rs` (lines 188-204)

### Problem Code
```rust
// WRONG (current):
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

### Fix Strategy
1. Implement crossterm event polling
2. Capture keyboard and mouse events
3. Send events through the channel
4. Handle terminal resize events

---

## Issue #4: No Default Command

### Root Cause
Clap parser requires subcommand due to `arg_required_else_help = true`

### Affected Files
- `projects/ricecoder/crates/ricecoder-cli/src/router.rs` (line 16)

### Problem Code
```rust
// WRONG (current):
#[derive(Parser, Debug)]
#[command(name = "rice")]
#[command(arg_required_else_help = true)]  // <-- Forces subcommand requirement
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
    // ...
}
```

### Fix Strategy
1. Make subcommand optional
2. Default to TUI when no command provided
3. Keep help available via `--help` and `help` command

---

## Issue #5: Global Options Don't Work Without Subcommand

### Root Cause
Same as Issue #4 - `arg_required_else_help = true` forces subcommand requirement

### Affected Files
- `projects/ricecoder/crates/ricecoder-cli/src/router.rs` (line 16)

### Problem Code
```rust
// WRONG (current):
#[command(arg_required_else_help = true)]  // <-- Requires subcommand even with global options
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[arg(short, long, global = true)]
    pub quiet: bool,

    #[arg(long, global = true)]
    pub dry_run: bool,
}
```

### Fix Strategy
1. Remove `arg_required_else_help = true`
2. Make subcommand optional
3. Default to TUI when no command provided
4. Apply global options to default command

---

## Issue #6: Init Command Blocks in Non-Interactive Mode

### Root Cause
`rice init` uses interactive prompts instead of accepting command-line arguments

### Affected Files
- `projects/ricecoder/crates/ricecoder-cli/src/commands/init.rs` (entire file)

### Problem
- Command displays interactive wizard
- Blocks waiting for user input
- No way to skip wizard or provide arguments

### Fix Strategy
1. Add command-line arguments for all wizard options
2. Add `--non-interactive` flag with sensible defaults
3. Or add `-i` flag to enable interactive mode (default: non-interactive)
4. Support both modes

---

## Relationship Between Issues

### Issues 4 & 5 are Related
- Both caused by `arg_required_else_help = true` in router.rs
- Fixing one will fix both
- Solution: Make subcommand optional and default to TUI

### Issue 1 is Independent
- Caused by duplicate path resolution logic
- Fix: Use `PathResolver` from storage crate

### Issue 2 is Independent
- Caused by missing initialization and hardcoded defaults
- Fix: Implement first-run initialization and config loading

### Issue 3 is Independent
- Caused by incomplete event loop implementation
- Fix: Implement crossterm event polling

### Issue 6 is Independent
- Caused by interactive-only init command
- Fix: Add command-line arguments and non-interactive mode

---

## Implementation Order

**Recommended order** (dependencies first):

1. **Issue #1**: Fix config path (no dependencies)
2. **Issue #2**: Implement config initialization (depends on Issue #1)
3. **Issue #4 & #5**: Fix CLI routing (no dependencies)
4. **Issue #3**: Implement event loop (no dependencies)
5. **Issue #6**: Add non-interactive init (no dependencies)

---

## Testing Requirements

**IMPORTANT**: For each fix:

1. Uninstall published version: `cargo uninstall ricecoder`
2. Build from local code: `cargo install --path projects/ricecoder/crates/ricecoder-cli`
3. Test the fix
4. Repeat for each issue

**Do NOT test against published version** - we are fixing the local development version.

