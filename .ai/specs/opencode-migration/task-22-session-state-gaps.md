# Task 22: Session State - Gap Analysis

**Status**: 🔄 NEEDS FAITHFUL TRANSLATION  
**Source**: OpenCode `status.ts`, `retry.ts`, `revert.ts`  
**Target**: RiceCoder `ricecoder-sessions/src/runtime_state.rs`, `retry_policy.rs`, `snapshot.rs`  
**Completion**: 0/7 subtasks

---

## Phase 1: Source Analysis ✅ COMPLETE

### OpenCode Session State Management

#### **Status System** (`session/status.ts:6-25`)

```typescript
export const Info = z.union([
  z.object({
    type: z.literal("idle"),
  }),
  z.object({
    type: z.literal("retry"),
    attempt: z.number(),
    message: z.string(),
    next: z.number(),  // Timestamp in milliseconds
  }),
  z.object({
    type: z.literal("busy"),
  }),
])
```

**State Management** (lines 44-76):
```typescript
const state = Instance.state(() => {
  const data: Record<string, Info> = {}
  return data
})

export function get(sessionID: string) {
  return state()[sessionID] ?? { type: "idle" }
}

export function set(sessionID: string, status: Info) {
  Bus.publish(Event.Status, { sessionID, status })
  if (status.type === "idle") {
    // Deprecated event
    Bus.publish(Event.Idle, { sessionID })
    delete state()[sessionID]  // Remove idle entries to save memory
    return
  }
  state()[sessionID] = status
}
```

**Key Features**:
- In-memory state (not persisted)
- Auto-removes idle entries
- Event publishing for TUI updates
- Deprecated `session.idle` event for backward compatibility

#### **Retry System** (`session/retry.ts`)

**Constants** (lines 5-7):
```typescript
RETRY_INITIAL_DELAY = 2000        // 2 seconds
RETRY_BACKOFF_FACTOR = 2          // Exponential backoff
RETRY_MAX_DELAY_NO_HEADERS = 30_000  // 30 seconds
```

**Delay Calculation** (lines 23-54):
```typescript
export function delay(attempt: number, error?: MessageV2.APIError) {
  if (error) {
    const headers = error.data.responseHeaders
    if (headers) {
      // 1. Check retry-after-ms header (milliseconds)
      const retryAfterMs = headers["retry-after-ms"]
      if (retryAfterMs) {
        return Number.parseFloat(retryAfterMs)
      }
      
      // 2. Check retry-after header (seconds or HTTP date)
      const retryAfter = headers["retry-after"]
      if (retryAfter) {
        // Try parsing as seconds
        const parsedSeconds = Number.parseFloat(retryAfter)
        if (!Number.isNaN(parsedSeconds)) {
          return Math.ceil(parsedSeconds * 1000)
        }
        // Try parsing as HTTP date
        const parsed = Date.parse(retryAfter) - Date.now()
        if (!Number.isNaN(parsed) && parsed > 0) {
          return Math.ceil(parsed)
        }
      }
      
      // 3. Headers present but unusable: exponential backoff
      return RETRY_INITIAL_DELAY * Math.pow(RETRY_BACKOFF_FACTOR, attempt - 1)
    }
  }
  
  // 4. No headers: capped exponential backoff
  return Math.min(
    RETRY_INITIAL_DELAY * Math.pow(RETRY_BACKOFF_FACTOR, attempt - 1),
    RETRY_MAX_DELAY_NO_HEADERS
  )
}
```

**Retryable Detection** (lines 56-85):
```typescript
export function retryable(error: ReturnType<NamedError["toObject"]>) {
  if (MessageV2.APIError.isInstance(error)) {
    if (!error.data.isRetryable) return undefined
    return error.data.message.includes("Overloaded") 
      ? "Provider is overloaded" 
      : error.data.message
  }
  
  // Parse JSON error messages for known patterns
  if (typeof error.data?.message === "string") {
    const json = JSON.parse(error.data.message)
    if (json.type === "error" && json.error?.type === "too_many_requests") {
      return "Too Many Requests"
    }
    if (json.code.includes("exhausted") || json.code.includes("unavailable")) {
      return "Provider is overloaded"
    }
    if (json.error?.code?.includes("rate_limit")) {
      return "Rate Limited"
    }
    if (json.error?.message?.includes("no_kv_space") ||
        json.type === "error" && json.error?.type === "server_error") {
      return "Provider Server Error"
    }
  }
  
  return undefined
}
```

**Sleep Helper** (lines 9-21):
```typescript
export async function sleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    const timeout = setTimeout(resolve, ms)
    signal.addEventListener('abort', () => {
      clearTimeout(timeout)
      reject(new DOMException("Aborted", "AbortError"))
    }, { once: true })
  })
}
```

#### **Revert System** (`session/revert.ts`)

**Revert Input** (lines 15-20):
```typescript
export const RevertInput = z.object({
  sessionID: Identifier.schema("session"),
  messageID: Identifier.schema("message"),
  partID: Identifier.schema("part").optional(),
})
```

**Revert Algorithm** (lines 22-65):
```typescript
export async function revert(input: RevertInput) {
  SessionPrompt.assertNotBusy(input.sessionID)
  const all = await Session.messages({ sessionID: input.sessionID })
  let lastUser: MessageV2.User | undefined
  const session = await Session.get(input.sessionID)
  
  let revert: Session.Info["revert"]
  const patches: Snapshot.Patch[] = []
  
  for (const msg of all) {
    if (msg.info.role === "user") lastUser = msg.info
    const remaining = []
    
    for (const part of msg.parts) {
      if (revert) {
        // Already reverting: collect patches
        if (part.type === "patch") {
          patches.push(part)
        }
        continue
      }
      
      if (!revert) {
        // Check if this is the revert point
        if ((msg.info.id === input.messageID && !input.partID) || 
            part.id === input.partID) {
          // Determine revert target
          const partID = remaining.some(item => 
            ["text", "tool"].includes(item.type)
          ) ? input.partID : undefined
          
          revert = {
            messageID: !partID && lastUser ? lastUser.id : msg.info.id,
            partID,
          }
        }
        remaining.push(part)
      }
    }
  }
  
  if (revert) {
    // Save snapshot before reverting
    revert.snapshot = session.revert?.snapshot ?? (await Snapshot.track())
    
    // Revert files
    await Snapshot.revert(patches)
    
    // Compute diff
    if (revert.snapshot) {
      revert.diff = await Snapshot.diff(revert.snapshot)
    }
    
    return Session.update(input.sessionID, (draft) => {
      draft.revert = revert
    })
  }
  return session
}
```

**Cleanup** (lines 79-107):
```typescript
export async function cleanup(session: Session.Info) {
  if (!session.revert) return
  
  const sessionID = session.id
  let msgs = await Session.messages({ sessionID })
  const messageID = session.revert.messageID
  
  // Split messages at revert point
  const [preserve, remove] = splitWhen(msgs, (x) => x.info.id === messageID)
  msgs = preserve
  
  // Remove messages after revert point
  for (const msg of remove) {
    await Storage.remove(["message", sessionID, msg.info.id])
    await Bus.publish(MessageV2.Event.Removed, { sessionID, messageID: msg.info.id })
  }
  
  // If reverting to partial message, remove parts
  const last = preserve.at(-1)
  if (session.revert.partID && last) {
    const partID = session.revert.partID
    const [preserveParts, removeParts] = splitWhen(last.parts, (x) => x.id === partID)
    last.parts = preserveParts
    
    for (const part of removeParts) {
      await Storage.remove(["part", last.info.id, part.id])
      await Bus.publish(MessageV2.Event.PartRemoved, {
        sessionID, messageID: last.info.id, partID: part.id
      })
    }
  }
  
  await Session.update(sessionID, (draft) => {
    draft.revert = undefined
  })
}
```

---

## Phase 2: RiceCoder Target Analysis ✅ COMPLETE

### Current Implementation

**Files Analyzed**:
- ✅ `runtime_state.rs` (231 lines) - Status enum and manager
- ✅ `retry_policy.rs` (244 lines) - Retry logic with header parsing
- ✅ `snapshot.rs` (635 lines) - Git-based snapshots

**Existing Features**:
- ✅ RuntimeStatus enum (Idle, Busy, Retry)
- ✅ RuntimeStateManager with event publishing
- ✅ RetryPolicy with exponential backoff
- ✅ Header parsing (retry-after-ms, retry-after)
- ✅ SnapshotManager (track, patch, restore, revert, diff)

**Missing Features**:
- ❌ Busy assertion helper (assertNotBusy)
- ❌ Deprecated event compatibility
- ❌ Retryable error detection patterns
- ❌ Revert state storage in Session
- ❌ Revert cleanup (message/part removal)
- ❌ Snapshot integration with revert

---

## Phase 3: Gap Documentation

### STATE-001: Busy Assertion Helper [MEDIUM]

**OpenCode**: `SessionPrompt.assertNotBusy(sessionID)` throws if busy  
**RiceCoder**: Has `assert_not_busy()` but not exported publicly  
**Impact**: Cannot enforce busy check before operations

**Fix Required**:
```rust
// runtime_state.rs already has this, just needs public re-export

// lib.rs
pub use runtime_state::RuntimeStateManager;

// Usage in revert.rs:
pub async fn revert(input: RevertInput) -> SessionResult<Session> {
    let state_mgr = RuntimeStateManager::new();
    state_mgr.assert_not_busy(&input.session_id)?;
    // ... rest of implementation
}
```

**Status**: ✅ Already implemented, just needs wiring

### STATE-002: Revert State Storage [HIGH]

**OpenCode**: Session has `revert` field with messageID, partID, snapshot, diff  
**RiceCoder**: No revert state in Session  
**Impact**: Cannot track revert operation state

**Fix Required**:
```rust
// models.rs
pub struct Session {
    // ... existing fields
    pub revert: Option<RevertState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevertState {
    /// Message ID to revert to
    pub message_id: String,
    
    /// Optional part ID (for partial message revert)
    pub part_id: Option<String>,
    
    /// Snapshot hash before revert
    pub snapshot: Option<String>,
    
    /// File diffs from revert
    pub diff: Option<Vec<FileDiff>>,
}
```

### STATE-003: Revert Implementation [HIGH]

**OpenCode**: `SessionRevert.revert()` and `SessionRevert.cleanup()`  
**RiceCoder**: Snapshot exists but no revert coordination  
**Impact**: Cannot revert sessions to previous states

**Fix Required**:
```rust
// Create new file: src/revert.rs

use crate::{
    models::{Session, Message, MessagePart, MessageRole, RevertState},
    snapshot::{SnapshotManager, SnapshotPatch, FileDiff},
    runtime_state::RuntimeStateManager,
    error::{SessionError, SessionResult},
};

pub struct SessionRevert {
    snapshot_mgr: SnapshotManager,
    state_mgr: RuntimeStateManager,
}

impl SessionRevert {
    pub async fn revert(
        &self,
        session_id: &str,
        message_id: &str,
        part_id: Option<&str>,
    ) -> SessionResult<Session> {
        // Assert not busy
        self.state_mgr.assert_not_busy(session_id)?;
        
        // Load all messages
        let all_messages = Session::messages(session_id).await?;
        let mut session = Session::get(session_id).await?;
        
        let mut revert_state: Option<RevertState> = None;
        let mut patches: Vec<SnapshotPatch> = Vec::new();
        let mut last_user_id: Option<String> = None;
        
        // Find revert point and collect patches
        for msg in &all_messages {
            if msg.role == MessageRole::User {
                last_user_id = Some(msg.id.clone());
            }
            
            let mut remaining_parts = Vec::new();
            
            for part in &msg.parts {
                if revert_state.is_some() {
                    // Already reverting: collect patches
                    if let MessagePart::Patch { hash, files, .. } = part {
                        patches.push(SnapshotPatch {
                            hash: hash.clone(),
                            files: files.iter().map(PathBuf::from).collect(),
                        });
                    }
                    continue;
                }
                
                // Check if this is the revert point
                let is_revert_point = (msg.id == message_id && part_id.is_none()) ||
                    part_id.map_or(false, |pid| part.id() == pid);
                
                if is_revert_point {
                    // Determine target message ID
                    let has_useful_parts = remaining_parts.iter()
                        .any(|p| matches!(p, MessagePart::Text { .. } | MessagePart::Tool { .. }));
                    
                    let target_msg_id = if !has_useful_parts && last_user_id.is_some() {
                        last_user_id.clone().unwrap()
                    } else {
                        msg.id.clone()
                    };
                    
                    revert_state = Some(RevertState {
                        message_id: target_msg_id,
                        part_id: if has_useful_parts { part_id.map(String::from) } else { None },
                        snapshot: None,
                        diff: None,
                    });
                }
                
                remaining_parts.push(part.clone());
            }
        }
        
        if let Some(mut revert) = revert_state {
            // Save snapshot before reverting
            let snapshot = if let Some(existing) = &session.revert {
                existing.snapshot.clone()
            } else {
                self.snapshot_mgr.track().await?
            };
            
            revert.snapshot = snapshot.clone();
            
            // Revert files
            self.snapshot_mgr.revert(&patches).await?;
            
            // Compute diff
            if let Some(snap_hash) = &snapshot {
                revert.diff = Some(self.snapshot_mgr.diff(snap_hash).await?);
            }
            
            // Update session
            session.revert = Some(revert);
            Session::save(&session).await?;
        }
        
        Ok(session)
    }
    
    pub async fn cleanup(&self, session: &Session) -> SessionResult<()> {
        let Some(revert) = &session.revert else {
            return Ok(());
        };
        
        let session_id = &session.id;
        let messages = Session::messages(session_id).await?;
        
        // Split messages at revert point
        let revert_index = messages.iter()
            .position(|m| m.id == revert.message_id)
            .ok_or_else(|| SessionError::Invalid("Revert message not found".into()))?;
        
        let (preserve, remove) = messages.split_at(revert_index + 1);
        
        // Remove messages after revert point
        for msg in remove {
            Session::remove_message(session_id, &msg.id).await?;
            // TODO: Publish MessageRemoved event
        }
        
        // Handle partial message revert
        if let Some(part_id) = &revert.part_id {
            if let Some(last_msg) = preserve.last() {
                let part_index = last_msg.parts.iter()
                    .position(|p| p.id() == part_id)
                    .ok_or_else(|| SessionError::Invalid("Revert part not found".into()))?;
                
                // Remove parts after revert point
                for part in &last_msg.parts[part_index + 1..] {
                    Session::remove_part(&last_msg.id, part.id()).await?;
                    // TODO: Publish PartRemoved event
                }
            }
        }
        
        // Clear revert state
        Session::update(session_id, |draft| {
            draft.revert = None;
        }).await?;
        
        Ok(())
    }
}
```

### STATE-004: Retryable Error Patterns [MEDIUM]

**OpenCode**: `SessionRetry.retryable()` parses error JSON for patterns  
**RiceCoder**: Has `is_retryable()` but only checks message strings  
**Impact**: May not detect all retryable errors

**Fix Required**:
```rust
// retry_policy.rs
impl RetryPolicy {
    pub fn is_retryable(&self, error_message: &str) -> Option<String> {
        let message_lower = error_message.to_lowercase();
        
        // Try parsing as JSON first
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(error_message) {
            // Check for too_many_requests
            if json.get("type").and_then(|t| t.as_str()) == Some("error") {
                if let Some(error_type) = json.get("error")
                    .and_then(|e| e.get("type"))
                    .and_then(|t| t.as_str()) {
                    if error_type == "too_many_requests" {
                        return Some("Too Many Requests".to_string());
                    }
                    if error_type == "server_error" {
                        return Some("Provider Server Error".to_string());
                    }
                }
            }
            
            // Check for exhausted/unavailable codes
            if let Some(code) = json.get("code").and_then(|c| c.as_str()) {
                if code.contains("exhausted") || code.contains("unavailable") {
                    return Some("Provider is overloaded".to_string());
                }
                if code.contains("rate_limit") {
                    return Some("Rate Limited".to_string());
                }
            }
            
            // Check for no_kv_space
            if let Some(msg) = json.get("error")
                .and_then(|e| e.get("message"))
                .and_then(|m| m.as_str()) {
                if msg.contains("no_kv_space") {
                    return Some("Provider Server Error".to_string());
                }
            }
        }
        
        // Fall back to string matching (existing implementation)
        if message_lower.contains("overloaded") {
            return Some("Provider is overloaded".to_string());
        }
        // ... rest of existing patterns
        
        None
    }
}
```

### STATE-005: Deprecated Event Compatibility [LOW]

**OpenCode**: Publishes `session.idle` event for backward compatibility  
**RiceCoder**: No deprecated event  
**Impact**: None (RiceCoder has no legacy clients)

**Fix Required**: None - skip this gap (no legacy to support)

### STATE-006: Snapshot Diff Integration [MEDIUM]

**OpenCode**: `Snapshot.diff(hash)` returns text diff  
**RiceCoder**: Has `diff()` but returns `String`, not structured  
**Impact**: Revert state already has `diff` field

**Fix Required**: Already implemented in snapshot.rs (lines 283-319)

**Status**: ✅ Already complete

### STATE-007: Message Part ID Access [LOW]

**OpenCode**: All parts have `.id` field  
**RiceCoder**: MessagePart enum variants have optional `id` fields  
**Impact**: Need helper method to access part ID

**Fix Required**:
```rust
// models.rs
impl MessagePart {
    pub fn id(&self) -> &str {
        match self {
            MessagePart::Text { id, .. } => id.as_deref().unwrap_or(""),
            MessagePart::Tool { id, .. } => id.as_deref().unwrap_or(""),
            MessagePart::StepStart { id, .. } => id.as_deref().unwrap_or(""),
            MessagePart::StepFinish { id, .. } => id.as_deref().unwrap_or(""),
            MessagePart::Patch { id, .. } => id.as_deref().unwrap_or(""),
            // ... all variants
            _ => "",
        }
    }
}
```

---

## Phase 4: Implementation Plan

### Files to Create

1. **`src/revert.rs`** (250 lines) - NEW
   - SessionRevert struct
   - revert() method
   - cleanup() method
   - Message/part removal

### Files to Modify

1. **`src/models.rs`**
   - Add `revert` field to Session
   - Add RevertState struct
   - Add MessagePart::id() helper

2. **`src/retry_policy.rs`**
   - Enhance `is_retryable()` with JSON parsing

3. **`src/lib.rs`**
   - Export revert module
   - Export SessionRevert, RevertState

### Verification Steps

- [ ] RuntimeStatus enum matches OpenCode
- [ ] Busy assertion works
- [ ] Retry delay calculation matches OpenCode
- [ ] Header parsing works (retry-after-ms, retry-after)
- [ ] Retryable detection works (all patterns)
- [ ] Revert state stored in Session
- [ ] Revert creates snapshot
- [ ] Revert reverts files
- [ ] Cleanup removes messages/parts
- [ ] cargo check passes
- [ ] cargo test passes

---

## Summary

**Total Gaps**: 7  
**Critical**: 0  
**High**: 2 (STATE-002, STATE-003)  
**Medium**: 3 (STATE-001, STATE-004, STATE-006)  
**Low**: 2 (STATE-005, STATE-007)  

**Already Implemented**: 3/7 (STATE-001 partial, STATE-006, retry system)  
**Need Implementation**: 4/7 (STATE-002, STATE-003, STATE-004, STATE-007)

**Estimated Effort**: 6-8 hours  
**Lines of Code**: ~300 new + ~50 modified

**Next Steps**:
1. Add RevertState to Session model
2. Add MessagePart::id() helper
3. Create SessionRevert module
4. Enhance retryable detection
5. Wire RuntimeStateManager publicly
6. Run tests and verify parity
