# Watch Mode Implementation - Step-by-Step Guide

## Phase 1: Foundation Setup (1-2 days)

### Step 1.1: Add Dependencies
**File**: `Cargo.toml`
```toml
[dependencies]
notify = { version = "6.1", default-features = false, features = ["macos_kqueue"] }
```

**Verification**:
```bash
cargo check
```

### Step 1.2: Extend CLI Arguments
**File**: `src/args.rs`

Add watch mode fields to `Args` struct:
```rust
pub struct Args {
    // ... existing fields ...
    pub watch: bool,
    pub watch_timeout: Option<u64>,
    pub watch_clear: bool,
    pub watch_poll: Option<u64>,
}
```

Add clap arguments in the command definition:
```rust
.arg(
    Arg::new("watch")
        .long("watch")
        .help("Watch for file changes and automatically update search results")
        .action(ArgAction::SetTrue)
)
.arg(
    Arg::new("watch-timeout")
        .long("watch-timeout")
        .value_name("SECONDS")
        .help("Timeout for watch mode in seconds (0 = no timeout)")
        .value_parser(value_parser!(u64))
)
// ... add other watch arguments
```

**Verification**:
```bash
cargo build
./target/debug/ricegrep --help | grep -A 5 -B 5 watch
```

## Phase 2: Watch Manager Core (2-3 days)

### Step 2.1: Create Watch Module
**File**: `src/watch.rs` (new)

Start with basic structure:
```rust
pub mod watch;

use crate::error::RiceGrepError;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct WatchConfig {
    pub timeout: Option<Duration>,
    pub clear_screen: bool,
    pub poll_interval: Option<Duration>,
}
```

**Verification**:
```bash
cargo check
```

### Step 2.2: Implement Basic WatchManager
Add the core WatchManager struct:
```rust
pub struct WatchManager<E: SearchEngine> {
    engine: E,
    index_manager: IndexManager,
    config: WatchConfig,
    watcher: Option<RecommendedWatcher>,
    rx: Option<Receiver<notify::Result<Event>>>,
}

impl<E: SearchEngine> WatchManager<E> {
    pub fn new(engine: E, index_manager: IndexManager, config: WatchConfig) -> Self {
        Self {
            engine,
            index_manager,
            config,
            watcher: None,
            rx: None,
        }
    }
}
```

**Verification**:
```bash
cargo build
```

### Step 2.3: Add Watcher Setup
Implement the `setup_watcher` method:
```rust
fn setup_watcher(&mut self, paths: &[PathBuf]) -> Result<(), RiceGrepError> {
    let (tx, rx) = channel();

    let mut watcher = if let Some(poll_interval) = self.config.poll_interval {
        notify::PollWatcher::new(
            tx,
            Config::default().with_poll_interval(poll_interval),
        )?
    } else {
        RecommendedWatcher::new(tx, Config::default())?
    };

    for path in paths {
        if path.is_dir() {
            watcher.watch(path, RecursiveMode::Recursive)?;
        } else {
            watcher.watch(path, RecursiveMode::NonRecursive)?;
        }
    }

    self.watcher = Some(watcher);
    self.rx = Some(rx);

    Ok(())
}
```

**Verification**:
```bash
cargo test  # Run existing tests to ensure no regressions
```

## Phase 3: Search Integration (2-3 days)

### Step 3.1: Extend SearchEngine Trait
**File**: `src/search.rs`

Add watch method to trait:
```rust
#[async_trait]
pub trait SearchEngine {
    // ... existing methods ...

    async fn watch(&mut self, query: SearchQuery, watch_config: crate::watch::WatchConfig) -> Result<(), RiceGrepError>;
}
```

**Verification**:
```bash
cargo check
```

### Step 3.2: Implement Watch in RegexSearchEngine
Add watch implementation:
```rust
#[async_trait]
impl SearchEngine for RegexSearchEngine {
    // ... existing implementations ...

    async fn watch(&mut self, query: SearchQuery, watch_config: crate::watch::WatchConfig) -> Result<(), RiceGrepError> {
        let mut watch_manager = WatchManager::new(
            self,
            self.index_manager.clone(),
            watch_config,
        );
        watch_manager.watch(query).await
    }
}
```

**Note**: This requires making RegexSearchEngine clonable or restructuring the trait.

### Step 3.3: Add IndexManager Access
Add method to get index manager:
```rust
impl RegexSearchEngine {
    pub fn get_index_manager(&self) -> &IndexManager {
        &self.index_manager
    }
}
```

**Verification**:
```bash
cargo build
```

## Phase 4: Watch Loop Implementation (3-4 days)

### Step 4.1: Implement Watch Loop
Add the main watch loop:
```rust
async fn watch_loop(&mut self, query: SearchQuery) -> Result<(), RiceGrepError> {
    let start_time = Instant::now();

    // Initial search
    self.perform_search(&query).await?;

    loop {
        // Check timeout
        if let Some(timeout) = self.config.timeout {
            if start_time.elapsed() >= timeout {
                break;
            }
        }

        // Wait for events with timeout
        let event_result = if let Some(rx) = &self.rx {
            match time::timeout(Duration::from_millis(100), async {
                rx.recv().map_err(|_| RiceGrepError::Watch {
                    message: "Watch channel closed".to_string(),
                })
            }).await {
                Ok(result) => Some(result?),
                Err(_) => None,
            }
        } else {
            None
        };

        match event_result {
            Some(Ok(event)) => {
                if self.should_trigger_search(&event) {
                    self.handle_file_change(&query).await?;
                }
            }
            Some(Err(e)) => warn!("Watch error: {}", e),
            None => {}
        }

        time::sleep(Duration::from_millis(50)).await;
    }

    Ok(())
}
```

### Step 4.2: Implement Event Handling
Add event filtering and handling:
```rust
fn should_trigger_search(&self, event: &Event) -> bool {
    matches!(event.kind, notify::EventKind::Modify(_) |
                        notify::EventKind::Create(_) |
                        notify::EventKind::Remove(_))
}

async fn handle_file_change(&mut self, query: &SearchQuery) -> Result<(), RiceGrepError> {
    if self.config.clear_screen {
        print!("\x1B[2J\x1B[1;1H");
    }

    let needs_rebuild = if !query.paths.is_empty() {
        self.index_manager.needs_rebuild(&query.paths[0])?
    } else {
        true
    };

    if needs_rebuild {
        self.engine.build_index(&query.paths).await?;
    }

    self.perform_search(query).await?;
    Ok(())
}
```

### Step 4.3: Add Search Display
Implement result display:
```rust
async fn perform_search(&mut self, query: &SearchQuery) -> Result<(), RiceGrepError> {
    let results = self.engine.search(query.clone()).await?;
    self.display_results(&results)?;
    Ok(())
}

fn display_results(&self, results: &SearchResults) -> Result<(), RiceGrepError> {
    println!("Found {} matches in {} files (search time: {:?})",
            results.total_matches,
            results.files_searched,
            results.search_time);
    // Integrate with existing output formatting
    Ok(())
}
```

**Verification**:
```bash
cargo build
cargo test
```

## Phase 5: Main Integration (1-2 days)

### Step 5.1: Update Main Application
**File**: wherever main logic resides

Add watch mode support:
```rust
if args.watch {
    let watch_config = WatchConfig {
        timeout: args.watch_timeout.map(Duration::from_secs),
        clear_screen: args.watch_clear,
        poll_interval: args.watch_poll.map(Duration::from_millis),
    };

    engine.watch(query, watch_config).await?;
} else {
    let results = engine.search(query).await?;
    output::display_results(&results, &args)?;
}
```

### Step 5.2: Add Error Types
**File**: `src/error.rs`

Add watch-specific errors:
```rust
#[derive(Debug, thiserror::Error)]
pub enum RiceGrepError {
    // ... existing variants ...
    #[error("Watch mode error: {message}")]
    Watch { message: String },
}
```

**Verification**:
```bash
cargo build
```

## Phase 6: Testing & Refinement (2-3 days)

### Step 6.1: Unit Tests
Add tests for watch functionality:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_watch_manager_creation() {
        let engine = RegexSearchEngine::new();
        let index_manager = IndexManager::default();
        let config = WatchConfig::default();

        let watch_manager = WatchManager::new(engine, index_manager, config);
        // Test basic functionality
    }
}
```

### Step 6.2: Integration Testing
Test end-to-end watch mode:
```bash
# Create test directory
mkdir test_watch
cd test_watch

# Start watch mode
ricegrep "test" --watch &
WATCH_PID=$!

# Create/modify files
echo "test content" > file1.txt
echo "more test content" >> file1.txt

# Verify updates
kill $WATCH_PID
```

### Step 6.3: Performance Testing
Measure resource usage:
```rust
#[tokio::test]
async fn test_watch_performance() {
    // Measure memory and CPU usage during watch mode
    // Test with large codebases
}
```

### Step 6.4: Cross-Platform Testing
Test on different platforms:
- Linux (inotify)
- macOS (FSEvents)
- Windows (ReadDirectoryChangesW)
- Fallback to polling

## Phase 7: Documentation & Polish (1 day)

### Step 7.1: Update Documentation
- Update README with watch mode examples
- Add watch mode to help text
- Document performance characteristics

### Step 7.2: Final Integration
- Ensure all error paths handled
- Add comprehensive logging
- Final performance optimizations

## Success Checklist

- [ ] `ricegrep "pattern" --watch` starts watch mode
- [ ] File changes trigger automatic re-search
- [ ] Index updates incrementally
- [ ] Screen clearing works with `--watch-clear`
- [ ] Timeout works with `--watch-timeout`
- [ ] Polling fallback works with `--watch-poll`
- [ ] Graceful shutdown on Ctrl+C
- [ ] Cross-platform compatibility
- [ ] Memory usage stays reasonable
- [ ] No regressions in normal search mode

## Troubleshooting Guide

### Common Issues
1. **Permission Denied**: Check file access permissions
2. **High CPU Usage**: Use polling fallback or adjust intervals
3. **No Updates**: Verify files are in watched directories
4. **Timeout Not Working**: Check system time and duration calculations

### Debug Mode
```bash
RUST_LOG=debug ricegrep "pattern" --watch
```

This will show detailed logging of file change events and index updates.