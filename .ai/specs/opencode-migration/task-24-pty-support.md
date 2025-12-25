# Task 24: PTY Support - Gap Analysis

## Executive Summary
- Total Gaps: 12
- Critical: 4 | High: 5 | Medium: 2 | Low: 1

## OpenCode Features (Source of Truth)
- PTY backend: uses `bun-pty` (`IPty`, `spawn`) with lazy initialization.
- Cross-platform native lib wiring when not local install: sets `process.env.BUN_PTY_LIB` to platform/arch-specific `rust_pty` dynamic library path.
- Session model: `Info` schema (`id`, `title`, `command`, `args`, `cwd`, `status`, `pid`) + in-memory `Map<string, ActiveSession>`.
- Session lifecycle: `create`, `list`, `get`, `update`, `remove`, `resize`, `write`, `connect`.
- Shell selection: defaults `command` to `Shell.preferred()`; adds `-l` login arg when command ends with `"sh"`.
- Working directory: defaults `cwd` to `Instance.directory`.
- Environment: merges `process.env` + user-provided `env`, forces `TERM: "xterm-256color"`; passes PTY `name: "xterm-256color"`.
- Output streaming: `ptyProcess.onData` broadcasts to active websocket subscribers; buffers output if no subscribers.
- Input streaming: websocket `onMessage` writes to PTY; also explicit `write(id, data)`.
- Resize handling: `update(...size)` and `resize(id, cols, rows)` call `session.process.resize(cols, rows)`.
- Exit handling: `ptyProcess.onExit` marks status `"exited"`, publishes `pty.exited`, deletes session.
- Resource cleanup: `Instance.state(..., cleanup)` kills PTYs + closes websockets + clears sessions on teardown.
- Signals: no explicit SIGINT/SIGTERM forwarding/handling in the PTY module; termination is via `process.kill()` calls on the PTY instance.

## Gap Analysis Table

| ID | Severity | Feature | OpenCode | RiceCoder | Fix Required | Status |
|----|----------|---------|----------|-----------|--------------|--------|
| G1 | Critical | PTY spawn + process handle (`spawn`, `pid`) | Yes (`bun-pty`) | No PTY implementation found | Yes | 🔄 IN PROGRESS |
| G2 | Critical | Bi-directional IO (write + onData) | Yes (`write`, `onData`) | No | Yes | ⏳ PENDING |
| G3 | Critical | Resize API (cols/rows) | Yes (`resize`, `update.size`) | No | Yes | ⏳ PENDING |
| G4 | Critical | Multi-session management (create/list/get/remove) | Yes (in-memory Map) | No | Yes | ⏳ PENDING |
| G5 | High | WebSocket terminal attach with buffering | Yes (`connect`, buffer) | No | Yes | ⏳ PENDING |
| G6 | High | Exit lifecycle + cleanup (onExit → delete) | Yes (`onExit`, delete) | No | Yes | ⏳ PENDING |
| G7 | High | Central teardown cleanup (kill PTYs, close WS) | Yes (`Instance.state` destructor) | No | Yes | ⏳ PENDING |
| G8 | High | Shell selection integration | Yes (`Shell.preferred()`, `sh -l`) | No | Yes | ⏳ PENDING |
| G9 | High | Environment/cwd configuration for PTY sessions | Yes (`cwd`, merged `env`, `TERM`) | No | Yes | ⏳ PENDING |
| G10 | Medium | Eventing for session lifecycle | Yes (`pty.created/updated/exited/deleted`) | No | Yes | ⏳ PENDING |
| G11 | Medium | Schema/typing for PTY session info and inputs | Yes (`zod` schemas) | No | Yes | ⏳ PENDING |
| G12 | Low | Cross-platform native PTY library loading hook | Yes (`BUN_PTY_LIB` selection) | No | Yes | ⏳ PENDING |

## OpenCode PTY Implementation Analysis (COMPLETE)

**Source File:** `projects/opencode/packages/opencode/src/pty/index.ts` (232 lines)

### Core Architecture
- **Backend:** `bun-pty` (TypeScript/Bun wrapper around native `rust_pty` library)
- **Platform Loading:** Lazy initialization with platform/arch-specific dynamic library selection
- **State Management:** In-memory `Map<string, ActiveSession>` with cleanup on instance teardown
- **Event System:** Bus-based events (Created, Updated, Exited, Deleted)

### PTY Lifecycle (OpenCode)

1. **Spawn** (`create(input)` → lines 113-166):
   - Generate ID: `Identifier.create("pty", false)`
   - Default command: `Shell.preferred()` (zsh/bash/cmd)
   - Add `-l` flag if shell ends with "sh" (login shell)
   - Default cwd: `Instance.directory`
   - Merge env: `{...process.env, ...input.env, TERM: "xterm-256color"}`
   - Spawn: `spawn(command, args, {name: "xterm-256color", cwd, env})`
   - Store: `state().set(id, {info, process, buffer: "", subscribers: new Set()})`
   - Events: Publish `pty.created`

2. **IO Handling** (lines 147-157):
   - **Read:** `ptyProcess.onData(data => ...)` broadcasts to subscribers OR buffers if no WS
   - **Write:** `write(id, data)` → `session.process.write(data)` (line 202-207)
   - **Buffering:** If no WebSocket subscribers, output stored in `session.buffer`

3. **Resize** (lines 168-179, 195-200):
   - `resize(id, cols, rows)` → `session.process.resize(cols, rows)`
   - `update(id, {size: {rows, cols}})` → also calls `resize`

4. **WebSocket Attach** (`connect(id, ws)` → lines 209-230):
   - Add WS to `session.subscribers`
   - Flush `session.buffer` to new subscriber
   - Return handlers: `onMessage` → `write()`, `onClose` → remove from set

5. **Exit Handling** (lines 158-163):
   - `ptyProcess.onExit(({exitCode}) => ...)` 
   - Mark status "exited"
   - Publish `pty.exited` event
   - Delete session from map

6. **Cleanup** (`remove(id)` → lines 181-193):
   - Kill process: `session.process.kill()`
   - Close all WebSockets: `ws.close()`
   - Delete from map
   - Publish `pty.deleted` event

7. **Teardown** (lines 90-103):
   - `Instance.state(..., cleanup)` destructor
   - Iterate all sessions → kill PTY + close WS + clear map

### Shell Integration (OpenCode)

**Source File:** `projects/opencode/packages/opencode/src/shell/shell.ts` (68 lines)

- **Shell Selection:**
  - `preferred()`: Returns `$SHELL` or platform default (zsh/bash/cmd)
  - `acceptable()`: Filters out fish/nu shells
  - Git Bash detection on Windows (line 40-46)

- **Process Killing:**
  - Windows: `taskkill /pid X /f /t` (line 14-18)
  - Unix: `kill(-pid, SIGTERM)` → wait 200ms → `kill(-pid, SIGKILL)` (line 22-34)

### Rust Equivalent Strategy

**Crate:** `ricecoder-pty` (NEW - to be created)

**Dependencies:**
- `portable-pty = "0.8"` (cross-platform PTY, used by WezTerm)
- `tokio = {version = "1", features = ["process", "sync", "io-util"]}`
- `serde = {version = "1", features = ["derive"]}`
- `thiserror = "2"`
- `tracing = "0.1"`

**Architecture:**
- Domain layer: `PtySession`, `SessionInfo`, `PtyConfig`
- Application layer: `SessionManager` (CRUD operations)
- Infrastructure layer: `PtyBackend` trait (portable-pty implementation)
- Events: Use `ricecoder-events` crate or tokio broadcast channel

**Key Mappings:**
| OpenCode | RiceCoder |
|----------|-----------|
| `bun-pty spawn()` | `portable_pty::native_pty_system().openpty()` |
| `IPty.onData(callback)` | `tokio::spawn(async { loop { reader.read()... } })` + broadcast |
| `IPty.write(data)` | `writer.write_all(data.as_bytes()).await?` |
| `IPty.resize(cols, rows)` | `pty.resize(PtySize{rows, cols, ...})?` |
| `IPty.kill()` | `child.kill().await?` |
| `Map<string, ActiveSession>` | `HashMap<String, Arc<Mutex<PtySession>>>` (tokio) |
| Bus events | `tokio::sync::broadcast::Sender<SessionEvent>` |

## Implementation Priority
- P0 (Critical): Implement PTY spawn + IO + resize + session CRUD (G1–G4)
- P1 (High): Add WebSocket attach/buffering + lifecycle/teardown + shell/env/cwd wiring (G5–G9)
- P2 (Medium): Add events + schemas/typing equivalents (G10–G11)
- P3 (Low): Add platform-specific native backend loading strategy (G12)
