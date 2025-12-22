# Research Notes — Legacy RiceGrep Operations

This note captures the operational expectations described in `.kiro/archived-crates/ricegrep-legacy/ricegrep/README.md` so we can translate them into the new Ricecoder Improvements spec.

## CLI Surfaces & Behaviors (README lines 38-144)
- The legacy CLI mixes modern subcommands (`search`, `replace`, `watch`, `index`, `mcp`, `install`, `uninstall`) with ripgrep compatibility modes (`ricegrep PATTERN ...`, `--help`, `--version`).
- Search commands support both modern syntax (`ricegrep search ...`) and direct ripgrep compatibility (`ricegrep 'pattern' src/`), and they honor `--quiet`, `--dry-run`, `--max-file-size`, custom ignore files, and `.ricegrepignore` with `.gitignore` semantics (`README.md:40-142`).
- Replace operations run dry-run previews or forced edits; watch/index commands show progress with spinners and timeouts, and `index` accepts `--build`, `--update`, `--status`, and `--clear` subcommands, mirroring the knobs we must reintroduce in the new CLI.
- The CLI provides deterministic fallback toggles (`--no-rerank`) along with AI features (`--ai-enhanced`, `--answer`, `--content`, `--no-rerank`) so automation can disable AI reranking when needed (`README.md:88-124`).

## Plugin Installation & MCP (README lines 144-210)
- Plugin installs use `ricegrep install <assistant>` and uninstalls use the symmetric command. Each assistant requires platform-specific steps: Claude Code (marketplace entry), OpenCode (tool definition + MCP config), Codex (skill registration + MCP add), Factory Droid (hook scripts + `settings.json`) (`README.md:144-210`).
- MCP server support (`ricegrep mcp`) automatically starts a watch mode after five seconds so AI assistants see the latest index, and skill definitions can be exported in JSON/YAML (`README.md:188-216`).
- Safe replace operations and plugin installs feed into skill definitions such as `ricegrep-search` and `ricegrep-replace`, ensuring AI capabilities remain accessible to the assistants.

## Configuration & Storage (README lines 234-306)
- Settings cascade CLI flags → `RICEGREP_*` environment variables (`RICEGREP_DATABASE_ENABLED`, `RICEGREP_AI_ENABLED`, `RICEGREP_COLOR`) → local TOML (`.ricecoder/.ricegrep.toml`) → global TOML (`~/Documents/.ricecoder/.ricegrep.toml`) → defaults (`README.md:234-264`).
- Storage layout places indexes, plugins, and optional database files under `.ricecoder/.ricegrep/` (with subdirectories for `plugins/` and `store/`) plus a possible global `ricegrep.db` so operators know what directories to back up or purge (`README.md:288-306`).
- Custom ignore files reuse `.gitignore` syntax, supporting negation and path-specific rules, and the CLI accepts `--ignore-file` or relies on `.ricegrepignore` automatically (`README.md:105-126`).

## Observability & Admin Surfaces (README lines 36-79, 62-77)
- `/metrics` exposes SystemResourceSampler data (CPU/memory/disk/network), `VectorMetrics`, and history buckets persisted in `MetricsStorage` with a 90-day retention policy; `/metrics/history` returns aggregated buckets for dashboards (`README.md:36-77`).
- `/alerts` hooks into `AlertManager::check_alerts`, surfaces acknowledgement metadata via `/alerts/{name}/ack` and `/alerts/{name}/resolve`, and drives Grafana dashboards (system overview, component deep dive, business metrics) using the `ricegrep_vector_*` metrics under `projects/ricecoder/crates/ricegrep/dashboards/` (`README.md:36-77`).
- `/admin/command` orchestrates reindex/optimize/clear-cache/config overrides via `AdminToolset`, returning `AdminCommandResponse` bodies that include `LexicalIngestStats` so operators can trace actions to telemetry (`README.md:44-73`).
- `/benchmarks/run` persists `BenchmarkResult` records, updates baselines, and pushes regression alerts through `AlertManager`. Load testing writes `LoadTestRecord` artifacts and exposes CPU/memory/latency stats for dashboards (`README.md:47-79`, `benchmarking.rs`).

## Operational Guarantees & Safety
- Error handling prioritizes fallback modes: AI failures automatically degrade to deterministic ranking, missing indexes trigger standard search, and configuration mistakes fall back to safe defaults (`README.md:94-116`).
- The legacy tool keeps dry-run/quiet options for all heavy operations, ensures exclusive file access before replace operations, and provides progress indicators so long-running watch/index/replace calls can be scripted reliably (`README.md:76-123`).
