# Task 19 — Message System (Faithful Translation Audit)

> Principle: **ADD NOT SUBTRACT** (OpenCode ∪ RiceCoder feature union)

## Scope & Sources

### OpenCode (source-of-truth)
- `projects/opencode/packages/opencode/src/session/message-v2.ts`
- `projects/opencode/packages/opencode/src/session/message.ts`

### RiceCoder (target)
- `projects/ricecoder/crates/ricecoder-sessions/src/models.rs`

---

## OpenCode — Message V2 (`message-v2.ts`)

### Message shapes

#### Shared base (`Base`)
- `{ id: string, sessionID: string }`

#### `UserMessage`
- `role`: `"user"`
- `time`: `{ created: number }`
- `summary?`: `{ title?: string, body?: string, diffs: Snapshot.FileDiff[] }`
- `agent`: `string`
- `model`: `{ providerID: string, modelID: string }`
- `system?`: `string`
- `tools?`: `Record<string, boolean>`

#### `AssistantMessage`
- `role`: `"assistant"`
- `time`: `{ created: number, completed?: number }`
- `error?`: discriminated union by `name`:
  - `ProviderAuthError`: `{ providerID: string, message: string }`
  - `MessageOutputLengthError`: `{}`
  - `MessageAbortedError`: `{ message: string }`
  - `APIError`: `{ message: string, statusCode?: number, isRetryable: boolean, responseHeaders?: Record<string,string>, responseBody?: string, metadata?: Record<string,string> }`
  - `Unknown` (`NamedError.Unknown`)
- `parentID`: `string`
- `modelID`: `string`
- `providerID`: `string`
- `mode`: `string` (**deprecated**)
- `agent`: `string`
- `path`: `{ cwd: string, root: string }`
- `summary?`: `boolean`
- `cost`: `number`
- `tokens`: `{ input: number, output: number, reasoning: number, cache: { read: number, write: number } }`
- `finish?`: `string`

### Parts

All parts share `PartBase`: `{ id: string, sessionID: string, messageID: string }`.

#### The requested “9 part types” (migration minimum)
1. `text`
   - `{ type: "text", text: string, synthetic?: boolean, ignored?: boolean, time?: { start: number, end?: number }, metadata?: Record<string, any> }`
2. `reasoning`
   - `{ type: "reasoning", text: string, metadata?: Record<string, any>, time: { start: number, end?: number } }`
3. `file`
   - `{ type: "file", mime: string, filename?: string, url: string, source?: FilePartSource }`
4. `tool`
   - `{ type: "tool", callID: string, tool: string, state: ToolState, metadata?: Record<string, any> }`
5. `step-start`
   - `{ type: "step-start", snapshot?: string }`
6. `step-finish`
   - `{ type: "step-finish", reason: string, snapshot?: string, cost: number, tokens: { input: number, output: number, reasoning: number, cache: { read: number, write: number } } }`
7. `snapshot`
   - `{ type: "snapshot", snapshot: string }`
8. `patch`
   - `{ type: "patch", hash: string, files: string[] }`
9. `retry`
   - `{ type: "retry", attempt: number, error: APIError, time: { created: number } }`

#### Additional V2 part types (present in OpenCode; must be preserved)
- `agent`
  - `{ type: "agent", name: string, source?: { value: string, start: int, end: int } }`
- `subtask`
  - `{ type: "subtask", prompt: string, description: string, agent: string, command?: string }`
- `compaction`
  - `{ type: "compaction", auto: boolean }`

### `FilePartSource`
Discriminated union by `type`, with a shared excerpt payload:
- Shared excerpt: `{ text: { value: string, start: int, end: int } }`
- `file`: `{ type: "file", path: string, text: {...} }`
- `symbol`: `{ type: "symbol", path: string, range: LSP.Range, name: string, kind: int, text: {...} }`

### `ToolState`
Discriminated union by `status`:
- `pending`: `{ status: "pending", input: Record<string, any>, raw: string }`
- `running`: `{ status: "running", input: Record<string, any>, title?: string, metadata?: Record<string, any>, time: { start: number } }`
- `completed`: `{ status: "completed", input: Record<string, any>, output: string, title: string, metadata: Record<string, any>, time: { start: number, end: number, compacted?: number }, attachments?: FilePart[] }`
- `error`: `{ status: "error", input: Record<string, any>, error: string, metadata?: Record<string, any>, time: { start: number, end: number } }`

### Serialization & storage layout
- Message info persisted separately from parts.
- Message info read key: `Storage.read<MessageV2.Info>(["message", sessionID, messageID])`.
- Parts list key: `Storage.list(["part", messageID])`.
- Part read key: `Storage.read<MessageV2.Part>(item)` for each `item` returned by `Storage.list`.
- Part ordering: lexical sort by `part.id`.

### Events (Bus)
- `message.updated`: `{ info }`
- `message.removed`: `{ sessionID, messageID }`
- `message.part.updated`: `{ part, delta?: string }`
- `message.part.removed`: `{ sessionID, messageID, partID }`

### V2 → LLM “model messages” conversion (`toModelMessage`)
- Converts `MessageV2.WithParts[]` → `ai` `UIMessage[]` → `convertToModelMessages()`.

**User conversion**
- `text`: included only if `!ignored`.
- `file`: included only if `mime !== "text/plain"` and `mime !== "application/x-directory"`.
- `compaction`: injects synthetic user text: `"What did we do so far?"`.
- `subtask`: injects synthetic user text: `"The following tool was executed by the user"`.

**Assistant conversion**
- Skips assistant messages with `error` unless:
  - error is `MessageAbortedError`, AND
  - at least one part exists that is not `step-start` and not `reasoning`.
- `tool` → produces `tool-${tool}` parts (not legacy `tool-invocation`), based on tool state:
  - `completed` → `state: "output-available"` with `toolCallId`, `input`, and `output` (or placeholder if compacted).
    - If `attachments` exist, emits an additional synthetic **user** message: text `Tool ${tool} returned an attachment:` + `file` parts for each attachment.
  - `error` → `state: "output-error"` with `toolCallId`, `input`, `errorText`.

### Error normalization (`fromError`)
- `DOMException` + name `AbortError` → `MessageAbortedError`.
- `MessageOutputLengthError` passthrough.
- `LoadAPIKeyError` → `ProviderAuthError`.
- `(SystemError).code === "ECONNRESET"` → retryable `APIError` with metadata.
- `APICallError` → `APIError` with message synthesized from status/body and provider transform.
- Fallback → `Unknown` (stringified error).

### Compaction boundary filtering (`filterCompacted`)
- Consumes a message stream until it hits a user message that:
  - was previously completed (tracked via assistant summary+finish), and
  - contains a `compaction` part.
- Returns filtered messages in chronological order.

---

## OpenCode — Legacy Message (`message.ts`)

### Message shape (`Message.Info`)
- `{ id: string, role: "user"|"assistant", parts: MessagePart[], metadata: MessageMetadata }`

### Legacy part types (6)
- `text`: `{ type: "text", text: string }`
- `reasoning`: `{ type: "reasoning", text: string, providerMetadata?: Record<string, any> }`
- `tool-invocation`: `{ type: "tool-invocation", toolInvocation: ToolInvocation }`
- `source-url`: `{ type: "source-url", sourceId: string, url: string, title?: string, providerMetadata?: Record<string, any> }`
- `file`: `{ type: "file", mediaType: string, filename?: string, url: string }`
- `step-start`: `{ type: "step-start" }`

### Tool invocation states (3)
Discriminated union by `state`:
- `call`: `{ state: "call", step?: number, toolCallId: string, toolName: string, args: unknown }`
- `partial-call`: `{ state: "partial-call", step?: number, toolCallId: string, toolName: string, args: unknown }`
- `result`: `{ state: "result", step?: number, toolCallId: string, toolName: string, args: unknown, result: string }`

### Legacy message metadata
- `metadata.time`: `{ created: number, completed?: number }`
- `metadata.error?`: discriminated union by `name`:
  - `ProviderAuthError` (`providerID`, `message`)
  - `MessageOutputLengthError`
  - `Unknown`
- `metadata.sessionID`: `string`
- `metadata.tool`: `Record<string, { title: string, snapshot?: string, time: { start: number, end: number }, ...any }>`
- `metadata.assistant?`:
  - `{ system: string[], modelID: string, providerID: string, path: { cwd: string, root: string }, cost: number, summary?: boolean, tokens: { input, output, reasoning, cache: { read, write } } }`
- `metadata.snapshot?`: `string`

---

## RiceCoder — Current Message Model (`models.rs`)

### Message shape
- `Message`: `{ id: String, role: MessageRole, parts: Vec<MessagePart>, timestamp: DateTime<Utc>, metadata: MessageMetadata }`
- `MessageMetadata`: `{ tokens?: usize, model?: String, duration?: chrono::Duration }`

### Part types (8)
- `Text(String)`
- `Reasoning(String)`
- `ToolInvocation(ToolInvocationPart)`
- `ToolResult(ToolResultPart)`
- `FileReference(FileReferencePart)`
- `Image(ImagePart)`
- `Code(CodePart)`
- `Error(String)`

### Tool tracking
- `ToolStatus`: `Pending | Running | Complete | Error | Cancelled`
- `ToolInvocationPart`: `{ tool_name: String, parameters: Value, status: ToolStatus, started_at?: DateTime<Utc> }`
- `ToolResultPart`: `{ tool_name: String, result: Value, status: ToolStatus, duration_ms: u64, error?: String }`

### Important serialization notes
- Rust `MessagePart` uses default serde enum representation (externally tagged), not OpenCode `{ type: "..." }`.
- Rust `DateTime<Utc>` serializes as RFC3339 strings by default; OpenCode uses numeric timestamps (`number`).

---

## Gaps (OpenCode → RiceCoder)

| Severity | Count |
|----------|-------|
| **Critical** | 7 |
| **High** | 8 |
| **Medium** | 4 |
| **Low** | 2 |
| **Total** | 21 |

### MSG-001 (Critical) — Part JSON encoding mismatch [FIXED]
- **OpenCode**: explicit `{ type: ... }` discriminator per part.
- **RiceCoder**: serde enum tags (`{"Text":"..."}` etc.).
- **Fix**: Added `#[serde(tag = "type", rename_all = "kebab-case")]` to `MessagePart` enum for OpenCode-compatible JSON.

### MSG-002 (Critical) — Missing part identity & correlation [FIXED]
- **OpenCode V2**: every part has `{ id, sessionID, messageID }` enabling stable updates and correlation.
- **RiceCoder**: parts have no IDs; only message has an ID.
- **Fix**: Added optional `id`, `session_id`, `message_id` fields to all part variants for correlation and delta updates.

### MSG-003 (Critical) — Tool lifecycle/state schema mismatch [FIXED]
- **OpenCode V2**: `ToolPart` + `ToolState` includes `callID`, `raw`, `title`, `metadata`, timing, `attachments`.
- **RiceCoder**: separate invocation/result structs without `callID` or attachments; no per-state payloads.
- **Fix**: Added `Tool` variant with `ToolState` discriminated union (pending, running, completed, error) matching OpenCode V2 schema.

### MSG-004 (Critical) — Missing step lifecycle parts [FIXED]
- **OpenCode V2**: `step-start`/`step-finish` with `reason`, `cost`, and token breakdown.
- **RiceCoder**: no step parts; cost/token fields not represented at the message-part level.
- **Fix**: Added `StepStart` and `StepFinish` variants with full token breakdown (`TokenBreakdown` with cache stats).

### MSG-005 (Critical) — Missing `snapshot` / `patch` parts [FIXED]
- **OpenCode V2**: explicit parts.
- **RiceCoder**: no equivalents.
- **Fix**: Added `Snapshot` and `Patch` variants matching OpenCode V2 schema (hash, files list).

### MSG-006 (Critical) — Missing `retry` part + structured APIError [FIXED]
- **OpenCode V2**: `retry { attempt, error: APIError, time.created }`.
- **RiceCoder**: no retry part; error is string-only.
- **Fix**: Added `Retry` variant with `ApiError` discriminated union (ProviderAuthError, MessageAbortedError, APIError, Unknown) matching OpenCode V2.

### MSG-007 (Critical) — Missing delta update channel [PARTIAL]
- **OpenCode V2 events**: `message.part.updated` supports `{ delta?: string }`.
- **RiceCoder**: no delta representation for streaming updates.
- **Fix**: Part IDs enable delta correlation. Event system requires infrastructure layer (not models.rs).

### MSG-008 (High) — Missing OpenCode V2 “extra” parts
- `agent`, `subtask`, `compaction` exist in OpenCode V2.
- RiceCoder has no message-level equivalents.

### MSG-009 (High) — Legacy `source-url` part not representable [FIXED]
- **OpenCode legacy**: `source-url` part type.
- **RiceCoder**: no URL citation/source part.
- **Fix**: Added `SourceUrl` variant matching OpenCode legacy format (source_id, url, title, provider_metadata).

### MSG-010 (High) — Attachment file vs filesystem reference mismatch [FIXED]
- **OpenCode V2**: `file { mime, url, filename?, source? }` (attachment-style).
- **RiceCoder**: `FileReference { path, size, content?, line_range? }` (filesystem reference-style).
- **Policy**: preserve both (ADD NOT SUBTRACT); likely needs distinct variants.
- **Fix**: Added `File` variant (OpenCode V2 attachment) while preserving `FileReference` (RiceCoder filesystem) - BOTH supported.

### MSG-011 (High) — Missing `FilePartSource` provenance [FIXED]
- **OpenCode V2**: symbol-aware source (`LSP.Range`, symbol kind, excerpt span).
- **RiceCoder**: only `line_range` + optional `content`.
- **Fix**: Added `FilePartSource` enum (File, Symbol) with LSP range and symbol metadata matching OpenCode V2.

### MSG-012 (Medium) — Message metadata parity gaps [PARTIAL]
- **OpenCode**: model/provider IDs, agent/system prompt metadata, tokens (incl cache), cost, finish reason.
- **RiceCoder**: only optional tokens/model/duration.
- **Fix**: Token breakdown with cache stats implemented in parts. Full message metadata requires Message.Info schema extension (future work).

### MSG-013 (Medium) — Timestamp encoding mismatch [FIXED]
- **OpenCode**: numeric timestamps for message/tool timing.
- **RiceCoder**: `DateTime<Utc>` (RFC3339 by default).
- **Fix**: Added `TimeRange` and `TimeStamp` with numeric `i64` timestamps for part-level timing matching OpenCode V2.

### MSG-014 (Medium) — Text/reasoning per-part metadata missing [FIXED]
- **OpenCode V2**: `TextPart.synthetic/ignored/time/metadata`, `ReasoningPart.time/metadata`.
- **RiceCoder**: plain strings for `Text`/`Reasoning`.
- **Fix**: Extended `Text` and `Reasoning` variants with optional synthetic, ignored, time, and metadata fields matching OpenCode V2.

### MSG-015 (Low) — Role set differs [OK - SUPERSET]
- **OpenCode**: `user|assistant`.
- **RiceCoder**: also supports `System`.
- **Policy**: RiceCoder superset preserved (ADD NOT SUBTRACT).

### MSG-016 (Low) — RiceCoder-only parts [OK - PRESERVED]
- **RiceCoder**: `Code`, `Image` parts do not exist in OpenCode.
- **Policy**: keep; define an adapter strategy when emitting OpenCode-compatible streams.
- **Implementation**: Code and Image variants preserved as RiceCoder extensions.

---

## Union Policy (ADD NOT SUBTRACT) — Minimum translation target

RiceCoder should be able to represent and round-trip:
- OpenCode V2 message info + all V2 part types (including the “extra” parts beyond the requested 9).
- OpenCode legacy message info + all legacy part types.
- All RiceCoder message parts.

This implies either:
- (A) a superset Rust schema that can serialize/deserialize OpenCode `{ type: ... }` JSON losslessly, or
- (B) a dual-format adapter layer that can ingest OpenCode JSON and emit OpenCode JSON without losing RiceCoder-only fields.
