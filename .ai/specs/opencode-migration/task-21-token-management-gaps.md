# Task 21: Token Management - Gap Analysis

**Status**: 🔄 NEEDS FAITHFUL TRANSLATION  
**Source**: OpenCode `compaction.ts`, `summary.ts`, `util/token.ts`  
**Target**: RiceCoder `ricecoder-sessions/src/token_estimator.rs`  
**Completion**: 0/8 subtasks

---

## Phase 1: Source Analysis ✅ COMPLETE

### OpenCode Token Management Architecture

#### **Token Estimation** (`util/token.ts`)
```typescript
const CHARS_PER_TOKEN = 4
export function estimate(input: string) {
  return Math.max(0, Math.round((input || "").length / CHARS_PER_TOKEN))
}
```
- Simple 4:1 character-to-token ratio
- Fast heuristic without tokenizer overhead
- Used for quick checks before expensive operations

#### **Compaction System** (`session/compaction.ts`)

**Constants**:
```typescript
PRUNE_MINIMUM = 20_000      // Min tokens to trigger pruning
PRUNE_PROTECT = 40_000      // Token threshold for protection
OUTPUT_TOKEN_MAX = 32_000   // Max output tokens (configurable)
PRUNE_PROTECTED_TOOLS = ["skill"]  // Never prune these tools
```

**Overflow Detection** (lines 30-38):
```typescript
export function isOverflow(input: { tokens, model }) {
  if (Flag.OPENCODE_DISABLE_AUTOCOMPACT) return false
  const context = input.model.limit.context
  if (context === 0) return false
  const count = input.tokens.input + input.tokens.cache.read + input.tokens.output
  const output = Math.min(input.model.limit.output, OUTPUT_TOKEN_MAX) || OUTPUT_TOKEN_MAX
  const usable = context - output
  return count > usable
}
```

**Pruning Algorithm** (lines 48-88):
- Iterates backwards through messages
- Protects last 2 turns (turns < 2 → skip)
- Stops at compaction boundary (summary message)
- Accumulates tokens from tool outputs
- Once PRUNE_PROTECT (40k) tokens accumulated:
  - Mark older tool outputs as compacted
  - Only executes if total pruned > PRUNE_MINIMUM (20k)
- Protected tools (e.g., "skill") never pruned

**Compaction Process** (lines 90-191):
- Creates assistant message with `summary: true`
- Uses "compaction" agent (special model)
- Default prompt: "Provide detailed prompt for continuing conversation..."
- Plugin hook: `experimental.session.compacting` for custom context/prompt
- Auto-continue if result is "continue" AND auto=true

#### **Token Budget Management** (`provider/transform.ts`)

```typescript
function maxOutputTokens(npm, options, modelLimit, globalLimit) {
  const modelCap = modelLimit || globalLimit
  const standardLimit = Math.min(modelCap, globalLimit)
  
  // Anthropic thinking token reservation
  if (npm === "@ai-sdk/anthropic") {
    const budgetTokens = options?.thinking?.budgetTokens || 0
    const enabled = options?.thinking?.type === "enabled"
    if (enabled && budgetTokens > 0) {
      if (budgetTokens + standardLimit <= modelCap) {
        return standardLimit
      }
      return modelCap - budgetTokens
    }
  }
  return standardLimit
}
```

#### **Token Usage Tracking** (`session/index.ts`)

**Structure**:
```typescript
tokens: {
  input: number,
  output: number,
  reasoning: number,
  cache: {
    read: number,
    write: number
  }
}
```

**Normalization** (handles provider differences):
```typescript
const cachedInputTokens = usage.cachedInputTokens ?? 0
const adjustedInputTokens = excludesCachedTokens
  ? usage.inputTokens
  : usage.inputTokens - cachedInputTokens

return {
  input: safe(adjustedInputTokens),
  output: safe(usage.outputTokens ?? 0),
  reasoning: safe(usage.reasoningTokens ?? 0),
  cache: {
    read: safe(cachedInputTokens),
    write: safe(cacheCreationInputTokens ?? 0)
  }
}
```

#### **Message Summarization** (`session/summary.ts`)

**Session Summary** (lines 37-62):
- Computes diff from message patches
- Counts additions/deletions/files changed
- Stores in session.summary

**Message Summary** (lines 64-154):
- Generates title for user message (first text part)
- Generates body summary if message finished
- Prunes tool outputs before summarization
- Uses "summary" agent with small model

---

## Phase 2: RiceCoder Target Analysis ✅ COMPLETE

### Current Implementation (`token_estimator.rs`)

**Existing Features**:
- ✅ TokenEstimator with tiktoken-rs integration
- ✅ Per-model pricing (ModelPricing struct)
- ✅ TokenUsage tracking
- ✅ TokenUsageTracker for accumulation
- ✅ TokenLimitStatus enum
- ✅ estimate_tokens() method

**Missing Features**:
- ❌ Compaction/pruning logic
- ❌ Overflow detection
- ❌ Protected tool list
- ❌ Auto-compaction triggers
- ❌ Message summarization
- ❌ Cache token tracking (read/write)
- ❌ Reasoning token tracking
- ❌ Provider-specific normalization
- ❌ Budget reservation (thinking tokens)

---

## Phase 3: Gap Documentation

### TOKEN-001: Cache Token Tracking [CRITICAL]

**OpenCode**: Tracks cache.read and cache.write separately  
**RiceCoder**: No cache token tracking  
**Impact**: Cannot optimize for prompt caching costs

**Fix Required**:
```rust
// token_estimator.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input: usize,
    pub output: usize,
    pub reasoning: usize,  // NEW
    pub cache: CacheTokens,  // NEW
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheTokens {
    pub read: usize,   // Tokens read from cache
    pub write: usize,  // Tokens written to cache
}

impl TokenUsage {
    pub fn total(&self) -> usize {
        self.input + self.cache.read + self.output + self.reasoning
    }
    
    pub fn total_input_equivalent(&self) -> usize {
        self.input + self.cache.read  // Cache reads count as input
    }
}
```

### TOKEN-002: Overflow Detection [CRITICAL]

**OpenCode**: `isOverflow({ tokens, model })` checks context window  
**RiceCoder**: No overflow detection  
**Impact**: No automatic compaction triggers

**Fix Required**:
```rust
// models.rs
pub struct ModelLimits {
    pub context: usize,    // Total context window
    pub output: usize,     // Max output tokens
}

// token_estimator.rs
pub const OUTPUT_TOKEN_MAX: usize = 32_000;

impl TokenEstimator {
    pub fn is_overflow(
        &self,
        usage: &TokenUsage,
        model_limits: &ModelLimits,
    ) -> bool {
        if model_limits.context == 0 {
            return false;  // No limit
        }
        
        let count = usage.input + usage.cache.read + usage.output;
        let output_limit = model_limits.output.min(OUTPUT_TOKEN_MAX);
        let usable = model_limits.context.saturating_sub(output_limit);
        
        count > usable
    }
}
```

### TOKEN-003: Pruning System [HIGH]

**OpenCode**: Prunes old tool outputs when > 40k tokens accumulated  
**RiceCoder**: No pruning  
**Impact**: Cannot reclaim tokens from old messages

**Fix Required**:
```rust
// Create new file: src/compaction.rs

pub const PRUNE_MINIMUM: usize = 20_000;
pub const PRUNE_PROTECT: usize = 40_000;
pub const PRUNE_PROTECTED_TOOLS: &[&str] = &["skill"];

pub struct CompactionManager {
    token_estimator: TokenEstimator,
}

impl CompactionManager {
    pub async fn prune(&self, session_id: &str) -> SessionResult<usize> {
        let msgs = Session::messages(session_id).await?;
        let mut total = 0;
        let mut pruned = 0;
        let mut to_prune = Vec::new();
        let mut turns = 0;
        
        // Iterate backwards
        for msg in msgs.iter().rev() {
            if msg.role == MessageRole::User {
                turns += 1;
            }
            if turns < 2 {
                continue;  // Protect recent 2 turns
            }
            
            // Stop at compaction boundary
            if msg.role == MessageRole::Assistant && msg.metadata.summary {
                break;
            }
            
            // Find tool outputs
            for part in msg.parts.iter().rev() {
                if let MessagePart::Tool { tool, state, .. } = part {
                    if PRUNE_PROTECTED_TOOLS.contains(&tool.as_str()) {
                        continue;
                    }
                    
                    if let ToolState::Completed { output, time, .. } = state {
                        if time.compacted.is_some() {
                            break;  // Already compacted
                        }
                        
                        let estimate = self.token_estimator.estimate(output);
                        total += estimate;
                        
                        if total > PRUNE_PROTECT {
                            pruned += estimate;
                            to_prune.push((msg.id.clone(), part.id.clone()));
                        }
                    }
                }
            }
        }
        
        // Only prune if significant savings
        if pruned > PRUNE_MINIMUM {
            for (msg_id, part_id) in to_prune {
                Session::mark_part_compacted(&msg_id, &part_id).await?;
            }
        }
        
        Ok(pruned)
    }
}
```

### TOKEN-004: Auto-Compaction [HIGH]

**OpenCode**: Automatically triggers compaction when overflow detected  
**RiceCoder**: No auto-compaction  
**Impact**: Manual intervention required

**Fix Required**:
```rust
// compaction.rs
impl CompactionManager {
    pub async fn auto_compact(
        &self,
        session_id: &str,
        usage: &TokenUsage,
        model_limits: &ModelLimits,
    ) -> SessionResult<bool> {
        if !self.token_estimator.is_overflow(usage, model_limits) {
            return Ok(false);  // No overflow
        }
        
        // Try pruning first
        let pruned = self.prune(session_id).await?;
        if pruned > PRUNE_MINIMUM {
            return Ok(true);  // Pruning was enough
        }
        
        // Create compaction message
        self.create_compaction(session_id).await?;
        Ok(true)
    }
    
    async fn create_compaction(&self, session_id: &str) -> SessionResult<()> {
        // Create assistant message with summary: true
        // Trigger compaction agent
        // Generate summary prompt
        Ok(())
    }
}
```

### TOKEN-005: Message Summarization [MEDIUM]

**OpenCode**: Generates title and body summaries for messages  
**RiceCoder**: No summarization  
**Impact**: No message previews

**Fix Required**:
```rust
// Create new file: src/summary.rs

pub struct SummaryGenerator {
    token_estimator: TokenEstimator,
}

impl SummaryGenerator {
    pub async fn summarize_message(
        &self,
        message_id: &str,
        session_id: &str,
    ) -> SessionResult<()> {
        let messages = Session::messages_for_message(message_id).await?;
        
        // Generate title from first text part
        if let Some(title) = self.generate_title(&messages).await? {
            Session::update_message_title(message_id, &title).await?;
        }
        
        // Generate body summary if finished
        if self.is_finished(&messages) {
            if let Some(body) = self.generate_body(&messages).await? {
                Session::update_message_summary(message_id, &body).await?;
            }
        }
        
        // Compute file diffs
        let diffs = self.compute_diffs(&messages).await?;
        Session::update_message_diffs(message_id, &diffs).await?;
        
        Ok(())
    }
    
    async fn generate_title(&self, messages: &[Message]) -> SessionResult<Option<String>> {
        // Use small model to generate title
        // Return 1-line summary
        Ok(None)
    }
    
    async fn generate_body(&self, messages: &[Message]) -> SessionResult<Option<String>> {
        // Prune tool outputs
        // Use summary agent
        // Return detailed summary
        Ok(None)
    }
}
```

### TOKEN-006: Reasoning Token Tracking [MEDIUM]

**OpenCode**: Tracks reasoning tokens separately (for o1, o3 models)  
**RiceCoder**: No reasoning token field  
**Impact**: Cannot track extended thinking costs

**Fix Required**: See TOKEN-001 (already includes reasoning field)

### TOKEN-007: Provider Normalization [MEDIUM]

**OpenCode**: Normalizes token counts across providers  
**RiceCoder**: Assumes consistent format  
**Impact**: Inaccurate tracking for some providers

**Fix Required**:
```rust
// token_estimator.rs
pub struct ProviderUsageNormalizer;

impl ProviderUsageNormalizer {
    pub fn normalize(
        provider: &str,
        raw_usage: RawUsage,
    ) -> TokenUsage {
        let cached_input = raw_usage.cached_input_tokens.unwrap_or(0);
        
        let adjusted_input = if raw_usage.excludes_cached_tokens {
            raw_usage.input_tokens
        } else {
            raw_usage.input_tokens.saturating_sub(cached_input)
        };
        
        TokenUsage {
            input: adjusted_input,
            output: raw_usage.output_tokens,
            reasoning: raw_usage.reasoning_tokens.unwrap_or(0),
            cache: CacheTokens {
                read: cached_input,
                write: raw_usage.cache_creation_tokens.unwrap_or(0),
            },
        }
    }
}

pub struct RawUsage {
    pub input_tokens: usize,
    pub output_tokens: usize,
    pub reasoning_tokens: Option<usize>,
    pub cached_input_tokens: Option<usize>,
    pub cache_creation_tokens: Option<usize>,
    pub excludes_cached_tokens: bool,  // Provider-specific
}
```

### TOKEN-008: Budget Reservation [LOW]

**OpenCode**: Reserves tokens for extended thinking (Anthropic)  
**RiceCoder**: No budget reservation  
**Impact**: May exceed limits with thinking-enabled models

**Fix Required**:
```rust
// token_estimator.rs
pub struct TokenBudget {
    pub model_cap: usize,
    pub global_limit: usize,
    pub thinking_budget: Option<usize>,
}

impl TokenBudget {
    pub fn max_output_tokens(&self, provider: &str) -> usize {
        let standard_limit = self.model_cap.min(self.global_limit);
        
        // Anthropic thinking token reservation
        if provider == "anthropic" {
            if let Some(thinking_tokens) = self.thinking_budget {
                if thinking_tokens + standard_limit <= self.model_cap {
                    return standard_limit;
                }
                return self.model_cap.saturating_sub(thinking_tokens);
            }
        }
        
        standard_limit
    }
}
```

---

## Phase 4: Implementation Plan

### Files to Create

1. **`src/compaction.rs`** (400 lines) - NEW
   - CompactionManager struct
   - Pruning algorithm
   - Auto-compaction triggers
   - Protected tools list

2. **`src/summary.rs`** (300 lines) - NEW
   - SummaryGenerator struct
   - Title generation
   - Body summarization
   - Diff computation

### Files to Modify

1. **`src/token_estimator.rs`**
   - Add `reasoning` field to TokenUsage
   - Add `CacheTokens` struct
   - Add `is_overflow()` method
   - Add `ProviderUsageNormalizer`
   - Add `TokenBudget` struct
   - Add OUTPUT_TOKEN_MAX constant

2. **`src/models.rs`**
   - Add `summary` field to MessageMetadata
   - Add `compacted` timestamp to CompletedTime
   - Add ModelLimits struct

3. **`src/lib.rs`**
   - Export compaction module
   - Export summary module
   - Export CompactionManager, SummaryGenerator

### Verification Steps

- [ ] Cache token tracking works (read/write)
- [ ] Reasoning token tracking works
- [ ] Overflow detection works
- [ ] Pruning removes old tool outputs
- [ ] Protected tools not pruned
- [ ] Auto-compaction triggers on overflow
- [ ] Message summarization works
- [ ] Provider normalization works
- [ ] Budget reservation works (Anthropic thinking)
- [ ] cargo check passes
- [ ] cargo test passes

---

## Summary

**Total Gaps**: 8  
**Critical**: 2 (TOKEN-001, TOKEN-002)  
**High**: 2 (TOKEN-003, TOKEN-004)  
**Medium**: 3 (TOKEN-005, TOKEN-006, TOKEN-007)  
**Low**: 1 (TOKEN-008)  

**Estimated Effort**: 10-15 hours  
**Lines of Code**: ~800 new + ~150 modified

**Next Steps**:
1. Add cache and reasoning fields to TokenUsage
2. Implement overflow detection
3. Create CompactionManager with pruning
4. Add auto-compaction triggers
5. Create SummaryGenerator
6. Add provider normalization
7. Add budget reservation
8. Run tests and verify parity
