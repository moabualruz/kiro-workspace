# RiceGrep CLI Improvements — Design Document

## Overview

This design defines a complete implementation blueprint for standardizing the RiceGrep CLI, plugin lifecycle, operational controls, and documentation updates while preserving existing storage, configuration, and observability behavior. It generalizes the CLI architecture and then specializes workflows for search, watch/index/replace, and assistant plugin integration.

---

## Design Metadata

- **Design ID**: ricegrep-cli-improvements
- **Requirement Links**: R.1, R.2, R.3, R.4, R.5, R.6, R.7, R.8, R.9, R.10, R.11, R.12
- **Rationale**: Preserve legacy behaviors while aligning CLI ergonomics, plugin lifecycle flows, and documentation to best-practice guidance captured in the research notes.
- **Architecture Semantics**: No new storage systems; existing CLI output contract remains (data on `stdout`, diagnostics on `stderr`); configuration cascade preserved.
- **Testing Notes**: Validate CLI help output, option propagation, plugin flows, operational workflows, and observability endpoints through existing CLI and integration tests plus documentation review.

---

## D1. Command Registry and Verb Mapping

Define a centralized command registry that lists all supported verbs (`search`, `watch`, `index`, `replace`, `plugin`, `mcp`, `process`, `install`, `uninstall`) plus the legacy ripgrep-compatible entry point. Each command pulls shared flag definitions from the registry to ensure consistent defaults, names, and descriptions across the CLI. The legacy entry point delegates to the same shared registry and maps legacy options to the same internal pipeline.

Design details:
- Maintain a shared flag catalog with explicit applicability per subcommand.
- Ensure legacy aliases map to shared flags without changing output formats.
- Keep verb ordering consistent across help output and documentation.

---

## D2. Help Output and UX Surface

Standardize help output so each command lists the same shared flags in a consistent order, uses short descriptions, and includes 2-3 bulleted examples. The help output surfaces the configuration cascade summary and points operators to documentation for details. Error messages should be actionable, concise, and avoid stack traces by default.

Design details:
- Provide concise usage text when required args are missing.
- Emit example-driven help aligned with CLI UX guidance.
- Include a brief next-step hint after successful workflows.

---

## D3. Output Contracts and Configuration Cascade

Enforce output contracts and configuration precedence in the CLI execution layer. Results are emitted to `stdout`, progress and diagnostics to `stderr`, and exit codes follow existing failure mappings. The cascade evaluation order is CLI flags, `RICEGREP_*` environment variables, local `.ricegrep.toml`, global `.ricecoder/.ricegrep.toml`, then defaults. The command pipeline validates overrides and reports invalid values in `stderr` while maintaining deterministic exit codes.

Design details:
- Shared output utilities enforce `stdout` vs `stderr` routing.
- Configuration resolution logic is centralized and reused by all commands.
- `--json` output is reserved for machine-readable result payloads only.

---

## D4. Operational Workflow Design (Search/Watch/Index/Replace/MCP)

Preserve operational knobs and workflows for `search`, `watch`, `index`, `replace`, and `mcp`. The workflow design must follow legacy behavior with shared flags, safety controls, and progress output.

Workflow details:
- **Search**: accepts ripgrep-compatible arguments and shared flags, supports AI-enhanced modes with deterministic fallback.
- **Watch**: runs background indexing with periodic progress to `stderr`, honors `--quiet`, `--max-file-size`, `--ignore-file`, and `.ricegrepignore`.
- **Index**: supports `--build`, `--update`, `--status`, `--clear` and shares progress, dry-run, and force semantics.
- **Replace**: requires preview/dry-run by default, locks files during mutation, and requires explicit `--force` for edits.
- **MCP**: starts MCP server, then starts watch mode after the documented delay for continuous indexing.

---

## D5. Assisted Plugin Lifecycle Orchestration

Implement a two-phase plugin lifecycle per assistant: marketplace/tool registration followed by runtime hook updates. Each flow requires authentication and surfaces touched files, version pinning, and restart steps.

Flow details:
- **Claude Code**: marketplace add/remove and plugin install/uninstall; report version requirements and outcomes.
- **OpenCode**: manage tool definition file and MCP registration in `~/.config/opencode/opencode.json`.
- **Codex**: manage MCP registration and skill entries in `~/.codex/AGENTS.md`.
- **Factory Droid**: merge hooks and skills into `.factory/settings.json`, ensuring idempotent updates.

---

## D6. Authentication and Safety Gates

All state-mutating actions require authentication checks and explicit operator intent. Dry-run mode describes planned changes without writes. Force mode confirms destructive operations. The CLI logs every touched file with action type and respects `--quiet` to minimize output.

Design details:
- Authentication guard executes before filesystem or registry mutations.
- `--dry-run` produces a diff-like preview with the same ordering as real operations.
- `--force` removes interactive prompts in non-TTY sessions.

---

## D7. Observability and Admin Surface Preservation

Preserve endpoint URLs, payload shapes, and telemetry wiring (`VectorTelemetry`, `VectorMetrics`, `AlertManager`). The CLI keeps emitting progress and liveness signals while operations run. Admin endpoints continue to return `AdminCommandResponse` with `LexicalIngestStats` for telemetry consumers.

Design details:
- No schema changes for `/metrics`, `/metrics/history`, `/alerts`, `/alerts/{name}/ack`, `/alerts/{name}/resolve`, `/health`, `/admin/command`, `/benchmarks/run`.
- MCP and watch flows keep telemetry cadence intact.

---

## D8. Documentation and Traceability Updates

Update RiceGrep documentation to include standardized commands, shared flags, configuration cascade, plugin lifecycle steps, and observability controls. Each doc section includes example commands and references to the research context files. Documentation reiterates the State_Directory constraint and the absence of new database dependencies.

Design details:
- Align README and wiki with the new CLI help output.
- Provide operator-focused examples for each command group.
- Add explicit trace references to context sources.

---

## D9. Workflow Sequences (End-to-End)

Define explicit step-by-step workflows to ensure predictable UX and automation:

- **Search (legacy or subcommand)**: parse args -> resolve config -> execute search -> emit results to `stdout` -> emit progress/logs to `stderr` -> exit with appropriate code.
- **Index build**: validate paths -> resolve config -> optional dry-run summary -> build index -> emit progress + completion summary -> update telemetry.
- **Replace**: validate target -> preview (dry-run) -> request `--force` for apply -> lock files -> apply edits -> emit summary + touched files.
- **Plugin install**: authenticate -> register marketplace/tool -> update hooks/config -> emit touched files -> restart watch/MCP -> emit next steps.
- **Plugin uninstall**: authenticate -> deregister marketplace/tool -> remove hooks/config -> emit touched files -> restart watch/MCP -> emit next steps.

---

## D10. Validation and Testing Strategy

Validate command help output, shared flag propagation, configuration precedence, plugin install/uninstall flows, operational workflow behaviors, and observability endpoints using existing CLI and integration test harnesses. Document validation results in the spec status and update the traceability matrix when tests or validations are completed.

---

## Architecture

### System Architecture

RiceGrep exposes a CLI layer that routes commands into shared configuration, search, indexing, and observability subsystems. The CLI remains a thin layer that reuses existing operational components and does not introduce new storage backends.

### Component Relationships

- CLI parser -> shared config resolver -> command execution pipeline
- Command pipelines -> search/index/replace services -> telemetry emitters
- Plugin lifecycle -> assistant integration adapters -> filesystem writes under State_Directory and assistant config locations

---

## Data Models

No new persistent data models are introduced. Existing telemetry, admin, and benchmarking payloads remain unchanged.

---

## Error Handling

Errors must be short, actionable, and routed to `stderr`. Failure modes map to existing exit codes. When errors are recoverable, the CLI suggests the next command or flag to resolve the issue.

---

## Testing Strategy

- CLI output tests for help and shared flag consistency
- Configuration precedence tests for flags/env/local/global/defaults
- Integration tests for plugin install/uninstall flows per assistant
- Operational tests for watch/index/replace workflows and telemetry endpoints

---

## Security Considerations

Authentication is required before any plugin install/uninstall or destructive replace action. CLI must not accept secrets via flags and must log touched files in mutation workflows.

---

## Performance Considerations

Long-running watch/index operations continue emitting progress without degrading throughput. Deterministic fallback behavior is preserved when AI features are unavailable.

---

## Deployment Strategy

No separate deployment changes are required; the CLI improvements ship with the existing RiceGrep release process.
