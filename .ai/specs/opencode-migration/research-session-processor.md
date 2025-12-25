# OpenCode SessionProcessor - Implementation Reference

## Summary

SessionProcessor is a **factory function creating stateful stream processor** that:
- Processes AI model streams (15+ event types)
- Tracks tool calls with doom loop detection
- Handles retry with exponential backoff
- Manages message parts with delta streaming

## Core Architecture

```
SessionPrompt.loop()
    ↓
SessionProcessor.create({ assistantMessage, sessionID, model, abort })
    ↓
processor.process({
  messages, tools, system, agent, model
})
    ↓
LLM.stream() → streamText() from AI SDK
    ↓
for await (const value of stream.fullStream) {
  switch (value.type) {
    case "text-delta" → Session.updatePart({ part, delta })
    case "tool-call" → execute tool → updatePart({ state: "running" })
    case "tool-result" → updatePart({ state: "completed", output })
    ...
  }
}
```

## Stream Event Types

| Event | Action |
|-------|--------|
| `start` | Set session status to busy |
| `reasoning-start` | Create reasoning part |
| `reasoning-delta` | Accumulate + stream update |
| `reasoning-end` | Finalize reasoning |
| `text-start` | Create text part |
| `text-delta` | **Incremental text streaming** |
| `text-end` | Finalize + trigger plugins |
| `tool-input-start` | Create pending tool part |
| `tool-call` | Mark running + doom check |
| `tool-result` | Store tool output |
| `tool-error` | Handle tool failure |
| `finish-step` | Calculate tokens/cost/diff |
| `error` | Trigger retry or abort |
| `finish` | Stream complete |

## Tool State Machine

```rust
pub enum ToolState {
    Pending { input: Value, raw: String },
    Running { input: Value, start_time: Instant },
    Completed { input: Value, output: String, duration: Duration },
    Error { input: Value, error: String, duration: Duration },
}
```

## Doom Loop Detection

```rust
// Detect repeated identical tool calls
fn is_doom_loop(&self, tool_name: &str, input: &Value) -> bool {
    const THRESHOLD: usize = 3;
    let recent = self.recent_tool_calls(THRESHOLD);
    recent.iter().all(|call| 
        call.tool == tool_name && 
        call.input == *input
    )
}
```

## Retry Pattern

```rust
impl RetryPolicy {
    pub fn should_retry(&self, error: &Error, attempt: u32) -> Option<Duration> {
        if !self.is_retryable(error) {
            return None;
        }
        if attempt >= self.max_attempts {
            return None;
        }
        Some(self.backoff_delay(attempt))
    }
    
    fn backoff_delay(&self, attempt: u32) -> Duration {
        Duration::from_millis(100 * 2u64.pow(attempt))
    }
}
```

## Rust Implementation Approach

```rust
pub struct SessionProcessor {
    session_id: String,
    message: AssistantMessage,
    tool_calls: HashMap<String, ToolPart>,
    abort: CancellationToken,
}

impl SessionProcessor {
    pub fn new(input: ProcessorInput) -> Self { ... }
    
    pub async fn process(&mut self, stream: impl Stream<Item = StreamEvent>) -> ProcessResult {
        while let Some(event) = stream.next().await {
            self.abort.check()?;
            
            match event {
                StreamEvent::TextDelta { text } => {
                    self.current_text.push_str(&text);
                    self.emit_part_updated(delta: text).await;
                }
                StreamEvent::ToolCall { id, name, input } => {
                    self.handle_tool_call(id, name, input).await?;
                }
                // ... other events
            }
        }
        Ok(ProcessResult::Continue)
    }
}
```

## Files to Create

1. `ricecoder-sessions/src/processor/mod.rs` - Main processor
2. `ricecoder-sessions/src/processor/stream.rs` - Stream handling
3. `ricecoder-sessions/src/processor/retry.rs` - Retry logic
4. `ricecoder-sessions/src/processor/doom.rs` - Doom loop detection
