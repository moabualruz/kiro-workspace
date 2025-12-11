# RiceCoder Technical Implementation Guide

**Date**: December 10, 2025
**Purpose**: Detailed technical analysis of OpenCode algorithms and Rust implementation patterns for RiceCoder

---

## Part 1: Session Compaction Algorithm

### Overview

Session compaction is the core token optimization feature. It works in three phases:

1. **Detection**: Identify when tokens are approaching limit
2. **Pruning**: Remove old tool outputs to save tokens
3. **Summarization**: Generate summary of old messages if pruning isn't enough

### Phase 1: Overflow Detection

**Algorithm**:
```
isOverflow(tokens, model):
  context_limit = model.limit.context
  if context_limit == 0:
    return false
  
  total_tokens = tokens.input + tokens.cache.read + tokens.output
  output_reserve = min(model.limit.output, OUTPUT_TOKEN_MAX)
  usable_context = context_limit - output_reserve
  
  return total_tokens > usable_context
```

**Rust Implementation**:
```rust
pub struct TokenCounter {
    input: usize,
    output: usize,
    cached: usize,
}

impl TokenCounter {
    pub fn total(&self) -> usize {
        self.input + self.output + self.cached
    }
    
    pub fn is_overflow(&self, model: &Model) -> bool {
        let context_limit = model.context_limit;
        if context_limit == 0 {
            return false;
        }
        
        let output_reserve = model.output_limit.min(OUTPUT_TOKEN_MAX);
        let usable_context = context_limit.saturating_sub(output_reserve);
        
        self.total() > usable_context
    }
}
```

### Phase 2: Pruning Algorithm

**Algorithm**:
```
prune(sessionID):
  messages = get_all_messages(sessionID)
  total_tokens = 0
  pruned_tokens = 0
  to_prune = []
  turns = 0
  
  // Go backwards through messages
  for msg in messages.reverse():
    if msg.role == "user":
      turns += 1
    
    // Skip recent messages (last 2 turns)
    if turns < 2:
      continue
    
    // Stop if we hit a summary
    if msg.role == "assistant" && msg.has_summary:
      break
    
    // Find tool calls to prune
    for part in msg.parts.reverse():
      if part.type == "tool" && part.status == "completed":
        if part.already_compacted:
          break
        
        tokens = estimate_tokens(part.output)
        total_tokens += tokens
        
        // Only prune if we have enough tokens to save
        if total_tokens > PRUNE_PROTECT:
          pruned_tokens += tokens
          to_prune.push(part)
  
  // Only prune if we save enough tokens
  if pruned_tokens > PRUNE_MINIMUM:
    for part in to_prune:
      mark_as_compacted(part)
```

**Rust Implementation**:
```rust
pub const PRUNE_MINIMUM: usize = 20_000;
pub const PRUNE_PROTECT: usize = 40_000;

pub struct PruneResult {
    pub parts_pruned: usize,
    pub tokens_saved: usize,
}

pub async fn prune_session(
    session_id: &str,
    messages: Vec<Message>,
) -> Result<PruneResult> {
    let mut total_tokens = 0;
    let mut pruned_tokens = 0;
    let mut to_prune = Vec::new();
    let mut turns = 0;
    
    // Iterate backwards
    for msg in messages.iter().rev() {
        if msg.role == MessageRole::User {
            turns += 1;
        }
        
        // Skip recent messages
        if turns < 2 {
            continue;
        }
        
        // Stop at summary
        if msg.role == MessageRole::Assistant && msg.is_summary {
            break;
        }
        
        // Find tool calls
        for part in msg.parts.iter().rev() {
            if let MessagePart::Tool(tool) = part {
                if tool.status == ToolStatus::Completed {
                    if tool.compacted_at.is_some() {
                        break;
                    }
                    
                    let tokens = estimate_tokens(&tool.output);
                    total_tokens += tokens;
                    
                    if total_tokens > PRUNE_PROTECT {
                        pruned_tokens += tokens;
                        to_prune.push(tool.id.clone());
                    }
                }
            }
        }
    }
    
    if pruned_tokens > PRUNE_MINIMUM {
        for tool_id in to_prune {
            mark_compacted(session_id, &tool_id).await?;
        }
        
        Ok(PruneResult {
            parts_pruned: to_prune.len(),
            tokens_saved: pruned_tokens,
        })
    } else {
        Ok(PruneResult {
            parts_pruned: 0,
            tokens_saved: 0,
        })
    }
}
```

### Phase 3: Summarization

**Algorithm**:
```
summarize(sessionID, messages, model):
  // Create system prompt for summarization
  system_prompts = get_compaction_prompts(model.provider)
  
  // Filter out error messages
  filtered_messages = filter(messages, msg =>
    msg.role != "assistant" || msg.error == null
  )
  
  // Create summarization request
  request = {
    system: system_prompts,
    messages: filtered_messages,
    user_message: "Summarize our conversation..."
  }
  
  // Call model to generate summary
  summary = await call_model(model, request)
  
  // Store summary as new message
  store_summary_message(sessionID, summary)
  
  // If model says "continue", add continuation prompt
  if summary == "continue":
    add_continuation_message(sessionID)
```

**Rust Implementation**:
```rust
pub struct SummarizationRequest {
    pub system_prompts: Vec<String>,
    pub messages: Vec<Message>,
    pub model: Model,
}

pub async fn summarize_session(
    req: SummarizationRequest,
) -> Result<String> {
    // Filter messages
    let filtered: Vec<_> = req.messages
        .into_iter()
        .filter(|msg| {
            msg.role != MessageRole::Assistant || msg.error.is_none()
        })
        .collect();
    
    // Build request
    let mut messages = Vec::new();
    
    // Add system prompts
    for prompt in req.system_prompts {
        messages.push(Message {
            role: MessageRole::System,
            content: prompt,
        });
    }
    
    // Add filtered messages
    messages.extend(filtered);
    
    // Add summarization request
    messages.push(Message {
        role: MessageRole::User,
        content: "Summarize our conversation...".to_string(),
    });
    
    // Call model
    let response = call_model(&req.model, messages).await?;
    
    Ok(response)
}
```

---

## Part 2: File Editing Algorithm

### Overview

OpenCode's edit tool uses multiple fallback strategies to find and replace text. This is critical for handling real-world code with varying formatting.

### Replacement Strategies (in order)

1. **SimpleReplacer**: Exact string match
2. **LineTrimmedReplacer**: Match lines ignoring leading/trailing whitespace
3. **BlockAnchorReplacer**: Match using first/last line as anchors
4. **WhitespaceNormalizedReplacer**: Match ignoring all whitespace
5. **IndentationFlexibleReplacer**: Match ignoring indentation
6. **EscapeNormalizedReplacer**: Match handling escape sequences
7. **TrimmedBoundaryReplacer**: Match with trimmed boundaries
8. **ContextAwareReplacer**: Match using context anchors
9. **MultiOccurrenceReplacer**: Find all occurrences

### Levenshtein Distance Algorithm

Used for fuzzy matching when exact match fails:

```
levenshtein(a, b):
  if a.length == 0 or b.length == 0:
    return max(a.length, b.length)
  
  matrix = create_matrix(a.length + 1, b.length + 1)
  
  for i in 0..a.length:
    for j in 0..b.length:
      cost = 0 if a[i] == b[j] else 1
      matrix[i+1][j+1] = min(
        matrix[i][j+1] + 1,      // deletion
        matrix[i+1][j] + 1,      // insertion
        matrix[i][j] + cost      // substitution
      )
  
  return matrix[a.length][b.length]
```

### Rust Implementation

```rust
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a_len = a.len();
    let b_len = b.len();
    
    if a_len == 0 || b_len == 0 {
        return a_len.max(b_len);
    }
    
    let mut matrix = vec![vec![0; b_len + 1]; a_len + 1];
    
    for i in 0..=a_len {
        matrix[i][0] = i;
    }
    for j in 0..=b_len {
        matrix[0][j] = j;
    }
    
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    
    for i in 1..=a_len {
        for j in 1..=b_len {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            matrix[i][j] = *[
                matrix[i - 1][j] + 1,
                matrix[i][j - 1] + 1,
                matrix[i - 1][j - 1] + cost,
            ]
            .iter()
            .min()
            .unwrap();
        }
    }
    
    matrix[a_len][b_len]
}

pub trait Replacer {
    fn find_matches(&self, content: &str, pattern: &str) -> Vec<String>;
}

pub struct SimpleReplacer;
impl Replacer for SimpleReplacer {
    fn find_matches(&self, content: &str, pattern: &str) -> Vec<String> {
        if content.contains(pattern) {
            vec![pattern.to_string()]
        } else {
            vec![]
        }
    }
}

pub struct BlockAnchorReplacer;
impl Replacer for BlockAnchorReplacer {
    fn find_matches(&self, content: &str, pattern: &str) -> Vec<String> {
        let lines: Vec<&str> = content.lines().collect();
        let pattern_lines: Vec<&str> = pattern.lines().collect();
        
        if pattern_lines.len() < 3 {
            return vec![];
        }
        
        let first_line = pattern_lines[0].trim();
        let last_line = pattern_lines[pattern_lines.len() - 1].trim();
        let mut matches = Vec::new();
        
        for (i, line) in lines.iter().enumerate() {
            if line.trim() != first_line {
                continue;
            }
            
            for j in (i + 2)..lines.len() {
                if lines[j].trim() == last_line {
                    let block = lines[i..=j].join("\n");
                    
                    // Calculate similarity
                    let mut similarity = 0.0;
                    let mut count = 0;
                    
                    for k in 1..(pattern_lines.len() - 1) {
                        if k < lines.len() - i {
                            let orig = lines[i + k].trim();
                            let patt = pattern_lines[k].trim();
                            let max_len = orig.len().max(patt.len());
                            
                            if max_len > 0 {
                                let dist = levenshtein(orig, patt);
                                similarity += 1.0 - (dist as f64 / max_len as f64);
                                count += 1;
                            }
                        }
                    }
                    
                    if count > 0 {
                        similarity /= count as f64;
                    } else {
                        similarity = 1.0;
                    }
                    
                    if similarity >= 0.3 {
                        matches.push(block);
                    }
                    break;
                }
            }
        }
        
        matches
    }
}

pub async fn replace_in_file(
    file_path: &str,
    old_string: &str,
    new_string: &str,
    replace_all: bool,
) -> Result<String> {
    let content = tokio::fs::read_to_string(file_path).await?;
    
    let replacers: Vec<Box<dyn Replacer>> = vec![
        Box::new(SimpleReplacer),
        Box::new(BlockAnchorReplacer),
        // ... other replacers
    ];
    
    for replacer in replacers {
        let matches = replacer.find_matches(&content, old_string);
        
        if !matches.is_empty() {
            let search = &matches[0];
            let new_content = if replace_all {
                content.replace(search, new_string)
            } else {
                let idx = content.find(search).unwrap();
                let mut result = String::new();
                result.push_str(&content[..idx]);
                result.push_str(new_string);
                result.push_str(&content[idx + search.len()..]);
                result
            };
            
            tokio::fs::write(file_path, &new_content).await?;
            return Ok(new_content);
        }
    }
    
    Err("No match found".into())
}
```

---

## Part 3: Tool System Architecture

### Tool Registry Pattern

```rust
pub trait Tool: Send + Sync {
    async fn execute(
        &self,
        args: serde_json::Value,
        ctx: ToolContext,
    ) -> Result<ToolOutput>;
}

pub struct ToolRegistry {
    tools: HashMap<String, Arc<dyn Tool>>,
}

impl ToolRegistry {
    pub fn register(&mut self, id: &str, tool: Arc<dyn Tool>) {
        self.tools.insert(id.to_string(), tool);
    }
    
    pub async fn execute(
        &self,
        tool_id: &str,
        args: serde_json::Value,
        ctx: ToolContext,
    ) -> Result<ToolOutput> {
        let tool = self.tools
            .get(tool_id)
            .ok_or("Tool not found")?;
        
        tool.execute(args, ctx).await
    }
}
```

### Parallel Tool Execution

```rust
pub async fn execute_parallel(
    registry: &ToolRegistry,
    tools: Vec<(String, serde_json::Value)>,
    ctx: ToolContext,
) -> Result<Vec<ToolOutput>> {
    let futures: Vec<_> = tools
        .into_iter()
        .map(|(tool_id, args)| {
            let registry = registry.clone();
            let ctx = ctx.clone();
            async move {
                registry.execute(&tool_id, args, ctx).await
            }
        })
        .collect();
    
    futures::future::try_join_all(futures).await
}
```

---

## Part 4: Message Structure and Storage

### Message Data Model

```rust
#[derive(Clone, Debug)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

#[derive(Clone, Debug)]
pub enum MessagePart {
    Text(TextPart),
    Tool(ToolPart),
    File(FilePart),
    Reasoning(ReasoningPart),
}

#[derive(Clone, Debug)]
pub struct Message {
    pub id: String,
    pub session_id: String,
    pub role: MessageRole,
    pub parts: Vec<MessagePart>,
    pub created_at: i64,
    pub is_summary: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct TextPart {
    pub id: String,
    pub text: String,
    pub synthetic: bool,
}

#[derive(Clone, Debug)]
pub struct ToolPart {
    pub id: String,
    pub tool_id: String,
    pub status: ToolStatus,
    pub output: String,
    pub compacted_at: Option<i64>,
}

#[derive(Clone, Debug)]
pub enum ToolStatus {
    Pending,
    Running,
    Completed,
    Failed,
}
```

---

## Part 5: Token Counting Strategy

### Token Estimation

```rust
pub struct TokenEstimator;

impl TokenEstimator {
    // Rough estimation: ~4 characters per token
    pub fn estimate(text: &str) -> usize {
        (text.len() + 3) / 4
    }
    
    // More accurate: use model-specific tokenizer
    pub async fn count_exact(
        text: &str,
        model: &Model,
    ) -> Result<usize> {
        // Call model's tokenizer API
        model.tokenizer.count(text).await
    }
}

pub struct TokenTracker {
    input_tokens: usize,
    output_tokens: usize,
    cached_tokens: usize,
}

impl TokenTracker {
    pub fn add_input(&mut self, text: &str) {
        self.input_tokens += TokenEstimator::estimate(text);
    }
    
    pub fn add_output(&mut self, text: &str) {
        self.output_tokens += TokenEstimator::estimate(text);
    }
    
    pub fn add_cached(&mut self, text: &str) {
        self.cached_tokens += TokenEstimator::estimate(text);
    }
    
    pub fn total(&self) -> usize {
        self.input_tokens + self.output_tokens + self.cached_tokens
    }
}
```

---

## Part 6: Agent Permission System

### Permission Model

```rust
#[derive(Clone, Debug)]
pub enum Permission {
    Allow,
    Deny,
    Ask,
}

#[derive(Clone, Debug)]
pub struct AgentPermissions {
    pub edit: Permission,
    pub bash: HashMap<String, Permission>,
    pub webfetch: Permission,
    pub external_directory: Permission,
}

#[derive(Clone, Debug)]
pub enum Agent {
    Build,
    Plan,
    General,
}

impl Agent {
    pub fn permissions(&self) -> AgentPermissions {
        match self {
            Agent::Build => AgentPermissions {
                edit: Permission::Allow,
                bash: {
                    let mut m = HashMap::new();
                    m.insert("*".to_string(), Permission::Allow);
                    m
                },
                webfetch: Permission::Allow,
                external_directory: Permission::Allow,
            },
            Agent::Plan => AgentPermissions {
                edit: Permission::Deny,
                bash: {
                    let mut m = HashMap::new();
                    m.insert("*".to_string(), Permission::Ask);
                    m
                },
                webfetch: Permission::Allow,
                external_directory: Permission::Ask,
            },
            Agent::General => AgentPermissions {
                edit: Permission::Allow,
                bash: {
                    let mut m = HashMap::new();
                    m.insert("*".to_string(), Permission::Allow);
                    m
                },
                webfetch: Permission::Allow,
                external_directory: Permission::Allow,
            },
        }
    }
}
```

---

## Part 7: RiceCoder Crate Structure

### Recommended Crate Organization

```
ricecoder/
├── ricecoder-session/          # Session management
│   ├── compaction.rs           # Token optimization
│   ├── message.rs              # Message structure
│   ├── storage.rs              # Session persistence
│   └── lib.rs
├── ricecoder-tools/            # Tool system
│   ├── registry.rs             # Tool registry
│   ├── executor.rs             # Tool execution
│   ├── bash.rs                 # Bash tool
│   ├── edit.rs                 # Edit tool
│   ├── read.rs                 # Read tool
│   └── lib.rs
├── ricecoder-agents/           # Agent system
│   ├── agent.rs                # Agent types
│   ├── permissions.rs          # Permission system
│   └── lib.rs
├── ricecoder-tokens/           # Token management
│   ├── counter.rs              # Token counting
│   ├── estimator.rs            # Token estimation
│   └── lib.rs
├── ricecoder-tui/              # TUI implementation
│   ├── layout.rs               # Layout management
│   ├── components.rs           # UI components
│   ├── events.rs               # Event handling
│   └── lib.rs
└── ricecoder-core/             # Core functionality
    ├── config.rs               # Configuration
    ├── logging.rs              # Logging
    └── lib.rs
```

---

## Part 8: Integration Points

### TUI Integration

```rust
pub struct TuiApp {
    session: Arc<Session>,
    agent: Agent,
    tool_registry: ToolRegistry,
    token_tracker: TokenTracker,
}

impl TuiApp {
    pub async fn handle_message(&mut self, text: &str) -> Result<()> {
        // Add user message
        let msg = self.session.add_message(
            MessageRole::User,
            text,
        ).await?;
        
        // Track tokens
        self.token_tracker.add_input(text);
        
        // Check for overflow
        if self.token_tracker.total() > self.session.model.context_limit {
            self.session.compact().await?;
        }
        
        // Execute tools if needed
        // ...
        
        Ok(())
    }
}
```

---

*This guide provides the technical foundation for implementing RiceCoder's advanced features based on OpenCode's proven algorithms.*


---

## Part 9: Rust Implementation Best Practices

### Error Handling Pattern

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SessionError {
    #[error("Token overflow: {current} > {limit}")]
    TokenOverflow { current: usize, limit: usize },
    
    #[error("Compaction failed: {0}")]
    CompactionFailed(String),
    
    #[error("Tool execution failed: {0}")]
    ToolExecutionFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, SessionError>;
```

### Async Patterns

```rust
// Use tokio for async runtime
#[tokio::main]
async fn main() -> Result<()> {
    let app = TuiApp::new().await?;
    app.run().await?;
    Ok(())
}

// Concurrent operations
pub async fn process_messages_concurrent(
    messages: Vec<Message>,
) -> Result<Vec<ProcessedMessage>> {
    let futures: Vec<_> = messages
        .into_iter()
        .map(|msg| process_message(msg))
        .collect();
    
    futures::future::try_join_all(futures).await
}
```

### Memory Efficiency

```rust
// Use Arc for shared ownership
pub struct Session {
    messages: Arc<RwLock<Vec<Message>>>,
    config: Arc<Config>,
}

// Use references instead of cloning
pub fn process_message(msg: &Message) -> Result<()> {
    // Process without cloning
    Ok(())
}

// Use iterators instead of collecting
pub fn filter_messages(messages: &[Message]) -> impl Iterator<Item = &Message> {
    messages.iter().filter(|m| m.role == MessageRole::Assistant)
}
```

### Testing Patterns

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_token_overflow_detection() {
        let counter = TokenCounter {
            input: 80_000,
            output: 15_000,
            cached: 10_000,
        };
        
        let model = Model {
            context_limit: 100_000,
            output_limit: 20_000,
        };
        
        assert!(counter.is_overflow(&model));
    }
    
    #[tokio::test]
    async fn test_session_compaction() {
        let session = Session::new().await.unwrap();
        let result = session.compact().await.unwrap();
        
        assert!(result.tokens_saved > 0);
    }
}
```

---

## Part 10: Performance Optimization

### Token Counting Optimization

```rust
// Cache token counts
pub struct CachedTokenCounter {
    cache: HashMap<String, usize>,
}

impl CachedTokenCounter {
    pub fn count(&mut self, text: &str) -> usize {
        if let Some(count) = self.cache.get(text) {
            return *count;
        }
        
        let count = TokenEstimator::estimate(text);
        self.cache.insert(text.to_string(), count);
        count
    }
}

// Batch token counting
pub async fn count_tokens_batch(
    texts: Vec<&str>,
    model: &Model,
) -> Result<Vec<usize>> {
    // Group texts and count in batches
    let batch_size = 100;
    let mut results = Vec::new();
    
    for chunk in texts.chunks(batch_size) {
        let counts = model.tokenizer.count_batch(chunk).await?;
        results.extend(counts);
    }
    
    Ok(results)
}
```

### Pruning Optimization

```rust
// Use iterators for memory efficiency
pub fn find_prunable_parts(
    messages: &[Message],
) -> impl Iterator<Item = &ToolPart> {
    messages
        .iter()
        .rev()
        .take_while(|m| m.role != MessageRole::Assistant || !m.is_summary)
        .flat_map(|m| &m.parts)
        .filter_map(|p| match p {
            MessagePart::Tool(t) if t.status == ToolStatus::Completed => Some(t),
            _ => None,
        })
}

// Parallel pruning
pub async fn prune_parallel(
    session_id: &str,
    parts: Vec<String>,
) -> Result<usize> {
    let futures: Vec<_> = parts
        .into_iter()
        .map(|part_id| mark_compacted(session_id, &part_id))
        .collect();
    
    let results = futures::future::try_join_all(futures).await?;
    Ok(results.len())
}
```

---

## Part 11: Configuration Management

### Configuration Structure

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub compaction: CompactionConfig,
    pub token_tracking: TokenTrackingConfig,
    pub agent: AgentConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactionConfig {
    pub enabled: bool,
    pub prune_minimum: usize,
    pub prune_protect: usize,
    pub auto_compact: bool,
    pub output_reserve_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenTrackingConfig {
    pub enabled: bool,
    pub update_interval_ms: u64,
    pub display_in_status_bar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub default_agent: String,
    pub allow_agent_switching: bool,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            compaction: CompactionConfig {
                enabled: true,
                prune_minimum: 20_000,
                prune_protect: 40_000,
                auto_compact: true,
                output_reserve_percent: 0.2,
            },
            token_tracking: TokenTrackingConfig {
                enabled: true,
                update_interval_ms: 1000,
                display_in_status_bar: true,
            },
            agent: AgentConfig {
                default_agent: "build".to_string(),
                allow_agent_switching: true,
            },
        }
    }
}
```

### Configuration Loading

```rust
pub async fn load_config(path: &str) -> Result<SessionConfig> {
    let content = tokio::fs::read_to_string(path).await?;
    let config: SessionConfig = toml::from_str(&content)?;
    Ok(config)
}

pub async fn save_config(path: &str, config: &SessionConfig) -> Result<()> {
    let content = toml::to_string_pretty(config)?;
    tokio::fs::write(path, content).await?;
    Ok(())
}
```

---

## Part 12: Logging and Observability

### Structured Logging

```rust
use tracing::{info, warn, error, debug, span, Level};

pub async fn compact_session(session_id: &str) -> Result<()> {
    let span = span!(Level::INFO, "compact_session", session_id = %session_id);
    let _enter = span.enter();
    
    info!("Starting session compaction");
    
    let pruned = prune_session(session_id).await?;
    info!(
        tokens_saved = pruned.tokens_saved,
        parts_pruned = pruned.parts_pruned,
        "Pruning complete"
    );
    
    if pruned.tokens_saved < PRUNE_MINIMUM {
        info!("Pruning insufficient, starting summarization");
        let summary = summarize_session(session_id).await?;
        info!(summary_length = summary.len(), "Summarization complete");
    }
    
    info!("Session compaction complete");
    Ok(())
}
```

### Metrics Collection

```rust
use prometheus::{Counter, Histogram, Registry};

pub struct SessionMetrics {
    pub compactions_total: Counter,
    pub tokens_saved_total: Counter,
    pub compaction_duration: Histogram,
}

impl SessionMetrics {
    pub fn new(registry: &Registry) -> Result<Self> {
        Ok(Self {
            compactions_total: Counter::new("ricecoder_compactions_total", "Total compactions")?,
            tokens_saved_total: Counter::new("ricecoder_tokens_saved_total", "Total tokens saved")?,
            compaction_duration: Histogram::new("ricecoder_compaction_duration_seconds", "Compaction duration")?,
        })
    }
    
    pub async fn record_compaction<F, T>(&self, f: F) -> Result<T>
    where
        F: std::future::Future<Output = Result<T>>,
    {
        let timer = self.compaction_duration.start_timer();
        let result = f.await?;
        timer.observe_duration();
        self.compactions_total.inc();
        Ok(result)
    }
}
```

---

## Part 13: Integration with RiceCoder Crates

### Session Crate Integration

```rust
// ricecoder-session/src/lib.rs
pub mod compaction;
pub mod message;
pub mod storage;

pub use compaction::SessionCompaction;
pub use message::{Message, MessagePart, MessageRole};
pub use storage::SessionStorage;

pub struct Session {
    id: String,
    storage: Arc<SessionStorage>,
    compaction: SessionCompaction,
}

impl Session {
    pub async fn new(id: String, storage: Arc<SessionStorage>) -> Result<Self> {
        Ok(Self {
            id,
            storage,
            compaction: SessionCompaction::new(),
        })
    }
    
    pub async fn add_message(&mut self, role: MessageRole, content: &str) -> Result<Message> {
        let msg = Message::new(self.id.clone(), role, content);
        self.storage.save(&msg).await?;
        Ok(msg)
    }
    
    pub async fn compact(&mut self) -> Result<()> {
        self.compaction.process(&self.id, &self.storage).await
    }
}
```

### Tools Crate Integration

```rust
// ricecoder-tools/src/lib.rs
pub mod registry;
pub mod executor;
pub mod bash;
pub mod edit;
pub mod read;

pub use registry::ToolRegistry;
pub use executor::ToolExecutor;

pub struct ToolManager {
    registry: ToolRegistry,
    executor: ToolExecutor,
}

impl ToolManager {
    pub async fn execute(
        &self,
        tool_id: &str,
        args: serde_json::Value,
    ) -> Result<ToolOutput> {
        self.executor.execute(tool_id, args, &self.registry).await
    }
}
```

### Agents Crate Integration

```rust
// ricecoder-agents/src/lib.rs
pub mod agent;
pub mod permissions;

pub use agent::Agent;
pub use permissions::AgentPermissions;

pub struct AgentManager {
    current_agent: Agent,
}

impl AgentManager {
    pub fn switch_agent(&mut self, agent: Agent) {
        self.current_agent = agent;
    }
    
    pub fn permissions(&self) -> &AgentPermissions {
        self.current_agent.permissions()
    }
}
```

---

## Part 14: Testing Strategy

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_levenshtein_distance() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("", "abc"), 3);
        assert_eq!(levenshtein("abc", "abc"), 0);
    }
    
    #[test]
    fn test_token_counter() {
        let mut counter = TokenCounter::default();
        counter.add_input("Hello world");
        assert!(counter.total() > 0);
    }
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_session_workflow() {
    let session = Session::new("test".to_string()).await.unwrap();
    
    // Add messages
    session.add_message(MessageRole::User, "Hello").await.unwrap();
    session.add_message(MessageRole::Assistant, "Hi there!").await.unwrap();
    
    // Verify messages
    let messages = session.get_messages().await.unwrap();
    assert_eq!(messages.len(), 2);
}
```

### Property-Based Tests

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_levenshtein_symmetric(a in ".*", b in ".*") {
        assert_eq!(levenshtein(&a, &b), levenshtein(&b, &a));
    }
    
    #[test]
    fn test_token_count_positive(text in ".*") {
        let count = TokenEstimator::estimate(&text);
        assert!(count >= 0);
    }
}
```

---

## Part 15: Deployment and Monitoring

### Health Checks

```rust
pub async fn health_check(session: &Session) -> Result<HealthStatus> {
    Ok(HealthStatus {
        session_id: session.id.clone(),
        message_count: session.message_count().await?,
        token_usage: session.token_usage().await?,
        last_compaction: session.last_compaction_time().await?,
        is_healthy: session.is_healthy().await?,
    })
}
```

### Graceful Shutdown

```rust
pub async fn shutdown_gracefully(session: &mut Session) -> Result<()> {
    // Save session state
    session.save().await?;
    
    // Flush logs
    tracing::info!("Shutting down gracefully");
    
    // Close connections
    session.close().await?;
    
    Ok(())
}
```

---

*This comprehensive guide provides the technical foundation for implementing RiceCoder's advanced features in Rust, based on OpenCode's proven algorithms and patterns.*
