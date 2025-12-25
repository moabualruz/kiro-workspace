# Task 17: Skill Tool — Faithful Translation Audit (OpenCode → RiceCoder)

## Summary

| Metric | Value |
|--------|-------|
| **Total Gaps** | 12 |
| **Critical** | 6 |
| **High** | 4 |
| **Medium** | 2 |
| **Low** | 0 |
| **RiceCoder Extras to KEEP** | 2 |

---

## WHAT (facts)

### OpenCode source of truth

#### Skill tool (invocation + permission enforcement)
- `projects/opencode/packages/opencode/src/tool/skill.ts`
  - Tool id: `"skill"` (`SkillTool.id`)
  - Input schema: `{ name: string }` (`parameters`)
  - Lists skills at tool-init time via `Skill.all()` and injects them into tool description under `<available_skills>...</available_skills>`.
  - Filters **visible** skills when `ctx.agent` is present:
    - `permissions = ctx.agent.permission.skill`
    - `action = Wildcard.all(skill.name, permissions)`
    - Includes if `action !== "deny"`
  - Execute path:
    - Loads `agent = await Agent.get(ctx.agent)`
    - Loads `skill = await Skill.get(params.name)`; if missing, throws `Error` with available skill names
    - Permission check (enforced):
      - `action = Wildcard.all(params.name, agent.permission.skill)`
      - `deny` → throws `Permission.RejectedError(...)`
      - `ask` → awaits `Permission.ask({ type: "skill", pattern: params.name, ... })`
      - `allow` → continues
    - Loads markdown via `ConfigMarkdown.parse(skill.location)`
    - Output formatting:
      - Title: `"Loaded skill: ${skill.name}"`
      - Output includes base directory and markdown content: `parsed.content.trim()`

#### Skill registry / discovery
- `projects/opencode/packages/opencode/src/skill/skill.ts`
  - Defines `Skill.Info` schema: `{ name, description, location }`
  - Discovery mechanism: `new Bun.Glob("skill/**/SKILL.md")`
  - Registry is computed and cached in `Skill.state = Instance.state(async () => ...)`
  - Directories scanned: `for (const dir of await Config.directories()) { ... }`
  - For each SKILL.md file:
    - Parse frontmatter using `ConfigMarkdown.parse(match)`
    - Validate frontmatter fields using `Info.pick({ name, description }).safeParse(md.data)`
    - Registers in `skills[name] = { name, description, location: match }`
    - Duplicate names produce a warning via `log.warn(...)` and the later scan overwrites.
  - Lookup:
    - `Skill.get(name)` reads from cached state by key
    - `Skill.all()` returns `Object.values(state)`

#### Permission system primitives used by the skill tool
- `projects/opencode/packages/opencode/src/agent/agent.ts`
  - Agent permission schema includes:
    - `permission.skill: Record<string, Config.Permission>`
  - Default: `skill: { "*": "allow" }`
  - Permission merge normalizes both string and record forms into records.
- `projects/opencode/packages/opencode/src/config/config.ts`
  - Defines `Config.Permission = z.enum(["ask", "allow", "deny"])`
- `projects/opencode/packages/opencode/src/permission/index.ts`
  - `Permission.ask(...)` emits a permission request and awaits resolution.
  - `Permission.respond(...)` supports `Response = "once" | "always" | "reject"`.
  - Maintains per-session in-memory `approved` cache (pattern-aware) to avoid re-asking.
- `projects/opencode/packages/opencode/src/util/wildcard.ts`
  - `Wildcard.match(str, pattern)` implements `*` and `?` glob matching by translating to RegExp.
  - `Wildcard.all(input, patterns)`:
    - sorts entries by key length asc then key asc
    - walks through all matches and returns the **last** matching value
    - net effect: “more specific” patterns (typically longer) win.

#### CLI surface
- `projects/opencode/packages/opencode/src/cli/cmd/debug/skill.ts`
  - `opencode skill` prints `JSON.stringify(await Skill.all(), null, 2)`.

#### Markdown parsing used by skills
- `projects/opencode/packages/opencode/src/config/markdown.ts`
  - Uses `gray-matter` to parse YAML frontmatter + content.
  - Exposes regex helpers:
    - `FILE_REGEX` for `@path` references
    - `SHELL_REGEX` for `!`...`` blocks
  - `ConfigMarkdown.parse()` itself only parses; it does not execute shell.

### RiceCoder target (current)

#### Workflows system (closest analogue for “instruction packages” + gating)
- `projects/ricecoder/crates/ricecoder-workflows/src/lib.rs`
  - Public modules: `approval`, `di`, `engine`, `error`, `models`, `parameters`, `parser`, `resolver`.

- `projects/ricecoder/crates/ricecoder-workflows/src/models.rs`
  - Workflow definition structures:
    - `Workflow { id, name, description, parameters, steps, config }`
    - `WorkflowStep { id, name, step_type, config, dependencies, approval_required, on_error, risk_score, risk_factors }`
  - Step types include tool execution via `StepType::Mcp(McpStep { tool_id, parameters, server_id, timeout_seconds })`

- `projects/ricecoder/crates/ricecoder-workflows/src/approval.rs`
  - In-memory approval system:
    - `ApprovalGate::request_approval(resource_id, message, timeout_ms)` → request id
    - `approve`, `reject`, `is_approved`, `is_pending`, `cleanup_timed_out`
  - No wildcard/pattern matching for approvals; gating is per-request id/resource id.

- `projects/ricecoder/crates/ricecoder-workflows/src/engine.rs`
  - Execution coordinator (`WorkflowEngine`) with session integration scaffolding.
  - Optional MCP integration via `ToolInvoker` (feature-flagged).

- `projects/ricecoder/crates/ricecoder-workflows/src/di.rs`
  - Registers `WorkflowEngine` into DI via `inventory::submit!(ServiceFactory::new("workflows", ...))`.

#### Not present in this crate scope
- No filesystem scanning for `SKILL.md`-like artifacts.
- No “skill registry” keyed by name.
- No tool-layer surface analogous to OpenCode `SkillTool`.

---

## WHY (brief reasoning)

- OpenCode “skills” are **discoverable prompt assets** (markdown + frontmatter) loaded at runtime from config directories, with **agent-level permission gating** (allow/deny/ask + wildcard rules).
- RiceCoder workflows provide an **execution engine** with approvals and tool invocation steps, but do not provide a **skill asset registry** or a **skill tool** interface for loading instruction content.
- Faithful migration requires replicating OpenCode’s runtime discovery + permission semantics, while keeping RiceCoder’s existing workflow/approval capabilities (additive).

---

## Gap Analysis

### G-17-01 (Critical) — No Skill registry/discovery in RiceCoder workflows

| Field | Value |
|-------|-------|
| **Severity** | 🔴 CRITICAL |
| **OpenCode** | Scans `Config.directories()` for `skill/**/SKILL.md` and caches in `Skill.state` (`projects/opencode/packages/opencode/src/skill/skill.ts`). |
| **RiceCoder** | No filesystem scan or registry keyed by skill name within `projects/ricecoder/crates/ricecoder-workflows/src/`. |
| **Fix required** | Add a `Skill`-like component (likely outside workflows crate) that discovers skill definitions from configured directories and exposes `get(name)` / `all()`. |

### G-17-02 (Critical) — No Skill tool API surface (OpenCode-compatible contract)

| Field | Value |
|-------|-------|
| **Severity** | 🔴 CRITICAL |
| **OpenCode** | Tool `id: "skill"` with `{ name }` parameter; returns formatted markdown output plus metadata (`projects/opencode/packages/opencode/src/tool/skill.ts`). |
| **RiceCoder** | No `skill` tool wrapper surfaced in the tool layer from workflows crate. |
| **Fix required** | Implement a `skill` tool adapter in RiceCoder that:
- lists available skills in tool description
- validates `name`
- loads markdown content
- returns a structured result consistent with other tools.

### G-17-03 (Critical) — Permission semantics mismatch (wildcard allow/deny/ask)

| Field | Value |
|-------|-------|
| **Severity** | 🔴 CRITICAL |
| **OpenCode** | Uses `Agent.permission.skill: Record<string, "ask"|"allow"|"deny">` + `Wildcard.all()` precedence rules; `ask` calls `Permission.ask`, `deny` throws (`projects/opencode/packages/opencode/src/tool/skill.ts`, `projects/opencode/packages/opencode/src/util/wildcard.ts`). |
| **RiceCoder** | Workflows approvals are request-id based (`ApprovalGate`), not “pattern over skill name”, and there is no agent permission model in workflows crate. |
| **Fix required** | Add a skill permission layer that can evaluate a skill name against a rule map (glob/wildcard) with `allow/deny/ask`, and can route `ask` to RiceCoder’s approval UX (reusing workflow approvals is fine, but must preserve OpenCode semantics). |

### G-17-04 (Critical) — No per-session “approved” caching for skill permissions

| Field | Value |
|-------|-------|
| **Severity** | 🔴 CRITICAL |
| **OpenCode** | `Permission.ask` maintains per-session approved keys and supports `"always"` responses for patterns (`projects/opencode/packages/opencode/src/permission/index.ts`). |
| **RiceCoder** | ApprovalGate stores requests and statuses but does not implement a pattern coverage cache (and is not tied to skills). |
| **Fix required** | Add per-session caching (or equivalent) so repeated `ask` decisions can be avoided, matching OpenCode `always` semantics.

### G-17-05 (High) — Config directory parity missing (where skills are searched)

| Field | Value |
|-------|-------|
| **Severity** | 🟠 HIGH |
| **OpenCode** | `Config.directories()` includes global config dir and `.opencode` dirs discovered up the tree; used for skills scanning (`projects/opencode/packages/opencode/src/config/config.ts`, `projects/opencode/packages/opencode/src/skill/skill.ts`). |
| **RiceCoder** | workflows crate has no equivalent search path concept. |
| **Fix required** | Define/search the same directory roots for compatibility (or add an OpenCode-compat directory provider), so skills can be shared without relocation.

### G-17-06 (High) — Duplicate skill name handling mismatch

| Field | Value |
|-------|-------|
| **Severity** | 🟠 HIGH |
| **OpenCode** | Duplicate names warn and last writer wins (`projects/opencode/packages/opencode/src/skill/skill.ts`). |
| **RiceCoder** | No skill registry to define collision policy. |
| **Fix required** | Implement a collision policy (warn + deterministic precedence) to preserve OpenCode behavior.

### G-17-07 (Medium) — Error taxonomy mismatch

| Field | Value |
|-------|-------|
| **Severity** | 🟡 MEDIUM |
| **OpenCode** | Skill defines `InvalidError` / `NameMismatchError` types but tool currently throws generic `Error` when missing skill (`projects/opencode/packages/opencode/src/skill/skill.ts`, `projects/opencode/packages/opencode/src/tool/skill.ts`). |
| **RiceCoder** | Workflows has `WorkflowError`, but no skill-specific errors. |
| **Fix required** | Introduce skill-specific error types to keep parity and provide clearer diagnostics.

### G-17-08 (Medium) — Skill CLI parity missing

| Field | Value |
|-------|-------|
| **Severity** | 🟡 MEDIUM |
| **OpenCode** | `opencode skill` debug command lists skills via `Skill.all()` (`projects/opencode/packages/opencode/src/cli/cmd/debug/skill.ts`). |
| **RiceCoder** | No equivalent CLI surface in workflows crate. |
| **Fix required** | Add a CLI entrypoint (or command) to list discovered skills, for debugging and parity.

### G-17-09 (High) — “Skill is data” vs “Workflow is executable” needs explicit separation

| Field | Value |
|-------|-------|
| **Severity** | 🟠 HIGH |
| **OpenCode** | Skills are markdown instructions; no JS code execution involved in skill loading path. |
| **RiceCoder** | Workflows include executable steps and MCP tool calls. |
| **Fix required** | Ensure the Skill feature is implemented as a non-executable asset system (markdown + frontmatter), distinct from workflows, to avoid changing threat model.

### G-17-10 (Critical) — Tool output formatting parity

| Field | Value |
|-------|-------|
| **Severity** | 🔴 CRITICAL |
| **OpenCode** | Output includes `## Skill: {name}`, `**Base directory**: {dir}`, then markdown content (trimmed) (`projects/opencode/packages/opencode/src/tool/skill.ts`). |
| **RiceCoder** | No equivalent output contract in workflows crate. |
| **Fix required** | Match OpenCode output formatting (at least structurally) so downstream prompts behave similarly.

### G-17-11 (High) — Tool description dynamically embeds `<available_skills>` list

| Field | Value |
|-------|-------|
| **Severity** | 🟠 HIGH |
| **OpenCode** | Skill tool description includes an XML-like list of skills (name+description), filtered by agent permissions when provided (`projects/opencode/packages/opencode/src/tool/skill.ts`). |
| **RiceCoder** | No dynamic description generation for skills. |
| **Fix required** | Implement the same description injection so models can self-discover available skills without separate calls.

### G-17-12 (Critical) — Agent permission model integration

| Field | Value |
|-------|-------|
| **Severity** | 🔴 CRITICAL |
| **OpenCode** | Agent schema includes `permission.skill` and ToolRegistry can disable the `skill` tool if everything is denied (`projects/opencode/packages/opencode/src/agent/agent.ts`, `projects/opencode/packages/opencode/src/tool/registry.ts`). |
| **RiceCoder** | workflows crate does not define agent tool enablement/disablement rules. |
| **Fix required** | Add an agent permission model (or compatibility adapter) that can:
- express skill permission rules
- disable/hide the skill tool when fully denied.

---

## RiceCoder Extras to KEEP

| ID | Feature | Location |
|----|---------|----------|
| KEEP-17-01 | Workflow approvals with timeouts and request state tracking | `projects/ricecoder/crates/ricecoder-workflows/src/approval.rs` |
| KEEP-17-02 | Workflow step model supports tool execution via MCP (`StepType::Mcp`) | `projects/ricecoder/crates/ricecoder-workflows/src/models.rs` |

---

## Implementation Priority (for parity)

1. **G-17-01** (Critical) — Skill discovery + registry
2. **G-17-02** (Critical) — `skill` tool interface
3. **G-17-03** (Critical) — wildcard allow/deny/ask semantics
4. **G-17-04** (Critical) — per-session approval caching
5. **G-17-10** (Critical) — output formatting parity
6. **G-17-12** (Critical) — agent permission integration
7. **G-17-05** (High) — config directory search parity
8. **G-17-11** (High) — dynamic tool description listing
9. **G-17-06** (High) — duplicate name collision behavior
10. **G-17-09** (High) — preserve “skill is data” threat model
11. **G-17-07** (Medium) — error taxonomy
12. **G-17-08** (Medium) — CLI list command
