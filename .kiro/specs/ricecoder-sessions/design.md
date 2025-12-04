# Ricecoder Sessions - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

---

## Overview

The Sessions module provides multi-session support with persistence, named sessions, background agents, and session sharing capabilities.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                   Session Manager                            │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Session   │  │   Session   │  │    Background       │ │
│  │   Store     │  │   Router    │  │    Agent Manager    │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   History   │  │   Context   │  │    Share            │ │
│  │   Manager   │  │   Manager   │  │    Service          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

**SessionManager**

- Central coordinator for sessions
- Manages session lifecycle
- Handles session switching

**SessionStore**

- Persists sessions to disk
- Loads sessions on startup
- Handles session cleanup

**SessionRouter**

- Routes messages to sessions
- Manages active session
- Handles session creation

**BackgroundAgentManager**

- Manages background agents
- Handles async tasks
- Reports agent status

**HistoryManager**

- Manages conversation history
- Handles history search
- Manages history limits

**ContextManager**

- Manages session context
- Handles context switching
- Preserves context across restarts

**ShareService**

- Generates shareable links
- Handles session import
- Manages share permissions

## Data Models

```rust
pub struct Session {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub status: SessionStatus,
    pub context: SessionContext,
    pub history: Vec<Message>,
    pub background_agents: Vec<BackgroundAgent>,
}

pub enum SessionStatus {
    Active,
    Paused,
    Archived,
}

pub struct SessionContext {
    pub project_path: Option<PathBuf>,
    pub provider: String,
    pub model: String,
    pub mode: SessionMode,
    pub files: Vec<PathBuf>,
    pub custom: HashMap<String, Value>,
}

pub enum SessionMode {
    Chat,
    Code,
    Vibe,
}

pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub metadata: MessageMetadata,
}

pub enum MessageRole {
    User,
    Assistant,
    System,
}

pub struct MessageMetadata {
    pub tokens: usize,
    pub model: String,
    pub duration: Option<Duration>,
}

pub struct BackgroundAgent {
    pub id: String,
    pub agent_type: String,
    pub status: AgentStatus,
    pub task: Option<AgentTask>,
    pub started_at: DateTime<Utc>,
}

pub enum AgentStatus {
    Running,
    Completed,
    Failed,
    Cancelled,
}

pub struct SessionShare {
    pub id: String,
    pub session_id: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub permissions: SharePermissions,
}

pub struct SharePermissions {
    pub read_only: bool,
    pub include_history: bool,
    pub include_context: bool,
}
```

## Session Persistence

```rust
impl SessionStore {
    pub async fn save(&self, session: &Session) -> Result<(), SessionError> {
        let path = self.session_path(&session.id);
        let data = serde_json::to_string_pretty(session)?;
        fs::write(&path, data)?;
        Ok(())
    }
    
    pub async fn load(&self, id: &str) -> Result<Session, SessionError> {
        let path = self.session_path(id);
        let data = fs::read_to_string(&path)?;
        let session: Session = serde_json::from_str(&data)?;
        Ok(session)
    }
    
    pub async fn list(&self) -> Result<Vec<SessionSummary>, SessionError> {
        let mut sessions = Vec::new();
        for entry in fs::read_dir(&self.sessions_dir)? {
            let entry = entry?;
            if entry.path().extension() == Some("json".as_ref()) {
                let session = self.load_summary(&entry.path())?;
                sessions.push(session);
            }
        }
        Ok(sessions)
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

**Property 1: Session Persistence Round-Trip**

*For any* session, saving to disk and loading SHALL produce an equivalent session with identical context, history, and metadata.
**Validates: Requirements 2.1, 2.2**

**Property 2: History Ordering**

*For any* session history, all messages SHALL be ordered by timestamp in ascending order.
**Validates: Requirements 2.3**

**Property 3: Context Isolation**

*For any* two distinct sessions, modifying the context of one session SHALL NOT affect the context of the other session.
**Validates: Requirements 1.4**

**Property 4: Session Limit Enforcement**

*For any* configured session limit, the SessionManager SHALL reject creation of new sessions when the limit is reached.
**Validates: Requirements 1.1, 1.5**

**Property 5: Message Routing Correctness**

*For any* active session, messages sent to that session SHALL be routed to the correct session and SHALL NOT be routed to other sessions.
**Validates: Requirements 1.2**

**Property 6: Session List Completeness**

*For any* set of active sessions, the rendered session list SHALL display all active sessions with their current status.
**Validates: Requirements 1.3**

**Property 7: Share Link Uniqueness**

*For any* two share requests, the generated share links SHALL have unique IDs.
**Validates: Requirements 3.1**

**Property 8: Shared Session Import Round-Trip**

*For any* shared session, importing the shared session SHALL create a new local session with identical context and history as the original.
**Validates: Requirements 3.3**

**Property 9: Share Privacy Settings Enforcement**

*For any* share with privacy settings, accessing the share SHALL respect the configured permissions (read-only, include_history, include_context).
**Validates: Requirements 3.4**

**Property 10: Share Link Expiration**

*For any* share link with an expiration timestamp, accessing the link after expiration SHALL return an error indicating the link has expired.
**Validates: Requirements 3.5**

**Property 11: Background Agent Async Execution**

*For any* background agent, starting the agent SHALL NOT block the active session from processing messages.
**Validates: Requirements 4.1**

**Property 12: Background Agent Status Display**

*For any* running background agent, the system SHALL display its status (Running, Completed, Failed, Cancelled) in the session UI.
**Validates: Requirements 4.2**

**Property 13: Background Agent Completion Notification**

*For any* background agent that completes, the system SHALL emit a notification event.
**Validates: Requirements 4.3**

**Property 14: Background Agent State Transitions**

*For any* background agent, requesting pause or cancel SHALL transition the agent to the requested state and stop execution.
**Validates: Requirements 4.4**

**Property 15: Background Agent Isolation**

*For any* two background agents running concurrently, the execution context of one agent SHALL NOT affect the execution context of the other agent.
**Validates: Requirements 4.5**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("Session not found: {0}")]
    NotFound(String),
    
    #[error("Session already exists: {0}")]
    AlreadyExists(String),
    
    #[error("Invalid session: {0}")]
    Invalid(String),
    
    #[error("Storage error: {0}")]
    StorageError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

## Testing Strategy

### Unit Tests

- Session store tests (save, load, list operations)
- History manager tests (message ordering, history limits)
- Context manager tests (context switching, isolation)
- Share service tests (link generation, expiration)
- Background agent manager tests (state transitions, status tracking)

### Property-Based Tests

- Property 1: Session persistence round-trip (save/load equivalence)
- Property 2: History ordering (timestamp ordering)
- Property 3: Context isolation (multi-session isolation)
- Property 4: Session limit enforcement (limit enforcement)
- Property 5: Message routing correctness (routing accuracy)
- Property 6: Session list completeness (list rendering)
- Property 7: Share link uniqueness (unique ID generation)
- Property 8: Shared session import round-trip (import equivalence)
- Property 9: Share privacy settings enforcement (permission enforcement)
- Property 10: Share link expiration (expiration logic)
- Property 11: Background agent async execution (non-blocking execution)
- Property 12: Background agent status display (status rendering)
- Property 13: Background agent completion notification (event emission)
- Property 14: Background agent state transitions (state machine correctness)
- Property 15: Background agent isolation (execution isolation)

### Integration Tests

- Full session lifecycle (create, switch, close, restore)
- Background agent execution and monitoring
- Session sharing and import workflow
- Multi-session concurrent operations

---

## Dependencies

- `ricecoder-storage` - Storage
- `ricecoder-providers` - AI providers
- `serde_json` - Serialization
