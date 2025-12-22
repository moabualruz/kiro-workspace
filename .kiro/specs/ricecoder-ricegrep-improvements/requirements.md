# RiceGrep CLI Improvements — Requirements Specification

## Introduction

This specification defines a complete, self-contained upgrade plan for the RiceGrep CLI experience, plugin lifecycle, operational controls, and documentation. The requirements generalize core CLI and operator needs first, then specialize them into detailed command flows so the specification remains usable even if surrounding context is lost.

### System Purpose and Boundaries

**Purpose**: Provide a predictable, automation-friendly RiceGrep CLI and assistant plugin lifecycle with documented observability and operations behavior.

**Primary Audience**: RiceGrep operators, automation engineers, and assistant integrators.

**Boundaries**: The system does NOT:
- Introduce new storage engines
- Modify crates outside `projects/ricecoder/crates/ricegrep`
- Alter observability payload shapes beyond existing contracts

### High-Level Responsibility Model

**Human Responsibilities**:
- Configure RiceGrep CLI usage and environment overrides
- Review documentation and validate plugin installs
- Approve destructive operations (replace/install/uninstall) when required

**Tool/Automation Responsibilities**:
- Enforce consistent CLI verbs, flags, and help output
- Execute plugin lifecycle operations with authentication gates and safety checks
- Preserve watch/index/replace behaviors and telemetry contracts

---

## Research Summary

**Local Sources**:
- `context/current-cli.md`
- `context/gap-analysis.md`
- `context/plugin-research.md`
- `context/plugin-best-practices.md`
- `.kiro/archived-crates/ricegrep-legacy/ricegrep/README.md`
- `projects/ricecoder/crates/ricegrep/README.md`
- `projects/ricecoder.wiki/RiceGrep-Operations.md`

**Web Sources**:
- `https://clig.dev/`
- `https://docs.npmjs.com/cli/v10/commands/npm-install`

**Key Findings**:
- The CLI must keep a shared flag registry and consistent help output across subcommands, with stdout/stderr separation for automation.
- Plugin install/uninstall flows are two-phase (platform registration + runtime hook updates) and require authentication plus touched-file reporting.
- Operational commands (`watch`, `index`, `replace`, `mcp`) must preserve legacy knobs and observability endpoints.
- Web guidance stresses discoverable help, examples, and deterministic output; install workflows benefit from explicit version pinning syntax.

---

## Glossary

- **RiceGrep_CLI**: The command-line interface exposed by `ricegrep`.
- **Assistant_Plugin**: Assistant-specific integration (Claude Code, OpenCode, Codex, Factory Droid).
- **Configuration_Cascade**: CLI > `RICEGREP_*` env > local `.ricegrep.toml` > global `.ricecoder/.ricegrep.toml` > defaults.
- **State_Directory**: The `.ricecoder/.ricegrep/` storage tree used for state and plugin artifacts.
- **Observability_Endpoints**: HTTP endpoints `/metrics`, `/metrics/history`, `/alerts`, `/alerts/{name}/ack`, `/alerts/{name}/resolve`, `/health`, `/admin/command`, `/benchmarks/run` and related telemetry.

---

## Requirements

### Requirement R.1: CLI Command Language and Shared Flags (Functional)

**ID**: R.1

**Intent**: Ensure every RiceGrep subcommand shares consistent verbs, flags, and help semantics.

**User Story**: As a RiceGrep operator, I want every subcommand to follow familiar verbs, share flag semantics, and emit consistent help so automation and humans interact with a predictable CLI.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL expose the documented verbs (`search`, `watch`, `index`, `replace`, `plugin`, `mcp`, `process`, `install`, `uninstall`, plus the legacy ripgrep-compatible entry point).
2. THE RiceGrep_CLI SHALL maintain a normalized flag registry that includes `--quiet`, `--dry-run`, `--max-file-size`, `--no-rerank`, `--json`, `--force`, `--help`, and `--version` across applicable subcommands.
3. WHEN a shared flag is available in multiple commands, THE RiceGrep_CLI SHALL present the same flag name, default, and description in each help output.
4. WHERE the legacy ripgrep-compatible entry point is used, THE RiceGrep_CLI SHALL honor the same shared flags and output contracts as the modern subcommands.

**Dependencies**:
- `context/current-cli.md`
- `context/plugin-best-practices.md`

**Constraints**:
- Must preserve existing CLI verbs and aliases.

**Trace**:
- `context/current-cli.md`
- `context/plugin-best-practices.md`

---

### Requirement R.2: Help and UX Output Consistency (UX)

**ID**: R.2

**Intent**: Provide predictable, discoverable help output aligned to CLI UX best practices.

**User Story**: As a CLI user, I want help output that is consistent and example-driven so I can quickly discover how to use each command.

**Acceptance Criteria**:
1. WHEN a command is invoked with `--help`/`-h`/`help`, THE RiceGrep_CLI SHALL display concise descriptions and 2-3 bulleted examples aligned to CLI UX guidance.
2. WHEN a command is invoked with no arguments and required inputs are missing, THE RiceGrep_CLI SHALL print a short usage summary plus a pointer to `--help`.
3. WHEN commands emit progress for long-running tasks, THE RiceGrep_CLI SHALL write progress to `stderr` and keep `stdout` machine-readable.
4. WHEN a user provides invalid input, THE RiceGrep_CLI SHALL emit actionable error messages without stack traces by default.

**Dependencies**:
- `context/plugin-best-practices.md`
- `context/current-cli.md`

**Constraints**:
- Help output must remain deterministic across platforms.

**Trace**:
- `context/plugin-best-practices.md`
- `context/current-cli.md`
- `https://clig.dev/`

---

### Requirement R.3: Output, Exit Codes, and Configuration Cascade (Functional)

**ID**: R.3

**Intent**: Preserve deterministic output channels, exit codes, and configuration precedence across all commands.

**User Story**: As an automation engineer, I want RiceGrep to keep deterministic output streams, exit codes, and configuration precedence so scripts remain stable across upgrades.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL emit machine-readable command results to `stdout` and diagnostics, progress, and spinners to `stderr` for every subcommand.
2. WHEN a command completes successfully, THE RiceGrep_CLI SHALL return exit code 0, and WHEN a command fails, THE RiceGrep_CLI SHALL return a non-zero exit code aligned to existing failure modes.
3. WHEN both a CLI flag and a `RICEGREP_*` environment override are set, THE RiceGrep_CLI SHALL honor the CLI flag value.
4. WHEN a local `.ricegrep.toml` and global `.ricecoder/.ricegrep.toml` both define a value, THE RiceGrep_CLI SHALL honor the local value.
5. WHERE defaults are used, THE RiceGrep_CLI SHALL apply built-in defaults only after evaluating CLI flags, environment variables, local config, and global config in order.

**Dependencies**:
- `context/current-cli.md`
- `context/gap-analysis.md`

**Constraints**:
- Must retain the existing configuration cascade order.

**Trace**:
- `context/current-cli.md`
- `context/gap-analysis.md`

---

### Requirement R.4: Legacy Ripgrep Compatibility (Functional)

**ID**: R.4

**Intent**: Keep drop-in compatibility with ripgrep-style usage while aligning with the shared flag registry.

**User Story**: As a legacy ripgrep user, I want RiceGrep to accept legacy arguments and behave the same as before so existing scripts keep working.

**Acceptance Criteria**:
1. WHEN the legacy entry point is used (e.g., `ricegrep PATTERN PATH`), THE RiceGrep_CLI SHALL map to the same internal command pipeline as `ricegrep search`.
2. WHEN legacy flags are used, THE RiceGrep_CLI SHALL preserve existing flag names, defaults, and output semantics.
3. WHERE a legacy flag overlaps a shared flag, THE RiceGrep_CLI SHALL treat them as identical aliases.

**Dependencies**:
- `context/current-cli.md`
- `context/legacy-operations.md`

**Constraints**:
- Must preserve existing exit code semantics for ripgrep compatibility.

**Trace**:
- `context/current-cli.md`
- `context/legacy-operations.md`

---

### Requirement R.5: Operational Workflows for Search/Watch/Index/Replace (Functional + UX)

**ID**: R.5

**Intent**: Preserve operational workflows and knobs that operators rely on for safe indexing and replace operations.

**User Story**: As an operations engineer, I want watch/index/replace workflows to keep the same safety controls and progress indicators so I can run them safely in automation.

**Acceptance Criteria**:
1. THE `watch`, `index`, `replace`, and `mcp` commands SHALL reuse legacy knobs (`--max-file-size`, `--ignore-file`, `.ricegrepignore`, `--force`, `--dry-run`, `--quiet`, `--no-rerank`).
2. THE `index` command SHALL continue to expose the `--build`, `--update`, `--status`, and `--clear` verbs.
3. THE `replace` command SHALL support preview/dry-run mode, lock impacted files during mutation, and require explicit `--force` to apply edits.
4. WHEN watch/index operations are running, THE RiceGrep_CLI SHALL emit spinners, progress stats, and `stderr` diagnostics to reflect liveness and resource usage.
5. WHERE `ricegrep mcp` is invoked, THE RiceGrep_CLI SHALL start watch mode after the documented delay so assistant indexes remain fresh.

**Dependencies**:
- `context/current-cli.md`
- `context/gap-analysis.md`
- `context/legacy-operations.md`

**Constraints**:
- Must preserve existing `.ricegrepignore` semantics and ignore precedence.

**Trace**:
- `context/current-cli.md`
- `context/gap-analysis.md`
- `context/legacy-operations.md`

---

### Requirement R.6: Assisted Plugin Lifecycle (Functional)

**ID**: R.6

**Intent**: Define a consistent, authenticated plugin install/uninstall lifecycle that mirrors legacy behavior.

**User Story**: As an operator integrating RiceGrep with an assistant, I want plugin install/uninstall to follow the two-phase legacy flow and surface authentication/progress so assistants see fresh data immediately.

**Acceptance Criteria**:
1. WHEN running `ricegrep plugin install <assistant>` or `ricegrep plugin uninstall <assistant>`, THE RiceGrep_CLI SHALL perform a two-phase flow covering marketplace/tool registration and runtime hook updates as documented in the research notes.
2. WHEN installing Claude Code, THE RiceGrep_CLI SHALL include marketplace registration and plugin install steps consistent with `context/plugin-research.md`.
3. WHEN installing OpenCode or Codex, THE RiceGrep_CLI SHALL register the MCP tool and update the assistant configuration files documented in `context/plugin-research.md`.
4. WHEN installing Factory Droid, THE RiceGrep_CLI SHALL update hook/skill assets and merge `settings.json` entries as documented in `context/plugin-research.md`.
5. WHEN a plugin command mutates global state, THE RiceGrep_CLI SHALL require authentication and emit a list of touched files (e.g., `AGENTS.md`, `~/.config/opencode/opencode.json`, `.factory/settings.json`).
6. WHERE an optional version tag is supplied (e.g., `assistant@<tag>`), THE RiceGrep_CLI SHALL honor the version pin and report it in the command output.
7. ON successful install, THE RiceGrep_CLI SHALL restart `ricegrep watch` or the MCP background worker, and ON uninstall, it SHALL remove marketplace/tool registrations and auto-watch hooks while reporting each cleanup step.
8. WHERE operations mutate state, THE RiceGrep_CLI SHALL support `--dry-run`, `--force`, `--quiet`, and `--no-rerank`.

**Dependencies**:
- `context/plugin-research.md`
- `context/gap-analysis.md`
- `context/plugin-best-practices.md`

**Constraints**:
- Must not introduce new persistence locations beyond the State_Directory.

**Trace**:
- `context/plugin-research.md`
- `context/gap-analysis.md`
- `context/plugin-best-practices.md`
- `https://docs.npmjs.com/cli/v10/commands/npm-install`

---

### Requirement R.7: Authentication, Safety, and Consent (Non-Functional + UX)

**ID**: R.7

**Intent**: Ensure state-mutating operations are gated and transparent to operators.

**User Story**: As an operator, I want plugin and replace actions to require authentication and to clearly state what will change so I can trust automation.

**Acceptance Criteria**:
1. WHEN a command mutates global config or assistant files, THE RiceGrep_CLI SHALL require authentication before any write is performed.
2. WHEN destructive operations are requested without `--force`, THE RiceGrep_CLI SHALL explain the required confirmation steps and exit with a non-zero code.
3. WHEN running `--dry-run`, THE RiceGrep_CLI SHALL report planned changes without performing any filesystem writes.
4. WHEN a command changes state, THE RiceGrep_CLI SHALL list all files touched and the action taken (create/update/delete).

**Dependencies**:
- `context/plugin-research.md`
- `context/plugin-best-practices.md`

**Constraints**:
- Must keep authentication prompts non-interactive when `stdin` is not a TTY.

**Trace**:
- `context/plugin-research.md`
- `context/plugin-best-practices.md`
- `https://clig.dev/`

---

### Requirement R.8: Observability and Admin Surfaces (Functional)

**ID**: R.8

**Intent**: Preserve operational observability endpoints and admin workflows.

**User Story**: As an operations engineer, I want RiceGrep’s telemetry and admin endpoints to remain consistent so dashboards and tooling do not break.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL continue to serve Observability_Endpoints and retain existing payload shapes and telemetry wiring via `VectorTelemetry`, `VectorMetrics`, and `AlertManager`.
2. WHEN `ricegrep mcp` or other long-running commands run, THE system SHALL continue to emit progress and telemetry updates at the same cadence as the current implementation.
3. THE admin endpoints SHALL continue to emit `AdminCommandResponse` payloads with `LexicalIngestStats` where applicable.

**Dependencies**:
- `context/current-cli.md`
- `projects/ricecoder.wiki/RiceGrep-Operations.md`

**Constraints**:
- Must preserve existing endpoint URLs and schemas.

**Trace**:
- `context/current-cli.md`
- `projects/ricecoder.wiki/RiceGrep-Operations.md`

---

### Requirement R.9: Documentation and Traceability (Functional + UX)

**ID**: R.9

**Intent**: Provide operator-facing documentation that is complete, example-driven, and traceable to research sources.

**User Story**: As a document owner, I want the RiceGrep README, wiki, and operations docs to describe the standardized CLI wording, plugin lifecycle, configuration cascade, and observability knobs added by this spec so operators have end-to-end guidance.

**Acceptance Criteria**:
1. THE RiceGrep docs (`projects/ricecoder/crates/ricegrep/README.md`, `projects/ricecoder.wiki/RiceGrep-Operations.md`, etc.) SHALL describe each standardized command, shared flag, and example usage introduced by this spec.
2. THE documentation SHALL describe the assisted plugin flow requirements (authentication, marketplace/tool registration, hook updates, auto-watch restarts) and list the assistant-specific artifacts involved.
3. THE documentation SHALL describe the Configuration_Cascade order and list the supported `RICEGREP_*` environment overrides.
4. THE documentation SHALL state that RiceGrep relies on the State_Directory for indexes, plugins, and operational artifacts.
5. THE documentation SHALL cite the context research files and relevant external sources so future reviews can trace decision rationale.

**Dependencies**:
- `context/current-cli.md`
- `context/plugin-research.md`
- `context/plugin-best-practices.md`

**Constraints**:
- Documentation must stay within the existing RiceGrep docs.

**Trace**:
- `context/current-cli.md`
- `context/plugin-research.md`
- `context/plugin-best-practices.md`

---

### Requirement R.10: CLI Workflow Transparency (UX)

**ID**: R.10

**Intent**: Make complex workflows understandable through consistent step-by-step output.

**User Story**: As an operator, I want long-running workflows (install, index, replace) to show progress and next steps so I can monitor or automate them safely.

**Acceptance Criteria**:
1. WHEN a workflow spans multiple steps, THE RiceGrep_CLI SHALL emit a numbered or labeled progress sequence (start, in-progress, success/failure) to `stderr`.
2. WHEN a workflow completes, THE RiceGrep_CLI SHALL summarize the outcome and suggest the next relevant command (e.g., `ricegrep watch`, `ricegrep index --status`).
3. WHEN a workflow fails, THE RiceGrep_CLI SHALL emit a single-line summary followed by actionable recovery steps.

**Dependencies**:
- `context/plugin-best-practices.md`
- `context/legacy-operations.md`

**Constraints**:
- Output must remain compatible with `--quiet` and `--json` modes.

**Trace**:
- `context/plugin-best-practices.md`
- `context/legacy-operations.md`
- `https://clig.dev/`

---

### Requirement R.11: Non-Functional Reliability and Performance (Non-Functional)

**ID**: R.11

**Intent**: Ensure the CLI remains reliable and predictable under automation workloads.

**User Story**: As an automation engineer, I want RiceGrep to stay deterministic and responsive so CI and production workflows do not regress.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL remain deterministic in output ordering for machine-readable outputs.
2. WHEN AI features are unavailable or fail, THE RiceGrep_CLI SHALL fall back to deterministic ranking without failing the command.
3. THE RiceGrep_CLI SHALL keep long-running operations responsive by emitting periodic progress updates to `stderr`.
4. THE RiceGrep_CLI SHALL preserve existing performance targets documented in the legacy README and current operations docs.

**Dependencies**:
- `context/current-cli.md`
- `context/legacy-operations.md`

**Constraints**:
- Must not introduce new performance regressions in watch/index/replace.

**Trace**:
- `context/current-cli.md`
- `context/legacy-operations.md`

---

### Requirement R.12: Security and Data Handling (Non-Functional)

**ID**: R.12

**Intent**: Maintain secure handling of authentication, state mutations, and data paths.

**User Story**: As a security-conscious operator, I want RiceGrep to protect sensitive operations and avoid hidden state changes.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL not introduce new persistence locations beyond the State_Directory.
2. THE RiceGrep_CLI SHALL avoid accepting secrets directly via CLI flags for plugin authentication and instead rely on existing authentication mechanisms.
3. THE RiceGrep_CLI SHALL log the exact file paths it writes when modifying assistant configurations.

**Dependencies**:
- `context/plugin-research.md`
- `context/plugin-best-practices.md`

**Constraints**:
- Must preserve existing authentication flows.

**Trace**:
- `context/plugin-research.md`
- `context/plugin-best-practices.md`
- `https://clig.dev/`

---

### Requirement R.13: Ripgrep-Compatible Flags and Output (Functional)

**ID**: R.13

**Intent**: Ensure the CLI implements the ripgrep-compatible flag surface claimed by the docs.

**User Story**: As a ripgrep user, I want RiceGrep to accept familiar flags and output formats so existing scripts continue to run without modification.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL accept documented ripgrep flags (`--ignore-case`, `--line-number`, `--context`, `--count`, `--files`, `--files-with-matches`, etc.) and map them to the search pipeline.
2. WHEN legacy mode is used, THE RiceGrep_CLI SHALL return exit codes consistent with ripgrep semantics for match/no match/error.
3. THE RiceGrep_CLI SHALL provide text and JSON output formats consistent with the documented examples.

**Dependencies**:
- `context/current-cli.md`
- `context/legacy-operations.md`
- `projects/ricecoder/crates/ricegrep/README.md`
- `projects/ricecoder.wiki/RiceGrep.md`

**Constraints**:
- Must not remove existing legacy-compatible flags.

**Trace**:
- `context/current-cli.md`
- `context/legacy-operations.md`
- `projects/ricecoder/crates/ricegrep/README.md`
- `projects/ricecoder.wiki/RiceGrep.md`

---

### Requirement R.14: AI Feature Flags and Search Enhancements (Functional)

**ID**: R.14

**Intent**: Implement AI search features claimed in user-facing docs.

**User Story**: As a power user, I want to use natural-language queries, answer generation, and deterministic fallback controls through the CLI so AI enhancements are explicit and predictable.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL expose `--ai-enhanced`, `--natural-language`, `--answer`, `--content`, and `--no-rerank` flags that map to search behavior.
2. WHEN AI features are disabled (flag or config), THE system SHALL fall back to deterministic ranking without failing the command.
3. THE RiceGrep_CLI SHALL document the behavior and limits of each AI flag in `--help` output.

**Dependencies**:
- `context/current-cli.md`
- `context/legacy-operations.md`
- `projects/ricecoder.wiki/RiceGrep.md`

**Constraints**:
- Must not require AI dependencies to execute baseline search.

**Trace**:
- `context/current-cli.md`
- `context/legacy-operations.md`
- `projects/ricecoder.wiki/RiceGrep.md`

---

### Requirement R.15: Skill Export and MCP Lifecycle (Functional)

**ID**: R.15

**Intent**: Provide the MCP lifecycle and skill export capabilities claimed in docs.

**User Story**: As an assistant integrator, I want to export skills and manage MCP lifecycle so integrations can be audited and refreshed.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL expose `ricegrep mcp` and `ricegrep export-skills` commands as documented.
2. WHEN `ricegrep mcp` runs, THE CLI SHALL start the server and optionally auto-start watch mode.
3. WHEN `ricegrep export-skills` runs, THE CLI SHALL emit skill definitions in JSON or YAML as requested.

---

### Requirement R.20: MCP Tool Parity with OpenCode Built-ins (Functional)

**ID**: R.20

**Intent**: Provide MCP tools that can replace OpenCode built-ins for file search/navigation.

**User Story**: As an OpenCode user, I want RiceGrep MCP tools that cover `grep`, `glob`, `list`, and `read` so I can use RiceGrep’s fast indexing instead of generic tools.

**Acceptance Criteria**:
1. THE RiceGrep MCP server SHALL expose tools equivalent to `grep`, `glob`, `list`, and `read` with deterministic outputs.
2. WHERE safe edit/replace is supported, THE MCP server SHALL expose an `edit` or `patch`-equivalent tool that maps to `ricegrep replace` safeguards.
3. THE tools SHALL honor ignore patterns and default to repository-aware search.
4. THE MCP tool descriptions SHALL match OpenCode’s tool schema expectations for drop-in replacement.

**Dependencies**:
- `context/plugin-best-practices.md`
- `https://opencode.ai/docs/tools/`

**Constraints**:
- MCP tools must remain opt-in and not override OpenCode defaults unless configured.

**Trace**:
- `context/plugin-best-practices.md`
- `https://opencode.ai/docs/tools/`

**Dependencies**:
- `context/legacy-operations.md`
- `projects/ricecoder.wiki/RiceGrep.md`
- `.kiro/archived-crates/ricegrep-legacy/ricegrep/README.md`

**Constraints**:
- Skill export must remain deterministic and machine-readable.

**Trace**:
- `context/legacy-operations.md`
- `projects/ricecoder.wiki/RiceGrep.md`
- `.kiro/archived-crates/ricegrep-legacy/ricegrep/README.md`

---

### Requirement R.21: Dual Tool Variants for Drop-in and Natural Language Search (Functional)

**ID**: R.21

**Intent**: Provide both drop-in-compatible MCP tools and natural-language-aware variants without forcing overrides.

**User Story**: As an agent integrator, I want a schema-compatible drop-in tool set plus explicit natural-language search tools so I can preserve compatibility while enabling semantic queries.

**Acceptance Criteria**:
1. THE RiceGrep MCP server SHALL expose drop-in tool variants that match OpenCode schemas and semantics for `grep`, `glob`, `list`, `read`, and safe `edit`/`patch` where supported.
2. THE RiceGrep MCP server SHALL expose at least one natural-language-aware search tool with explicit NL query/answer flags (e.g., `nl_search`, `semantic_search`) distinct from the drop-in tools.
3. THE natural-language tools SHALL be opt-in and SHALL NOT override built-in tools unless explicitly configured by the operator.
4. THE tool documentation SHALL describe when to use drop-in vs natural-language variants and warn that performance claims are unverified unless benchmark data is available.

**Dependencies**:
- `context/plugin-best-practices.md`
- `projects/mgrep/README.md`

**Constraints**:
- Tool overrides must remain opt-in.
- Performance claims must be treated as hypotheses without benchmark artifacts.

**Trace**:
- `context/plugin-best-practices.md`
- `projects/mgrep/README.md`

---

### Requirement R.22: MCP Default Mode with Gateway Support (Functional)

**ID**: R.22

**Intent**: Default MCP to stdout mode with optional configurable gateway, supporting all gateway output types and responses.

**User Story**: As an assistant integrator, I want MCP to default to stdout for local use but support gateway for remote or advanced features, with full compatibility to gateway responses.

**Acceptance Criteria**:
1. THE `ricegrep mcp` command SHALL default to stdout MCP server mode without requiring a gateway.
2. THE MCP server SHALL support an optional `--gateway` flag to proxy requests to a configurable RiceGrep gateway endpoint.
3. WHEN using gateway mode, THE MCP SHALL support all output types and response formats provided by the gateway (JSON, text, structured data).
4. THE MCP SHALL fall back gracefully if the gateway is unreachable, providing local-only responses where possible.
5. THE CLI help SHALL document the gateway option and its benefits.

**Dependencies**: R.15, R.20, R.21
**Constraints**: No new dependencies without approval; use existing rmcp and reqwest.
**Trace**: D13, D18, D19

---

### Requirement R.23: Local-First Execution with Feature-Gated Server Mode (Functional)

**ID**: R.23

**Intent**: Keep RiceGrep local-first while allowing an explicit, feature-gated server mode when operators choose to enable it.

**User Story**: As an operator, I want RiceGrep to search locally by default and only use a server when I explicitly enable it so I avoid accidental remote dependencies.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL execute local search and index operations by default without contacting a server endpoint.
2. WHEN a server endpoint flag or config is supplied, THE RiceGrep_CLI SHALL only attempt remote requests if the server feature is enabled at build time.
3. WHEN server mode is requested but the server feature is disabled, THE RiceGrep_CLI SHALL emit an actionable error message and exit non-zero without making remote requests.
4. THE RiceGrep_CLI SHALL preserve local index usage even when server mode is enabled, unless explicitly overridden.

**Dependencies**:
- `context/legacy-operations.md`
- `projects/ricecoder/crates/ricegrep/README.md`

**Constraints**:
- Server mode remains opt-in and feature-gated.
- No new dependencies without approval; reuse existing crates.

**Trace**:
- `context/legacy-operations.md`
- `projects/ricecoder/crates/ricegrep/README.md`

---

### Requirement R.24: Local E2E System Test Harness (Quality)

**ID**: R.24

**Intent**: Provide a repeatable, local end-to-end test that validates the RiceGrep CLI flows without a server dependency.

**User Story**: As a developer, I want a local E2E test harness that runs the CLI end-to-end and reports JSON results so I can validate full workflows quickly.

**Acceptance Criteria**:
1. THE E2E harness SHALL clone or copy `projects/ricecoder` into an isolated test workspace before running flows.
2. THE harness SHALL execute `index` (build/update/status/clear), `search`, `files`, `replace`, `watch`, and `mcp` flows against the test workspace using local mode.
3. THE harness SHALL execute plugin `install`/`uninstall` flows using user-overridden config paths to avoid touching real user state.
4. THE harness SHALL emit a single JSON report containing per-step status, expected vs actual output, and failure diagnostics when a step fails.
5. THE harness SHALL exit non-zero when any step fails.

**Dependencies**:
- `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`
- `projects/ricecoder/crates/ricegrep/src/bin/installer/mod.rs`

**Constraints**:
- Must not depend on a running server.
- No new dependencies without approval; reuse existing crates.

**Trace**:
- `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`
- `projects/ricecoder/crates/ricegrep/src/bin/installer/mod.rs`

---

### Requirement R.16: Configuration Surface and Documentation Accuracy (Functional)

**ID**: R.16

**Intent**: Align documented configuration keys and CLI behavior with implemented support.

**User Story**: As an operator, I want the configuration docs to match what the CLI actually reads so I can reliably configure RiceGrep.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL document only the configuration keys it actually reads.
2. WHEN configuration keys are added, THE CLI SHALL validate and apply them across commands consistently.
3. THE RiceGrep documentation SHALL reconcile claimed features with implemented behavior or mark them as planned per spec.

**Dependencies**:
- `projects/ricecoder/crates/ricegrep/README.md`
- `projects/ricecoder.wiki/RiceGrep.md`
- `projects/ricecoder.wiki/RiceGrep-Operations.md`

**Constraints**:
- Documentation updates must not invent unimplemented behavior.

**Trace**:
- `projects/ricecoder/crates/ricegrep/README.md`
- `projects/ricecoder.wiki/RiceGrep.md`
- `projects/ricecoder.wiki/RiceGrep-Operations.md`

---

### Requirement R.17: GPU Acceleration Planning (Functional)

**ID**: R.17

**Intent**: Document that GPU acceleration is planned but not implemented yet, including rationale and future direction.

**User Story**: As an operator, I want clarity on GPU acceleration status so I can plan infrastructure without assuming unsupported capabilities.

**Acceptance Criteria**:
1. THE RiceGrep documentation SHALL explain that GPU acceleration is not implemented in the current CLI/runtime.
2. THE documentation SHALL record why GPU acceleration is deferred and outline the intended future configuration approach.
3. THE documentation SHALL make clear that CPU-only behavior is the current default.

**Dependencies**:
- `projects/ricecoder/crates/ricegrep/src/vector/embeddings.rs`

**Constraints**:
- GPU acceleration must remain opt-in when implemented in the future.

**Trace**:
- `projects/ricecoder/crates/ricegrep/src/vector/embeddings.rs`

---

### Requirement R.18: Ripgrep Subcommand Alias (Functional)

**ID**: R.18

**Intent**: Provide explicit ripgrep-compatible subcommands (`rg`/`ripgrep`) for clarity.

**User Story**: As a ripgrep user, I want to call `ricegrep rg` or `ricegrep ripgrep` so it is explicit I am using ripgrep-compatible behavior.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL expose `ricegrep rg` and/or `ricegrep ripgrep` subcommands that map to legacy search behavior.
2. THE subcommand SHALL accept the same flags and exit codes as legacy mode.
3. THE CLI help SHALL document the ripgrep subcommand alias.

**Dependencies**:
- `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`

**Constraints**:
- Must not change existing positional legacy behavior.

**Trace**:
- `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`

---

### Requirement R.19: File and Folder Name Search (Functional)

**ID**: R.19

**Intent**: Support searching file and directory names independently of content.

**User Story**: As a user, I want to search for files or folders by name so I can locate resources without scanning content.

**Acceptance Criteria**:
1. THE RiceGrep_CLI SHALL expose a command/flag to search file and folder names (non-content search).
2. THE search SHALL support glob patterns and case-sensitivity controls aligned with the CLI flag registry.
3. WHEN file/folder search runs, THE CLI SHALL return deterministic results and exit codes consistent with content search.

**Dependencies**:
- `projects/ricecoder/crates/ricegrep/src/chunking/repository.rs`
- `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`

**Constraints**:
- File/folder search must not require indexing to return results.

**Trace**:
- `projects/ricecoder/crates/ricegrep/src/chunking/repository.rs`
- `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`
