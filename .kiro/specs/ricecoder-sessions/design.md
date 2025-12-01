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

### SessionManager
- Central coordinator for sessions
- Manages session lifecycle
- Handles session switching

### SessionStore
- Persists sessions to disk
- Loads sessions on startup
- Handles session cleanup

### SessionRouter
- Routes messages to sessions
- Manages active session
- Handles session creation

### BackgroundAgentManager
- Manages background agents
- Handles async tasks
- Reports agent status

### HistoryManager
- Manages conversation history
- Handles history search
- Manages history limits

### ContextManager
- Manages session context
- Handles context switching
- Preserves context across restarts

### ShareService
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

### Property 1: Session Persistence Round-Trip
*For any* session, saving and loading SHALL produce an equivalent session.
**Validates: Requirements 1.1, 1.2**

### Property 2: History Ordering
*For any* session history, messages SHALL be ordered by timestamp.
**Validates: Requirements 2.1, 2.2**

### Property 3: Context Isolation
*For any* two sessions, context changes in one SHALL NOT affect the other.
**Validates: Requirements 3.1, 3.2**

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
- Session store tests
- History manager tests
- Context manager tests

### Property-Based Tests
- Session persistence round-trip
- History ordering
- Context isolation

### Integration Tests
- Full session lifecycle
- Background agent tests

---

## Dependencies

- `ricecoder-storage` - Storage
- `ricecoder-providers` - AI providers
- `serde_json` - Serialization
