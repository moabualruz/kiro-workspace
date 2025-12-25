# Task 1: Tool Infrastructure - Faithful Translation

**Status:** 🔄 PARTIAL - 4/9 gaps fixed  
**Priority:** HIGH  
**Source:** `projects/opencode/packages/opencode/src/tool/tool.ts`, `registry.ts`  
**Target:** `projects/ricecoder/crates/ricecoder-tools/src/lib.rs`, `ricecoder-mcp/src/registry.rs`  
**Last Updated:** 2025-12-25  
**Blocker:** Missing `ricecoder-data-contracts` crate blocks cargo check

## Progress Summary

| Gap | Description | Status |
|-----|-------------|--------|
| GAP-1 | Tool.Info trait + define() | ✅ FIXED |
| GAP-2 | ToolContext parity | ✅ FIXED |
| GAP-3 | Schema validation | ✅ FIXED |
| GAP-4 | Tool result shape | ✅ FIXED |
| GAP-5 | Registry replace/override | ❌ PENDING |
| GAP-6 | Provider filtering | ❌ PENDING |
| GAP-7 | Agent permissions | ❌ PENDING |
| GAP-8 | Plugin interop | ❌ PENDING |
| GAP-9 | Registry methods | ❌ PENDING |

---

## OpenCode Features (Complete Reference)

### Tool.Info Interface
```typescript
interface Info<Parameters, Metadata> {
  id: string
  init(ctx?: InitContext) => Promise<{
    description: string
    parameters: Parameters  // Zod schema
    execute(args, ctx: Context) => Promise<{
      title: string
      metadata: Metadata
      output: string
      attachments?: FilePart[]
    }>
    formatValidationError?(error: ZodError): string
  }>
}
```

### Tool.Context Interface
```typescript
interface Context<M> {
  sessionID: string
  messageID: string
  agent: string
  abort: AbortSignal
  callID?: string
  extra?: Record<string, any>
  metadata(input: { title?: string; metadata?: M }): void  // Side-channel reporting
}
```

### Tool.define() Helper
- Accepts `init` function OR pre-resolved tool object
- Wraps `execute` with `parameters.parse(args)` (Zod validation)
- Error handling:
  - If `formatValidationError` exists → use custom formatter
  - Else → standard error: `"The ${id} tool was called with invalid arguments..."`

### ToolRegistry Features
| Method | Description |
|--------|-------------|
| `register(tool)` | Add/replace tool by ID (supports hot reload) |
| `all()` | Returns all tools (built-in + conditional + custom) |
| `ids()` | Returns list of tool IDs |
| `tools(providerID, agent)` | Returns initialized tools with provider filtering |
| `enabled(agent)` | Returns map of tool_id → enabled status based on permissions |

### Registry Loading
- Scans `tool/*.{js,ts}` in config directories
- Uses `Bun.Glob` with `{ cwd, absolute: true, followSymlinks: true, dot: true }`
- Dynamic imports modules
- Supports plugin-provided tools via `Plugin.list()`
- Tool ID: `namespace` (if default export) or `namespace_${exportName}`

### Provider Filtering
- `codesearch`/`websearch` enabled only if `providerID === "opencode"` OR `Flag.OPENCODE_ENABLE_EXA`

### Permission-Based Disabling
Tools disabled based on agent permissions:
- `edit`, `write`, `bash`, `webfetch`, `codesearch`, `websearch`, `skill`

---

## RiceCoder Current State

### What Exists ✅
- `ricecoder-tools/src/lib.rs` - Module aggregator with re-exports
- `ricecoder-mcp/src/registry.rs` - Basic `ToolRegistry` with:
  - `register_tool()` - **rejects duplicates** (no overwrite)
  - `get_tool()`, `list_tools()`, `list_tools_by_category()`, `list_tools_by_server()`
  - `tool_count()`
- Stores `ToolMetadata` only (no execute wiring)

### What's Missing ❌
- No `Tool.Info` equivalent trait
- No `Tool.define()` helper with validation wrapper
- No `ToolContext` with all OpenCode fields
- No schema-first argument validation
- No dynamic tool loading
- No tool replacement/hot reload
- No provider filtering
- No permission-based enabling

---

## Implementation Gaps (9 Subtasks)

### 🔴 CRITICAL (Core Infrastructure)

#### GAP-1: Tool definition API (`Tool.Info` + `Tool.define`) ✅ FIXED
- **Implement**: First-class tool definition trait equivalent to OpenCode
- **Fields**: `id`, `init()` returning `{ description, parameters, execute, formatValidationError? }`
- **Add**: `define(id, init)` helper that wraps execute with validation
- **Status**: ✅ COMPLETE
- **Files Created**: `ricecoder-tools/src/tool.rs` (322 lines)
- **Implementation**: Tool trait + ToolWrapper + ParameterSchema + validation

#### GAP-2: ToolContext parity ✅ FIXED
- **Add fields**: `sessionID`, `messageID`, `agent`, `abort`
- **Add optional**: `callID`, `extra`
- **Add callback**: `metadata({ title?, metadata? })` for incremental reporting
- **Ensure**: Context flows end-to-end into tool execution
- **Status**: ✅ COMPLETE
- **Files Created**: `ricecoder-tools/src/context.rs` (229 lines)
- **Implementation**: ToolContext with all OpenCode fields + metadata callback + abort signal

#### GAP-3: Schema-first argument validation ✅ FIXED
- **Add**: Schema representation (JSON Schema or similar)
- **Add**: Runtime validation before execute
- **Add**: `formatValidationError` hook equivalent
- **Error format**: Match OpenCode's standardized validation errors
- **Status**: ✅ COMPLETE
- **Location**: `ricecoder-tools/src/tool.rs` (validate_parameters function)
- **Implementation**: Parameter schema validation + custom error formatting

### 🟠 HIGH (Feature Parity)

#### GAP-4: Tool execute result shape ✅ FIXED
- **Structured result**:
  - `title: string`
  - `metadata: object`
  - `output: string`
  - `attachments?: Vec<FilePart>`
- **Status**: ✅ COMPLETE
- **Location**: `ricecoder-tools/src/tool.rs` L45-60 (ToolExecutionResult)
- **Implementation**: Exact match to OpenCode result shape

#### GAP-5: Registry - built-in + dynamic loading
- **Implement**:
  - Aggregate built-in + dynamically discovered + plugin tools
  - Support replace/override on re-register (OpenCode allows overwrite)
  - Directory scanning for dynamic tool discovery
- **Current problem**: Registry refuses duplicates (should allow replace)

#### GAP-6: Registry - provider filtering
- **Add**: Per-provider tool availability filtering
- **Example**: `codesearch`/`websearch` only for specific providers

#### GAP-7: Registry - agent permission enablement
- **Add**: `enabled(agent) -> HashMap<String, bool>`
- **Disable tools based on**: `edit`, `write`, `bash`, `webfetch`, etc. permissions
- Current registry has no permission integration

### 🟡 MEDIUM (Integration)

#### GAP-8: Plugin tool interop layer
- **Add**: `from_plugin()` converter
- **Convert**: Plugin tool definitions → first-class tools with schema + context
- **Plugin shape**: `{ description, args, execute(args, ctx) -> String }`

#### GAP-9: Registry surface methods parity
- **Add missing methods**:
  - `ids()` → list of tool IDs
  - `tools(provider_id, agent)` → initialized tool definitions
  - `all()` → internal aggregation

---

## Implementation Order (Recommended)

```
1. GAP-1  → Tool.Info trait + define() helper (FOUNDATION)
2. GAP-2  → ToolContext struct with all fields
3. GAP-3  → Schema validation wrapper
4. GAP-4  → ToolResult struct with all fields
5. GAP-5  → Registry with dynamic loading + replace
6. GAP-9  → Registry surface methods
7. GAP-6  → Provider filtering
8. GAP-7  → Permission-based enabling
9. GAP-8  → Plugin interop layer
```

---

## Files to Create/Modify

| File | Changes | Status |
|------|---------|--------|
| `ricecoder-tools/src/tool.rs` | NEW - Tool trait + define helper | ⏳ IN PROGRESS |
| `ricecoder-tools/src/context.rs` | NEW - ToolContext struct | ⏳ IN PROGRESS |
| `ricecoder-tools/src/result.rs` | Extend ToolResult with title/metadata/attachments | ⏳ IN PROGRESS |
| `ricecoder-tools/src/lib.rs` | Re-exports | ⏳ IN PROGRESS |
| `ricecoder-mcp/src/registry.rs` | Allow replace, add methods | ⏳ IN PROGRESS |
| `ricecoder-tools/src/loader.rs` | NEW - Dynamic tool loading | ⏳ IN PROGRESS |

## Implementation Progress

### GAP-1: Tool definition API [IN PROGRESS]
- Status: Creating ricecoder-tools/src/tool.rs
- Implementing Tool trait equivalent to OpenCode Tool.Info

### GAP-2: ToolContext parity [IN PROGRESS]
- Status: Creating ricecoder-tools/src/context.rs
- Adding sessionID, messageID, agent, abort, callID, extra, metadata()

### GAP-3: Schema-first argument validation [IN PROGRESS]
- Status: Planning validation layer
- Using serde_json::Value + JSON Schema validation

### GAP-4: Tool execute result shape [IN PROGRESS]
- Status: Extending ricecoder-tools/src/result.rs
- Adding title, attachments fields to ToolResult

---

## Architecture Decision

**Option A**: Enhance existing `ricecoder-mcp::ToolRegistry`
- Pros: Less new code
- Cons: MCP crate becomes bloated

**Option B**: New higher-level registry in `ricecoder-tools`
- Keep `ricecoder-mcp::ToolRegistry` as "metadata index"
- Add `ricecoder-tools::ToolRegistry` for executable tools
- Pros: Clean separation
- Cons: Two registries

**Recommendation**: Option B - cleaner architecture

---

## Test Cases Required

- [ ] Tool definition with schema validation
- [ ] Validation error formatting (custom + default)
- [ ] Context propagation through execute
- [ ] Result with title/metadata/output/attachments
- [ ] Registry register + replace same ID
- [ ] Dynamic tool loading from directory
- [ ] Provider filtering
- [ ] Permission-based enabling
- [ ] Plugin tool conversion
