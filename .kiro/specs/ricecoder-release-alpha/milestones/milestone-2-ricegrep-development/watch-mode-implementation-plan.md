# RiceGrep Watch Mode - Detailed Implementation Plan

## Overview
Implement continuous file monitoring with automatic index updates for real-time search capabilities. This feature enables ricegrep to maintain up-to-date search indexes as files change, providing instant search results without manual reindexing.

## Architecture Integration

### Current Codebase Analysis
- **SearchEngine Trait**: Core interface in `search.rs` with `search()`, `build_index()`, `has_index()` methods
- **IndexManager**: Existing implementation handles index persistence and change detection via `needs_rebuild()`
- **Args Structure**: CLI parsing in `args.rs` with ripgrep-compatible options
- **Async Runtime**: Tokio-based async operations throughout

### Integration Points
1. **CLI Arguments**: Extend `Args` struct and clap command definition
2. **Search Engine**: Add watch mode to `SearchEngine` trait
3. **Index Management**: Leverage existing `IndexManager.needs_rebuild()` for change detection
4. **Event Loop**: Implement continuous monitoring with graceful shutdown

## Implementation Specification

### 1. CLI Arguments Extension

**File**: `src/args.rs`

Add watch mode options to the `Args` struct:

```rust
#[derive(Debug, Clone)]
pub struct Args {
    // ... existing fields ...

    /// Enable watch mode for continuous monitoring
    pub watch: bool,
    /// Watch mode timeout in seconds (0 = no timeout)
    pub watch_timeout: Option<u64>,
    /// Clear screen between watch mode updates
    pub watch_clear: bool,
    /// Watch mode polling interval in milliseconds
    pub watch_poll: Option<u64>,
}
```

Update the clap command definition:

```rust
let cmd = Command::new("ricegrep")
    // ... existing args ...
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
    .arg(
        Arg::new("watch-clear")
            .long("watch-clear")
            .help("Clear screen between watch mode updates")
            .action(ArgAction::SetTrue)
    )
    .arg(
        Arg::new("watch-poll")
            .long("watch-poll")
            .value_name("MILLIS")
            .help("File polling interval in milliseconds (fallback for systems without inotify)")
            .value_parser(value_parser!(u64))
    );
```

### 2. Watch Manager Module

**File**: `src/watch.rs` (new)

Create a dedicated module for watch mode functionality:

```rust
//! Watch mode implementation for continuous file monitoring

use crate::error::RiceGrepError;
use crate::search::{IndexManager, SearchQuery, SearchResults, SearchEngine};
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};
use tokio::time;
use tracing::{debug, info, warn};

/// Watch mode configuration
#[derive(Debug, Clone)]
pub struct WatchConfig {
    /// Timeout in seconds (None = no timeout)
    pub timeout: Option<Duration>,
    /// Clear screen between updates
    pub clear_screen: bool,
    /// Polling interval for fallback (None = use inotify)
    pub poll_interval: Option<Duration>,
}

/// Watch mode manager
pub struct WatchManager<E: SearchEngine> {
    /// Underlying search engine
    engine: E,
    /// Index manager for incremental updates
    index_manager: IndexManager,
    /// Watch configuration
    config: WatchConfig,
    /// File watcher
    watcher: Option<RecommendedWatcher>,
    /// Event receiver
    rx: Option<Receiver<notify::Result<Event>>>,
}

impl<E: SearchEngine> WatchManager<E> {
    /// Create a new watch manager
    pub fn new(engine: E, index_manager: IndexManager, config: WatchConfig) -> Self {
        Self {
            engine,
            index_manager,
            config,
            watcher: None,
            rx: None,
        }
    }

    /// Start watch mode for the given query
    pub async fn watch(&mut self, query: SearchQuery) -> Result<(), RiceGrepError> {
        info!("Starting watch mode for pattern: {}", query.pattern);

        // Initial search
        self.perform_search(&query).await?;

        // Setup file watching
        self.setup_watcher(&query.paths)?;

        // Watch loop
        self.watch_loop(query).await
    }

    /// Setup file system watcher
    fn setup_watcher(&mut self, paths: &[PathBuf]) -> Result<(), RiceGrepError> {
        let (tx, rx) = channel();

        let mut watcher = if let Some(poll_interval) = self.config.poll_interval {
            // Polling watcher for systems without inotify
            notify::PollWatcher::new(
                tx,
                Config::default().with_poll_interval(poll_interval),
            )?
        } else {
            // Recommended watcher (inotify on Linux, etc.)
            RecommendedWatcher::new(tx, Config::default())?
        };

        // Watch all specified paths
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

    /// Main watch loop
    async fn watch_loop(&mut self, query: SearchQuery) -> Result<(), RiceGrepError> {
        let start_time = Instant::now();
        let timeout_duration = self.config.timeout;

        loop {
            // Check for timeout
            if let Some(timeout) = timeout_duration {
                if start_time.elapsed() >= timeout {
                    info!("Watch mode timeout reached");
                    break;
                }
            }

            // Wait for file changes with timeout
            let event_result = if let Some(rx) = &self.rx {
                match time::timeout(Duration::from_millis(100), async {
                    rx.recv().map_err(|_| RiceGrepError::Watch {
                        message: "Watch channel closed".to_string(),
                    })
                }).await {
                    Ok(result) => Some(result?),
                    Err(_) => None, // Timeout, check for user input or continue
                }
            } else {
                None
            };

            match event_result {
                Some(Ok(event)) => {
                    debug!("File change detected: {:?}", event);
                    if self.should_trigger_search(&event) {
                        self.handle_file_change(&query).await?;
                    }
                }
                Some(Err(e)) => {
                    warn!("Watch error: {}", e);
                    // Continue watching despite errors
                }
                None => {
                    // No events, continue loop
                }
            }

            // Small delay to prevent excessive CPU usage
            time::sleep(Duration::from_millis(50)).await;
        }

        Ok(())
    }

    /// Check if event should trigger a search
    fn should_trigger_search(&self, event: &Event) -> bool {
        // Filter for relevant file changes
        matches!(event.kind, notify::EventKind::Modify(_) | notify::EventKind::Create(_) | notify::EventKind::Remove(_))
    }

    /// Handle file change by updating index and re-searching
    async fn handle_file_change(&mut self, query: &SearchQuery) -> Result<(), RiceGrepError> {
        info!("File change detected, updating search results");

        // Clear screen if requested
        if self.config.clear_screen {
            print!("\x1B[2J\x1B[1;1H"); // Clear screen and move cursor to top
        }

        // Check if index needs rebuild
        let needs_rebuild = if !query.paths.is_empty() {
            self.index_manager.needs_rebuild(&query.paths[0])?
        } else {
            true
        };

        if needs_rebuild {
            info!("Rebuilding index due to file changes");
            self.engine.build_index(&query.paths).await?;
        }

        // Perform search with updated index
        self.perform_search(query).await?;

        Ok(())
    }

    /// Perform search and display results
    async fn perform_search(&mut self, query: &SearchQuery) -> Result<(), RiceGrepError> {
        let results = self.engine.search(query.clone()).await?;
        self.display_results(&results)?;
        Ok(())
    }

    /// Display search results
    fn display_results(&self, results: &SearchResults) -> Result<(), RiceGrepError> {
        // Use existing output formatting
        // This would integrate with the output module
        println!("Found {} matches in {} files (search time: {:?})",
                results.total_matches,
                results.files_searched,
                results.search_time);

        // Display individual matches...
        // (Integration with existing output formatting)

        Ok(())
    }
}
```

### 3. Search Engine Integration

**File**: `src/search.rs`

Extend the `SearchEngine` trait to support watch mode:

```rust
#[async_trait]
pub trait SearchEngine {
    // ... existing methods ...

    /// Start watch mode for continuous monitoring
    async fn watch(&mut self, query: SearchQuery, watch_config: WatchConfig) -> Result<(), RiceGrepError> {
        // Default implementation creates WatchManager and delegates
        let index_manager = self.get_index_manager();
        let mut watch_manager = WatchManager::new(self.clone(), index_manager, watch_config);
        watch_manager.watch(query).await
    }

    /// Get index manager (for watch mode integration)
    fn get_index_manager(&self) -> IndexManager;
}
```

Update `RegexSearchEngine` to implement watch mode:

```rust
impl RegexSearchEngine {
    // ... existing methods ...

    /// Get reference to index manager
    pub fn get_index_manager(&self) -> IndexManager {
        self.index_manager.clone()
    }
}
```

### 4. Main Application Integration

**File**: `src/main.rs` (assuming it exists, or wherever the main logic is)

Integrate watch mode into the main application flow:

```rust
use crate::watch::{WatchConfig, WatchManager};

#[tokio::main]
async fn main() -> Result<(), RiceGrepError> {
    let args = Args::parse()?;

    let mut engine = RegexSearchEngine::new();

    // Build initial index if needed
    if !engine.has_index(&args.paths) {
        engine.build_index(&args.paths).await?;
    }

    let query = SearchQuery::from_args(&args)?;

    if args.watch {
        // Watch mode
        let watch_config = WatchConfig {
            timeout: args.watch_timeout.map(Duration::from_secs),
            clear_screen: args.watch_clear,
            poll_interval: args.watch_poll.map(Duration::from_millis),
        };

        engine.watch(query, watch_config).await?;
    } else {
        // Normal search
        let results = engine.search(query).await?;
        output::display_results(&results, &args)?;
    }

    Ok(())
}
```

### 5. Dependencies Update

**File**: `Cargo.toml`

Add required dependencies:

```toml
[dependencies]
# ... existing deps ...
notify = { version = "6.1", default-features = false, features = ["macos_kqueue"] }
tokio = { version = "1.0", features = ["time", "sync"] }
```

## Testing Strategy

### Unit Tests
- **WatchManager**: Test file change detection and event filtering
- **IndexManager**: Test incremental update logic
- **Integration**: Test watch mode with mock file system changes

### Integration Tests
- **End-to-End**: Full watch mode workflow with real file changes
- **Cross-Platform**: Test on Linux, macOS, Windows
- **Performance**: Measure update latency and resource usage

### Edge Cases
- **File Deletion**: Handle watched files being deleted
- **Permission Changes**: Handle access permission modifications
- **Large Codebases**: Test with thousands of files
- **Rapid Changes**: Handle multiple simultaneous file modifications

## Error Handling

### Watch-Specific Errors
```rust
#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    #[error("Watch channel closed: {message}")]
    ChannelClosed { message: String },

    #[error("File system monitoring failed: {message}")]
    MonitorFailed { message: String },

    #[error("Watch timeout exceeded")]
    TimeoutExceeded,
}
```

### Graceful Degradation
- **Fallback to Polling**: Automatic fallback when inotify unavailable
- **Index Recovery**: Rebuild index if corruption detected
- **User Notification**: Clear messages about watch mode status

## Performance Considerations

### Resource Usage
- **Memory**: Minimal additional memory for watcher state
- **CPU**: Low overhead with efficient event filtering
- **Disk I/O**: Incremental updates reduce unnecessary writes

### Optimization Strategies
- **Debouncing**: Group rapid file changes
- **Selective Updates**: Only rebuild affected index portions
- **Background Processing**: Non-blocking index updates during search

## User Experience

### CLI Interface
```bash
# Basic watch mode
ricegrep "function" --watch

# Watch with timeout
ricegrep "error" --watch --watch-timeout 300

# Watch with screen clearing
ricegrep "TODO" --watch --watch-clear

# Watch with polling fallback
ricegrep "bug" --watch --watch-poll 1000
```

### Output Format
- **Real-time Updates**: Immediate results when files change
- **Status Indicators**: Show watch mode active and file change events
- **Clear Feedback**: User understands when and why searches update

## Validation Checklist

- [ ] CLI arguments parse correctly
- [ ] File watching starts successfully
- [ ] Index updates on file changes
- [ ] Search results refresh automatically
- [ ] Graceful shutdown on timeout or interruption
- [ ] Cross-platform compatibility (Linux/macOS/Windows)
- [ ] Memory and CPU usage within acceptable limits
- [ ] Error handling for edge cases
- [ ] Integration with existing search functionality

## Success Metrics

- **Functionality**: 100% ripgrep compatibility maintained
- **Performance**: <500ms update latency for typical changes
- **Reliability**: Zero crashes during extended watch sessions
- **User Experience**: Intuitive operation with clear feedback
- **Resource Usage**: <5% CPU overhead during monitoring