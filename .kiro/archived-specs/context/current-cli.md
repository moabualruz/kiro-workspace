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

## Observability Validation Notes
- `projects/ricecoder.wiki/RiceGrep-Operations.md` accurately references the existing endpoints and telemetry components; no mismatches found during the phase 7 review.

## Documentation & Operator UX Notes (Local Sources)
- `projects/ricecoder/crates/ricegrep/README.md` frames RiceGrep as a ripgrep-compatible CLI with modern subcommands, emphasizes AI-aware ranking with deterministic fallback, and calls out observability endpoints plus admin and benchmarking flows; the spec should keep help output and command descriptions aligned to this summary.
- `projects/ricecoder.wiki/RiceGrep-Operations.md` documents the observability pipeline, alert lifecycle, admin toolset, and benchmark endpoints with concrete component references and retention rules; the spec should preserve the documented endpoints, telemetry wiring, and operator workflows.
- The legacy README also enumerates concrete CLI examples for search, replace, watch, index, MCP, and install/uninstall flows that can be lifted into more explicit help and workflow requirements.

## CLI Implementation Notes (Local Code)
- The active `projects/ricecoder/crates/ricegrep` crate now includes a minimal CLI entrypoint at `src/bin/ricegrep.rs` that proxies search requests to the gateway and implements watch/index/replace workflows; watch uses filesystem events with an optional timeout and debounce; `export-skills`, `files`, and `ripgrep` alias commands are now available; remaining subcommands exit with a clear "not implemented" message.
- The archived legacy implementation (`.kiro/archived-crates/ricegrep-legacy/ricegrep/src/main.rs`) contains the Rust CLI entrypoint, legacy argument parsing, and assistant install/uninstall flows for Claude Code, OpenCode, Codex, and Factory Droid.
- The legacy argument parser (`.kiro/archived-crates/ricegrep-legacy/ricegrep/src/args.rs`) defines subcommands `search`, `replace`, `watch`, `mcp`, `index`, `install`, `uninstall`, plus legacy ripgrep-style flags; shared flags include `--quiet`, `--dry-run`, `--max-file-size`, `--no-rerank`, `--json`, `--force`, and `--help` with many ripgrep-compatible aliases.
- The legacy entry point routes to `RiceGrepCommand::Legacy` when a pattern is provided without subcommand, otherwise defaults to `Search`; this wiring is fully contained in the legacy clap command builder.
- `projects/ricecoder.wiki/RiceGrep.md` references `args.rs` and `replace.rs` paths that are not present in the current ricegrep crate, indicating documentation/code drift that must be reconciled during CLI registry work.
- GPU acceleration is not configurable in the current code; the embedding runtime uses the default ONNX environment with no device selection controls exposed to the CLI or configuration.
- There is no explicit `ricegrep rg` or `ricegrep ripgrep` subcommand in the current CLI; legacy mode is triggered only by positional args.
- There is no file/folder name search command; the only searchable file-path filter is `file_path_pattern` in the gateway request.

## Shared Flag Registry Draft (Legacy Baseline)
- **Core shared flags**: `--help`, `--version`, `--quiet`, `--dry-run`, `--max-file-size`, `--no-rerank`, `--json`, `--force`.
- **Search-specific**: `--ignore-case`, `--case-sensitive`, `--word-regexp`, `--fixed-strings`, `--line-number`, `--invert-match`, `--count`, `--max-count`, `--before-context`, `--after-context`, `--context`, `--content`, `--answer`, `--ai-enhanced`, `--natural-language`, `--replace`, `--preview`, `--ignore-file`, `--max-files`, `--max-matches`, `--max-lines`.
- **Watch-specific**: `--timeout`, `--clear-screen`, `--max-file-size`.
- **MCP-specific**: `--port`, `--host`, `--no-watch`.
- **Index-specific**: `index build|update|clear|status` subcommands with path args.
- **Install/Uninstall**: `install <plugin> [--version] [--force]`, `uninstall <plugin> [--force]`.
- **Legacy ripgrep flags**: `--files`, `--files-with-matches`, `--files-without-match`, `--follow`, `--hidden`, `--no-ignore`, `--no-line-number`, `--with-filename`, `--no-filename`, `--threads`, `--color`, `--index-build`, `--index-update`, `--index-status`.

## Help Output Template Draft
- **Format**: short description, usage line, shared flags section, command-specific flags, 2-3 bullet examples, then "See also" docs pointer.
- **Example cadence**: include one minimal example, one with shared flags (e.g., `--quiet` or `--dry-run`), one advanced example.
- **Error guidance**: when required args missing, show usage + "Run --help for more" and preserve deterministic output ordering.

## Help Output Gaps (Docs vs Implementation)
- Current docs list subcommands and examples but no unified help output format; there is no active CLI help implementation in the current crate.
- The wiki contains duplicated sections and references missing source files (`args.rs`, `replace.rs`), so help output must be regenerated from the shared registry rather than relying on docs.

## Error and Completion Messaging Draft
- **Errors**: short single-line summary, follow with actionable fix (missing args -> usage hint), no stack traces by default.
- **Completion**: summarize primary outcome, list touched files when applicable, and suggest next command (e.g., `ricegrep watch` or `ricegrep index --status`).

## Configuration Cascade Notes
- The CLI now loads configuration defaults, then global `.ricecoder/.ricegrep.toml` (Documents), local `.ricecoder/.ricegrep.toml`, local `.ricegrep.toml`, and `RICEGREP_*` environment overrides before applying CLI flags.
- The legacy CLI used inline defaults and environment checks without a documented cascade, so the new entrypoint now implements the spec-defined precedence explicitly.

## Output/Exit Code Notes (Legacy Baseline)
- The legacy CLI writes results to `stdout`, progress/error messages to `stderr`, and exits with code `1` for failures (e.g., plugin install errors, watch errors, index failures).

## Operational Workflow Steps (Legacy Baseline)
- **Watch**: resolve paths -> configure timeout/clear screen -> start watch engine -> emit progress to `stderr` and exit non-zero on watch errors.
- **Index**: `build|update|status|clear` subcommands with progress output and success/failure summaries.
- **Replace**: preview/dry-run support required before `--force` apply; emit touched files and summary.
- **MCP**: `ricegrep mcp` starts server and auto-starts watch after a short delay unless `--no-watch` is passed.
