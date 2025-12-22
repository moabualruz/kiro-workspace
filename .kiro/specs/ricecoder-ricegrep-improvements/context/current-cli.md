# Research Notes — Current RiceGrep CLI

This note captures the commands, options, and behaviors already shipped in `projects/ricecoder/crates/ricegrep/README.md` so the new spec stays grounded in the current RiceGrep experience.

## Modern and Legacy CLI Features
- RiceGrep exposes both modern subcommands (`search`, `watch`, `plugin`, `install`, `mcp`, `index`, `process`) and a legacy ripgrep-compatible entry point so scripts and ingrained habits continue to work (README, top sections).  
- The CLI still includes quiet/dry-run flags, custom ignore-file support, size limits, and explicit `--no-rerank` controls to disable AI reranking, mirroring the expectations outlined in the legacy README and the existing code.
- `ricegrep watch`, `ricegrep index`, `ricegrep replace`, and `ricegrep ripgrep` share the same knobs for automation (progress indicators, `--max-file-size`, `.ricegrepignore`, `--quiet`, `--dry-run`, `--force`, `--no-rerank`), so the new requirements must align with that language.

## Plugin & MCP Integration
- `ricegrep plugin {install|uninstall} <assistant>` (with assistant aliases like `claude-code`, `opencode`, `codex`, `factory-droid`) already documents dual-phase flows (marketplace/MCP registration + hook/skill updates) and references artifacts such as `AGENTS.md`, `~/.config/opencode/opencode.json`, and `.factory/settings.json` for runtime updates.
- MCP exposure (`ricegrep mcp`) automatically starts watch mode after a short delay, keeping the assistant-facing index fresh, while skill exports (`ricegrep export-skills`) remain available for integration verification.

## Configuration & Storage Status Quo
- RiceGrep follows cascading configuration precedence: CLI > `RICEGREP_*` env > local `./.ricegrep.toml` > global `~/Documents/.ricecoder/.ricegrep.toml` > defaults, and stores indexes/plugins under `.ricecoder/.ricegrep/` plus optional artifacts for observational/backward compatibility.
- The CLI respects `.ricegrepignore`/`--ignore-file` patterns, so the spec must ensure these ignore behaviors are preserved without introducing new storage layers beyond what exists today.

## Observability & Operations Surface
- `/metrics`, `/metrics/history`, `/alerts`, `/alerts/{name}/ack|/resolve`, `/health`, `/admin/command`, `/benchmarks/run`, and load-testing outputs already exist in the current code, capturing telemetry via `VectorTelemetry`, `VectorMetrics`, and `AlertManager` (see `api/http.rs`, `vector/observability.rs`, `admin.rs`, `benchmarking.rs`).
- Admin commands return `AdminCommandResponse` payloads with `LexicalIngestStats`, and benchmarking persists `BenchmarkResult` records plus regression alerts via `RegressionDetector` so the spec should align requirement language with those exact endpoints and data flows.

## Documentation & Operator UX Notes (Local Sources)
- `projects/ricecoder/crates/ricegrep/README.md` frames RiceGrep as a ripgrep-compatible CLI with modern subcommands, emphasizes AI-aware ranking with deterministic fallback, and calls out observability endpoints plus admin and benchmarking flows; the spec should keep help output and command descriptions aligned to this summary.
- `projects/ricecoder.wiki/RiceGrep-Operations.md` documents the observability pipeline, alert lifecycle, admin toolset, and benchmark endpoints with concrete component references and retention rules; the spec should preserve the documented endpoints, telemetry wiring, and operator workflows.
- The legacy README also enumerates concrete CLI examples for search, replace, watch, index, MCP, and install/uninstall flows that can be lifted into more explicit help and workflow requirements.
