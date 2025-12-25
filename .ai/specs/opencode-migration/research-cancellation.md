# OpenCode CancellationToken - Implementation Reference

## Key Finding

OpenCode uses **native AbortController/AbortSignal**, NOT a custom CancellationToken class.

## Rust Equivalent

Use `tokio_util::sync::CancellationToken`:

```rust
use tokio_util::sync::CancellationToken;

// Creation
let token = CancellationToken::new();

// Propagation via context
pub struct ToolContext {
    pub session_id: String,
    pub message_id: String,
    pub cancel: CancellationToken,
}

// Checking
if token.is_cancelled() {
    return Err(ToolError::Cancelled);
}

// Throwing
token.cancelled().await; // Awaits until cancelled

// Child tokens (hierarchical cancellation)
let child = token.child_token();
```

## Key Patterns

### 1. Session-Level Cancellation
```rust
pub struct SessionState {
    cancel: CancellationToken,
}

impl Session {
    pub fn start(&self) -> CancellationToken {
        let token = CancellationToken::new();
        self.state.cancel = token.clone();
        token
    }
    
    pub fn cancel(&self) {
        self.state.cancel.cancel();
    }
}
```

### 2. Timeout Composition
```rust
use tokio::time::timeout;

async fn fetch_with_timeout(
    url: &str,
    timeout_ms: u64,
    cancel: CancellationToken,
) -> Result<Response> {
    tokio::select! {
        result = timeout(Duration::from_millis(timeout_ms), fetch(url)) => {
            result.map_err(|_| Error::Timeout)?
        }
        _ = cancel.cancelled() => {
            Err(Error::Cancelled)
        }
    }
}
```

### 3. Stream Cancellation
```rust
async fn process_stream(
    stream: impl Stream<Item = Chunk>,
    cancel: CancellationToken,
) -> Result<String> {
    let mut output = String::new();
    
    tokio::pin!(stream);
    
    loop {
        tokio::select! {
            chunk = stream.next() => {
                match chunk {
                    Some(c) => output.push_str(&c.text),
                    None => break,
                }
            }
            _ = cancel.cancelled() => {
                return Err(Error::Cancelled);
            }
        }
    }
    
    Ok(output)
}
```

### 4. Cleanup on Cancellation
```rust
struct CleanupGuard {
    cleanup: Option<Box<dyn FnOnce()>>,
}

impl Drop for CleanupGuard {
    fn drop(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
    }
}

// Usage
let _guard = CleanupGuard {
    cleanup: Some(Box::new(|| {
        // Cleanup resources
    })),
};
```

## Dependencies

Add to Cargo.toml:
```toml
tokio-util = { version = "0.7", features = ["sync"] }
```

## Integration Points

1. **Tool Context**: Pass `CancellationToken` to all tools
2. **Session Loop**: Create token on session start, cancel on user interrupt
3. **Stream Processing**: Check cancellation between chunks
4. **HTTP Requests**: Use `tokio::select!` with timeout + cancellation
