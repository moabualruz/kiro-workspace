# OpenCode Permission System - Implementation Reference

## Summary

OpenCode implements a **session-scoped, pattern-matching permission system** with:
- 3 permission levels: `allow`, `ask`, `deny`
- Wildcard pattern matching for bash/skill commands
- Session-based approval caching ("always" response)
- Bus events for UI notification
- Plugin extensibility

## Permission Types

| Type | Tools | Patterns | Description |
|------|-------|----------|-------------|
| `edit` | edit, write, patch | ❌ | File modifications |
| `bash` | bash | ✅ Wildcards | Shell commands |
| `skill` | skill | ✅ Wildcards | Custom skills |
| `webfetch` | webfetch, websearch | ❌ | HTTP requests |
| `doom_loop` | processor | ✅ Tool name | Infinite loop prevention |
| `external_directory` | all file tools | ✅ Paths | Access outside project |

## Rust Implementation

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::oneshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionLevel {
    Allow,
    Ask,
    Deny,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionResponse {
    Once,    // Allow this request only
    Always,  // Cache pattern for session
    Reject,  // Deny and throw error
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionInfo {
    pub id: String,
    pub permission_type: String,
    pub pattern: Option<Vec<String>>,
    pub session_id: String,
    pub message_id: String,
    pub call_id: Option<String>,
    pub title: String,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: i64,
}

pub struct PermissionManager {
    /// Pending permissions awaiting user response
    pending: HashMap<String, HashMap<String, PendingPermission>>,
    /// Approved patterns per session (for "always" responses)
    approved: HashMap<String, HashMap<String, bool>>,
}

struct PendingPermission {
    info: PermissionInfo,
    responder: oneshot::Sender<Result<(), PermissionError>>,
}

impl PermissionManager {
    pub async fn ask(&mut self, input: PermissionRequest) -> Result<(), PermissionError> {
        // 1. Check if already approved via pattern matching
        if self.is_covered(&input.session_id, &input.patterns, &input.permission_type) {
            return Ok(());
        }
        
        // 2. Create pending permission
        let info = PermissionInfo { ... };
        let (tx, rx) = oneshot::channel();
        
        self.pending
            .entry(input.session_id.clone())
            .or_default()
            .insert(info.id.clone(), PendingPermission { info: info.clone(), responder: tx });
        
        // 3. Notify UI via bus
        self.bus.publish(PermissionEvent::Requested(info));
        
        // 4. Wait for user response
        rx.await?
    }
    
    pub fn respond(&mut self, session_id: &str, permission_id: &str, response: PermissionResponse) {
        let pending = self.pending.get_mut(session_id)
            .and_then(|m| m.remove(permission_id));
        
        if let Some(p) = pending {
            match response {
                PermissionResponse::Reject => {
                    let _ = p.responder.send(Err(PermissionError::Rejected));
                }
                PermissionResponse::Once => {
                    let _ = p.responder.send(Ok(()));
                }
                PermissionResponse::Always => {
                    // Cache patterns for future auto-approval
                    let approved = self.approved.entry(session_id.to_string()).or_default();
                    for pattern in p.info.pattern.unwrap_or_default() {
                        approved.insert(pattern, true);
                    }
                    let _ = p.responder.send(Ok(()));
                    
                    // Auto-resolve matching pending permissions
                    self.auto_resolve_matching(session_id);
                }
            }
        }
    }
    
    fn is_covered(&self, session_id: &str, patterns: &[String], perm_type: &str) -> bool {
        let approved = match self.approved.get(session_id) {
            Some(a) => a,
            None => return false,
        };
        
        let keys: Vec<&str> = if patterns.is_empty() {
            vec![perm_type]
        } else {
            patterns.iter().map(|s| s.as_str()).collect()
        };
        
        keys.iter().all(|k| {
            approved.keys().any(|pattern| wildcard_match(k, pattern))
        })
    }
}
```

## Agent Permission Config

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPermissions {
    pub edit: PermissionLevel,
    pub bash: HashMap<String, PermissionLevel>,  // Wildcard patterns
    pub skill: HashMap<String, PermissionLevel>, // Wildcard patterns
    pub webfetch: Option<PermissionLevel>,
    pub doom_loop: Option<PermissionLevel>,
    pub external_directory: Option<PermissionLevel>,
}

impl Default for AgentPermissions {
    fn default() -> Self {
        Self {
            edit: PermissionLevel::Ask,
            bash: [("*".to_string(), PermissionLevel::Ask)].into(),
            skill: [("*".to_string(), PermissionLevel::Ask)].into(),
            webfetch: Some(PermissionLevel::Ask),
            doom_loop: Some(PermissionLevel::Ask),
            external_directory: Some(PermissionLevel::Ask),
        }
    }
}
```

## Tool Integration Pattern

```rust
// In bash tool
async fn execute(&self, params: BashParams, ctx: ToolContext) -> Result<BashOutput> {
    let agent = ctx.agent();
    
    // Check command patterns against agent permissions
    let mut ask_patterns = Vec::new();
    for command in extract_commands(&params.command) {
        match agent.permissions.check_bash(&command) {
            PermissionLevel::Allow => continue,
            PermissionLevel::Deny => return Err(ToolError::PermissionDenied),
            PermissionLevel::Ask => ask_patterns.push(command),
        }
    }
    
    if !ask_patterns.is_empty() {
        ctx.permission_manager.ask(PermissionRequest {
            permission_type: "bash".to_string(),
            patterns: ask_patterns,
            title: params.command.clone(),
            session_id: ctx.session_id.clone(),
            message_id: ctx.message_id.clone(),
            call_id: ctx.call_id.clone(),
            metadata: [("command".to_string(), params.command.clone().into())].into(),
        }).await?;
    }
    
    // Execute command...
}
```

## Files to Create

1. `ricecoder-permissions/src/lib.rs` - Main module
2. `ricecoder-permissions/src/manager.rs` - PermissionManager
3. `ricecoder-permissions/src/types.rs` - Permission types/enums
4. `ricecoder-permissions/src/wildcard.rs` - Pattern matching
5. `ricecoder-permissions/src/events.rs` - Bus events

## Key Integration Points

1. **Tool Context** - Pass PermissionManager reference
2. **Agent Config** - Load permission settings per agent
3. **Bus Events** - Notify UI of permission requests
4. **TUI** - Handle keyboard shortcuts (Enter/A/D/Esc)
5. **Session State** - Store approved patterns per session
