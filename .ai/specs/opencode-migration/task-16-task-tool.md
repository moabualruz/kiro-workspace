# Task 16 — Task Tool (Faithful Translation Audit)

**STATUS**: 🔧 ANALYSIS COMPLETE - Ready for implementation
**DATE**: 2025-12-25

## Scope

This audit compares OpenCode’s `task` tool behavior against RiceCoder’s current agent/session/tool execution capabilities.

**Principle:** Add, do not subtract — a faithful migration must preserve **all** OpenCode features while also not regressing RiceCoder capabilities.

## Sources Reviewed

### OpenCode (reference)
- `projects/opencode/packages/opencode/src/tool/task.ts`
- `projects/opencode/packages/opencode/src/tool/task.txt`
- `projects/opencode/packages/opencode/src/agent/agent.ts` (to resolve built-in agent types, modes, and tool permissions)

### RiceCoder (target)
- `projects/ricecoder/crates/ricecoder-agents/src/executor.rs`
- `projects/ricecoder/crates/ricecoder-agents/src/orchestrator.rs`
- `projects/ricecoder/crates/ricecoder-agents/src/registry.rs`
- `projects/ricecoder/crates/ricecoder-agents/src/tool_registry.rs`
- `projects/ricecoder/crates/ricecoder-agents/src/tool_invokers.rs`
- `projects/ricecoder/crates/ricecoder-agents/src/mcp_integration.rs`
- `projects/ricecoder/crates/ricecoder-agents/src/use_cases.rs`
- `projects/ricecoder/crates/ricecoder-sessions/src/background_agent.rs`
- `projects/ricecoder/crates/ricecoder-sessions/src/models.rs`

## Severity Scale

- **Critical**: Blocks parity; required for OpenCode-compatible behavior.
- **High**: Major user-visible behavior mismatch; likely breaks workflows.
- **Medium**: Feature mismatch; workaround possible.
- **Low**: Cosmetic / ergonomics / non-blocking mismatch.

## OpenCode `task` Tool — Reference Behavior

### Parameters
From `task.ts` schema:

- `description: string` — short title (3–5 words)
- `prompt: string` — the subagent’s task instructions
- `subagent_type: string` — agent identifier/name to run
- `session_id?: string` — existing task session to continue (optional)
- `command?: string` — command that triggered this task (optional)

### Subagent Types (how they are discovered)

- OpenCode dynamically lists agents via `Agent.list()` and filters out those with `mode === "primary"`.
- Built-in agents (from `agent.ts`) include:
  - Primary: `build`, `plan` (plus hidden internal primaries like `compaction`, `title`, `summary`)
  - Subagents: `general` (hidden), `explore`
- Custom agents can be provided via config (`cfg.agent`) and can be `mode: "subagent" | "primary" | "all"`.

**Important detail:** the `task` tool’s help/description is dynamically rendered by injecting the *current* subagent list into `task.txt`.

### Execution Model

- **Synchronous tool**: `TaskTool.execute()` waits for the subagent session to finish.
- Creates or reuses a **child Session**:
  - If `session_id` provided and found, uses it.
  - If `session_id` missing or not found, creates a new session with `parentID = ctx.sessionID` and title `"{description} (@{agent.name} subagent)"`.
- Resolves prompt into internal prompt parts: `SessionPrompt.resolvePromptParts(params.prompt)`.
- Determines model:
  - Uses `agent.model` override if present; else inherits parent message provider+model.
- Runs `SessionPrompt.prompt({ sessionID, messageID, model, agent, tools, parts })`.
- Sets an abort listener: if caller aborts, cancels prompt via `SessionPrompt.cancel(session.id)`.

### Tool Permission / Tool Availability in Subagent Session

When invoking the subagent prompt, OpenCode **constructs a tool allow/deny map**:

- Hard-disables `todowrite`, `todoread`, `task`.
- Disables `config.experimental.primary_tools`.
- Spreads `agent.tools` last, meaning an agent’s configuration can override the defaults.

### Real-time Progress Reporting

- Subscribes to `Bus` events: `MessageV2.Event.PartUpdated`.
- Filters tool parts for the child session.
- Builds a running `summary` of tool part statuses and attaches it to the caller via `ctx.metadata({ title, metadata: { summary, sessionId }})`.

This yields **live progress** (tool-by-tool status) while the subagent is running.

### Return Shape

OpenCode returns an object:

- `title: params.description`
- `metadata: { summary, sessionId }`
- `output: <text> + "\n\n<task_metadata>\nsession_id: {session.id}\n</task_metadata>"`

**Notable:** it returns a final result (not a `task_id`). Continuation uses the embedded `session_id`.

## RiceCoder — Current Capabilities Relevant to `task`

### Agent Execution Model (crate `ricecoder-agents`)

- **Agent discovery**: `AgentRegistry` registers `Agent` implementations and maps them to `TaskType` enum values.
- **Scheduling**: `AgentScheduler` can build a DAG and execute phases.
- **Execution**:
  - `AgentOrchestrator.execute(tasks)` runs tasks per phase using `join_all`.
  - `ParallelExecutor` exists but currently simulates execution (`execute_task_internal` sleeps) and returns `ExecutionResult { task_id, success, error, duration_ms }`.
- **Task input model**:
  - `AgentTask { id, task_type, target { files, scope }, options }`.
  - There is no `prompt` string that maps directly to OpenCode’s free-form subagent prompt.

### Sessions & Background Processing (crate `ricecoder-sessions`)

- Rich session model with message parts, including `ToolInvocation` and `ToolResult` parts and `ToolStatus`.
- `BackgroundAgentManager` supports starting an agent asynchronously and returns an `agent_id` (task-like id), plus status polling.
  - Current implementation is a simulation (sleep then mark completed).

### Tool Execution & Security (crate `ricecoder-agents`)

- Tool registry exists (`ToolRegistry`, `ToolInvoker`) with JSON-schema-ish metadata.
- `ExternalToolIntegrationService` supports tool execution with security checks, auditing, and optional session-based authentication.
- Tool invokers present are largely placeholders (e.g., `WebfetchToolInvoker`, `PatchToolInvoker`, `TodowriteToolInvoker`, etc.).

## Agent Type Support Comparison

| Concept | OpenCode | RiceCoder |
|---|---|---|
| Agent selection identifier | `subagent_type` string (agent name/key) | `TaskType` enum + registry lookup; no direct string selection |
| Primary vs subagent distinction | `mode: primary/subagent/all` | No primary/subagent concept (agents are all peers) |
| Tool permissions per agent | per-agent allow/deny map (`agent.tools`, `permission`) | tool execution governed by security config; no per-agent tool gating integrated |
| Session inheritance | subagent session parented to caller session | sessions exist, but agent orchestrator isn’t wired to session hierarchy |

## Gap Summary

**Total gaps:** 16

- **Critical:** 7
- **High:** 6
- **Medium:** 3
- **Low:** 0

## Detailed Gap Analysis

### GAP-16-001 (Critical) — No `task` tool equivalent / API surface

- **Description:** RiceCoder has no tool that matches OpenCode’s `task` tool contract.
- **OpenCode behavior:** Tool invocation accepts `{ description, prompt, subagent_type, session_id?, command? }` and returns `{ title, metadata, output }`.
- **RiceCoder behavior:** There is an agent orchestrator and session manager, but no `task` tool façade that can be invoked like OpenCode’s tool layer.
- **Fix required:** Implement a `task` tool interface in RiceCoder’s tool layer (or compatibility layer) that accepts OpenCode-like params and routes into RiceCoder execution.

### GAP-16-002 (Critical) — Parameter model mismatch (`prompt` + `subagent_type` vs `AgentTask`)

- **Description:** OpenCode’s `task` is prompt-driven and selects agent by name; RiceCoder tasks are structured and select by `TaskType`.
- **OpenCode behavior:** `prompt` is free-form; `subagent_type` is the agent key.
- **RiceCoder behavior:** `AgentTask` requires `task_type` + file target + options; no `prompt` string channel.
- **Fix required:** Add a prompt-driven task execution pathway (or a wrapper) that can pass free-form prompts to a specified agent implementation.

### GAP-16-003 (Critical) — Subagent type discovery and validation

- **Description:** OpenCode lists non-primary agents at runtime and errors on unknown `subagent_type`.
- **OpenCode behavior:** `Agent.list().filter(mode !== "primary")`; `Agent.get(subagent_type)` must exist else error.
- **RiceCoder behavior:** Agent registry is keyed by agent IDs and task type mappings; no runtime-exposed “subagent types” for a tool schema.
- **Fix required:** Provide a discoverable list of runnable subagents (string IDs) and enforce validation for unknown types.

### GAP-16-004 (Critical) — Child session creation and parent linkage

- **Description:** OpenCode creates a child session with `parentID` and a specific title format.
- **OpenCode behavior:** `Session.create({ parentID: ctx.sessionID, title: "{description} (@{agent} subagent)" })`.
- **RiceCoder behavior:** Sessions exist but are not integrated into agent execution; no parent-child linkage modeled here.
- **Fix required:** Introduce session hierarchy (or equivalent linkage metadata) and ensure `task` executions run within a dedicated sub-session.

### GAP-16-005 (Critical) — Session continuation via `session_id`

- **Description:** OpenCode supports continuing a prior task session by passing `session_id`.
- **OpenCode behavior:** If `session_id` exists and `Session.get()` succeeds, continue in that session; otherwise create a new session.
- **RiceCoder behavior:** Sessions can be created/loaded/saved, but the agent executor does not accept `session_id` to continue a subagent conversation.
- **Fix required:** Wire agent execution to a session store and implement “resume session” behavior keyed by `session_id`.

### GAP-16-006 (High) — Return shape mismatch (OpenCode output + metadata)

- **Description:** The OpenCode tool returns text output plus a structured metadata summary.
- **OpenCode behavior:** `{ title, metadata: { summary, sessionId }, output: text + <task_metadata>session_id… }`.
- **RiceCoder behavior:** Returns `AgentOutput` (findings/suggestions) or `ExecutionResult` (success/error) depending on layer; no “output string” with embedded continuation metadata.
- **Fix required:** Define a `task` tool response format compatible with OpenCode, including embedding `session_id` and exposing a `summary`.

### GAP-16-007 (High) — Real-time progress reporting to caller

- **Description:** OpenCode streams tool progress via a bus and updates caller metadata continuously.
- **OpenCode behavior:** subscribes to `MessageV2.Event.PartUpdated` and updates `ctx.metadata` with a running `summary`.
- **RiceCoder behavior:** Has `MessagePart::ToolInvocation` and `ToolStatus`, but no event bus that streams subagent tool updates to the invoker in real time.
- **Fix required:** Add an event/observer channel from agent execution to tool invoker so caller can receive incremental progress (tool statuses) while running.

### GAP-16-008 (High) — Abort/cancel propagation

- **Description:** OpenCode cancels the subagent prompt when the invoker aborts.
- **OpenCode behavior:** `ctx.abort` triggers `SessionPrompt.cancel(session.id)`.
- **RiceCoder behavior:** Background agent manager supports canceling, but orchestrator task execution doesn’t expose a cancellation hook linked to tool invoker cancellation.
- **Fix required:** Plumb cancellation from tool invocation to running agent/session prompt execution.

### GAP-16-009 (High) — Tool allow/deny mapping per subagent execution

- **Description:** OpenCode composes tool availability for subagents (and blocks recursion / todo edits).
- **OpenCode behavior:** explicit tool gating (`todowrite:false`, `todoread:false`, `task:false`, etc.) + agent-specific overrides.
- **RiceCoder behavior:** Tools exist with security validation, but there is no per-agent tool permission composition at invocation time.
- **Fix required:** Implement per-agent tool capability configuration and enforce it when executing tools during a `task`.

### GAP-16-010 (High) — Recursion control (`task` disabled inside subagent)

- **Description:** OpenCode prevents subagents from calling `task` (avoids runaway spawning).
- **OpenCode behavior:** `task:false` in the tool map passed to `SessionPrompt.prompt()`.
- **RiceCoder behavior:** No `task` tool exists; once implemented, recursion prevention is not guaranteed.
- **Fix required:** Enforce “no nested task tool invocation” (or policy-based recursion control) for subagent sessions.

### GAP-16-011 (Medium) — Model inheritance and per-agent model override

- **Description:** OpenCode inherits the caller’s model unless the agent overrides it.
- **OpenCode behavior:** `agent.model ?? callerModel`.
- **RiceCoder behavior:** Session context includes provider/model strings, but agent execution path is not clearly model-bound and does not support per-agent model override.
- **Fix required:** Add explicit model selection rules for subagent tasks (inherit from caller, allow agent override).

### GAP-16-012 (Medium) — Prompt part resolution / structured prompt parts

- **Description:** OpenCode resolves prompt text into prompt parts (likely supporting file refs, etc.).
- **OpenCode behavior:** `SessionPrompt.resolvePromptParts(params.prompt)`.
- **RiceCoder behavior:** No equivalent “prompt parts” resolution identified in the agent execution pipeline.
- **Fix required:** Introduce prompt parsing/resolution to support OpenCode-like prompt features.

### GAP-16-013 (High) — Tool-summary computation semantics

- **Description:** OpenCode’s final `summary` aggregates tool parts across assistant messages in the sub-session.
- **OpenCode behavior:** `Session.messages(sessionID)` → assistant messages → tool parts → map `{id, tool, state}`.
- **RiceCoder behavior:** Session model supports tool parts, but agent execution is not emitting tool invocations/results into session history in a way that can be summarized.
- **Fix required:** Ensure tool executions performed during a subagent run are recorded as structured message parts and can be aggregated into the same summary shape.

### GAP-16-014 (Critical) — Agent identity mapping (`subagent_type` string → runnable agent)

- **Description:** OpenCode’s task tool selects a specific subagent; RiceCoder selects an agent via `TaskType`.
- **OpenCode behavior:** `Agent.get(params.subagent_type)`.
- **RiceCoder behavior:** `AgentRegistry.find_agents_by_task_type(task.task_type)` picks the first agent; no stable string-to-agent selection contract.
- **Fix required:** Introduce stable agent identifiers (string) usable by a tool caller and map them deterministically to agent implementations.

### GAP-16-015 (Critical) — `command` parameter capture and traceability

- **Description:** OpenCode optionally records the triggering command.
- **OpenCode behavior:** accepts `command?: string` (present in schema; not used elsewhere in `task.ts`).
- **RiceCoder behavior:** No corresponding field in task invocation APIs.
- **Fix required:** Preserve the parameter in the tool contract and propagate it into session metadata / audit trail where appropriate.

### GAP-16-016 (Critical) — Dynamic tool description injection (agent list in `task.txt`)

- **Description:** OpenCode’s tool description is generated at runtime by inserting available agents into `task.txt`.
- **OpenCode behavior:** loads `task.txt`, replaces `{agents}` with formatted agent list.
- **RiceCoder behavior:** Tool metadata exists but does not appear to support runtime-rendered description content based on registry state.
- **Fix required:** Support a dynamic help/description string for the task tool that enumerates runnable subagents and their descriptions.

## RiceCoder Features to Preserve (Non-Gaps, but Migration Constraints)

These are RiceCoder capabilities that should not be lost while adding OpenCode `task` parity:

- Session governance: access control, compliance validation, audit logging (`use_cases.rs`).
- Tool security: authentication/authorization levels and parameter validation (`mcp_integration.rs`).
- Background processing infrastructure (`ricecoder-sessions` background agent manager).
- Dependency-aware scheduling and retries (`scheduler.rs`, `orchestrator.rs`).

## Notes on Non-Canonical Extensions

Some ecosystems introduce separate “background task” tools that return a `task_id` immediately. This is **not part of OpenCode’s canonical `task` tool implementation** (OpenCode `task` blocks until completion), and is therefore **not treated as a parity gap** for Task 16.

## Recommended Fix Ordering (for future implementation planning)

1. GAP-16-001, 002, 003, 014 (define the tool/API and agent selection model)
2. GAP-16-004, 005 (session creation + continuation)
3. GAP-16-009, 010 (tool gating + recursion control)
4. GAP-16-007, 013 (progress + summary)
5. GAP-16-008 (cancel)
6. GAP-16-006, 011, 012, 015, 016 (output/model/prompt/metadata)
