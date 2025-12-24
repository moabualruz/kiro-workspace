## Error Handling

### Error Type Hierarchy

```rust
// crates/ricecoder-tui/src/error.rs

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TuiError {
    #[error("Render error: {0}")]
    Render(#[from] RenderError),
    
    #[error("Layout error: {0}")]
    Layout(#[from] LayoutError),
    
    #[error("Theme error: {0}")]
    Theme(#[from] ThemeError),
    
    #[error("Input error: {0}")]
    Input(#[from] InputError),
    
    #[error("Terminal error: {0}")]
    Terminal(#[from] crossterm::ErrorKind),
}

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("Banner rendering failed: {0}")]
    BannerRender(String),
    
    #[error("Widget rendering failed: {0}")]
    WidgetRender(String),
    
    #[error("Buffer overflow")]
    BufferOverflow,
}

#[derive(Debug, Error)]
pub enum LayoutError {
    #[error("Terminal too small: minimum {min_width}x{min_height}, got {actual_width}x{actual_height}")]
    TerminalTooSmall {
        min_width: u16,
        min_height: u16,
        actual_width: u16,
        actual_height: u16,
    },
    
    #[error("Invalid constraint: {0}")]
    InvalidConstraint(String),
}

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("Theme not found: {0}")]
    NotFound(String),
    
    #[error("Invalid theme format: {0}")]
    InvalidFormat(String),
    
    #[error("Color parse error: {0}")]
    ColorParse(String),
}
```

```rust
// crates/ricecoder-sessions/src/error.rs

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("Session not found: {0}")]
    NotFound(String),
    
    #[error("Session load error: {0}")]
    Load(String),
    
    #[error("Session save error: {0}")]
    Save(String),
    
    #[error("Session corrupted: {0}")]
    Corrupted(String),
    
    #[error("Compaction failed: {0}")]
    CompactionFailed(String),
    
    #[error("Export failed: {0}")]
    ExportFailed(String),
}

#[derive(Debug, Error)]
pub enum MessageError {
    #[error("Invalid message format: {0}")]
    InvalidFormat(String),
    
    #[error("Message part error: {0}")]
    PartError(String),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
```

```rust
// crates/ricecoder-tools/src/error.rs

#[derive(Debug, Error)]
pub enum ToolError {
    #[error("Tool not found: {0}")]
    NotFound(String),
    
    #[error("Tool execution failed: {0}")]
    ExecutionFailed(String),
    
    #[error("Tool timeout after {0}ms")]
    Timeout(u64),
    
    #[error("Tool permission denied: {0}")]
    PermissionDenied(String),
    
    #[error("Invalid parameters: {0}")]
    InvalidParameters(String),
    
    #[error("Tool cancelled")]
    Cancelled,
}

#[derive(Debug, Error)]
pub enum FileEditError {
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),
    
    #[error("No matching strategy found")]
    NoMatchingStrategy,
    
    #[error("Edit conflict: {0}")]
    Conflict(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Error)]
pub enum BashError {
    #[error("Command blocked: {0}")]
    CommandBlocked(String),
    
    #[error("Execution failed: exit code {0}")]
    ExecutionFailed(i32),
    
    #[error("Timeout after {0}ms")]
    Timeout(u64),
    
    #[error("Process spawn failed: {0}")]
    SpawnFailed(String),
    
    #[error("Output too large: {0} bytes")]
    OutputTooLarge(usize),
}
```

```rust
// crates/ricecoder-providers/src/error.rs

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("Provider not found: {0}")]
    NotFound(String),
    
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    
    #[error("Rate limited: retry after {0}s")]
    RateLimited(u64),
    
    #[error("Model not available: {0}")]
    ModelNotAvailable(String),
    
    #[error("Quota exceeded")]
    QuotaExceeded,
    
    #[error("API error: {0}")]
    ApiError(String),
    
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
}
```

### Error Recovery Strategies

```rust
// crates/ricecoder-tui/src/recovery.rs

pub struct ErrorRecovery {
    retry_config: RetryConfig,
    fallback_handlers: HashMap<TypeId, Box<dyn FallbackHandler>>,
}

pub struct RetryConfig {
    pub max_attempts: usize,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            initial_delay_ms: 1000,
            max_delay_ms: 30000,
            backoff_multiplier: 2.0,
        }
    }
}

pub trait FallbackHandler: Send + Sync {
    fn handle(&self, error: &dyn std::error::Error) -> FallbackAction;
}

pub enum FallbackAction {
    Retry,
    RetryWithDelay(Duration),
    UseCached,
    UseDefault,
    ShowError(String),
    Abort,
}

impl ErrorRecovery {
    pub async fn with_retry<T, F, Fut>(&self, operation: F) -> Result<T, Box<dyn std::error::Error>>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Result<T, Box<dyn std::error::Error>>>,
    {
        let mut attempts = 0;
        let mut delay = self.retry_config.initial_delay_ms;
        
        loop {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    attempts += 1;
                    if attempts >= self.retry_config.max_attempts {
                        return Err(e);
                    }
                    
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    delay = (delay as f64 * self.retry_config.backoff_multiplier) as u64;
                    delay = delay.min(self.retry_config.max_delay_ms);
                }
            }
        }
    }
}
```

### User-Facing Error Display

```rust
// crates/ricecoder-tui/src/widgets/error_dialog.rs

pub struct ErrorDialog {
    error: Box<dyn std::error::Error>,
    suggestions: Vec<String>,
    actions: Vec<ErrorAction>,
    show_details: bool,
}

pub enum ErrorAction {
    Retry,
    Dismiss,
    OpenSettings,
    CopyDetails,
    ReportBug,
}

impl ErrorDialog {
    pub fn from_error(error: impl std::error::Error + 'static) -> Self {
        let suggestions = Self::generate_suggestions(&error);
        let actions = Self::determine_actions(&error);
        
        Self {
            error: Box::new(error),
            suggestions,
            actions,
            show_details: false,
        }
    }
    
    fn generate_suggestions(error: &dyn std::error::Error) -> Vec<String> {
        // Generate context-aware suggestions based on error type
        match error.downcast_ref::<ProviderError>() {
            Some(ProviderError::AuthFailed(_)) => vec![
                "Check your API key in settings".to_string(),
                "Verify your API key is valid".to_string(),
            ],
            Some(ProviderError::RateLimited(seconds)) => vec![
                format!("Wait {} seconds and try again", seconds),
                "Consider upgrading your API plan".to_string(),
            ],
            Some(ProviderError::ConnectionFailed(_)) => vec![
                "Check your internet connection".to_string(),
                "Verify the provider service is available".to_string(),
            ],
            _ => vec!["Try again or contact support".to_string()],
        }
    }
    
    fn determine_actions(error: &dyn std::error::Error) -> Vec<ErrorAction> {
        // Determine available actions based on error type
        let mut actions = vec![ErrorAction::Dismiss];
        
        if error.downcast_ref::<ProviderError>().is_some() {
            actions.insert(0, ErrorAction::Retry);
            actions.push(ErrorAction::OpenSettings);
        }
        
        actions.push(ErrorAction::CopyDetails);
        actions
    }
}

impl Widget for ErrorDialog {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Render error dialog with:
        // - Error icon and title
        // - Error message
        // - Suggestions list
        // - Action buttons
        // - Expandable technical details
    }
}
```

### Logging Integration

```rust
// crates/ricecoder-observability/src/error_logging.rs

use tracing::{error, warn, info, debug, instrument};

#[instrument(skip(error), fields(error_type = %std::any::type_name_of_val(&error)))]
pub fn log_error(error: &dyn std::error::Error, context: &ErrorContext) {
    error!(
        error = %error,
        context = ?context,
        "Error occurred"
    );
    
    // Log error chain
    let mut source = error.source();
    while let Some(cause) = source {
        debug!(cause = %cause, "Caused by");
        source = cause.source();
    }
}

pub struct ErrorContext {
    pub operation: String,
    pub component: String,
    pub session_id: Option<String>,
    pub user_action: Option<String>,
}
```

---

