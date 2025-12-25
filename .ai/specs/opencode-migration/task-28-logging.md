# Task 28: Logging - Gap Analysis

## Executive Summary
- Total Gaps: 8
- Critical: 1 | High: 3 | Medium: 3 | Low: 1

## OpenCode Features (Source of Truth)
- Logging module: `projects/opencode/packages/opencode/src/util/log.ts`
- Log levels: `DEBUG`, `INFO`, `WARN`, `ERROR` (global minimum level filter via `shouldLog()`)
- Configuration surface: `Log.init({ print, dev?, level? })`
- Output destinations:
  - Default: `process.stderr.write(...)`
  - Optional file sink: Bun `file(...).writer()` when `print=false`
  - Log path exposed via `Log.file()`
- Log formatting:
  - Prefix: `LEVEL` + ISO timestamp (seconds precision) + `+{diff}ms`
  - Structured fields: merged `tags` + `extra` rendered as `key=value`
  - Object values JSON-stringified; Errors flattened via custom formatting
- Structured logging fields:
  - `Log.create(tags)` with optional service tag (`service`)
  - `.tag(key, value)` mutates logger tags
  - `.clone()` produces new logger with copied tags
  - Logger caching by `service` string
- Error formatting:
  - `formatError(error)` includes `error.cause` chain (depth-limited to 10)
- Rotation/cleanup:
  - `cleanup(Global.Path.log)` scans for timestamped `*.log` and deletes older logs (keeps the newest set; retention logic targets last ~10)
- Debug/perf capability:
  - `logger.time(message, extra?)` emits `{status:"started"}` then `{status:"completed", duration}` and supports `Symbol.dispose`

## Gap Analysis Table

| ID | Severity | Feature | OpenCode | RiceCoder | Fix Required | Status |
|----|----------|---------|----------|-----------|--------------|--------|
| G1 | CRITICAL | Unified logging init (level + destination) | `Log.init({ print/dev/level })` switches stderr vs file and sets minimum level | Multiple, non-unified inits observed: `FmtSubscriber::builder().with_max_level(Level::INFO)` in `ricecoder-api/src/main.rs`; separate CLI verbosity to `eprintln!` in `ricecoder-cli/src/logging.rs` | Yes | [FIXED] `ricecoder-common/src/logging.rs:58-74` |
| G2 | HIGH | Minimum log level configuration | Global `level` settable via `init(options.level)` | API hardcodes `INFO` max level in `ricecoder-api/src/main.rs`; CLI verbosity is separate and not wired to tracing | Yes | [FIXED] `ricecoder-common/src/logging.rs:21-43,140-149` |
| G3 | HIGH | File output for general logs | Bun file writer when `print=false`, path via `Log.file()` | Activity log has `LoggerConfig.file_output/file_path` but output is TODO in `ricecoder-activity-log/src/logger.rs`; file-backed storage exists separately | Yes | [FIXED] `ricecoder-common/src/logging.rs:244-257,260-271` |
| G4 | HIGH | Log rotation / cleanup enforcement | `cleanup()` deletes older timestamped logs under log dir | `FileStorage.maintenance()` is placeholder-ish (counts "removed" but does not delete) in `ricecoder-activity-log/src/storage.rs` | Yes | [FIXED] `ricecoder-common/src/logging.rs:274-291` |
| G5 | MEDIUM | Default log line format parity | ISO timestamp + `+{diff}ms` + `key=value` fields + message | Tracing subscriber format not configured to match OpenCode; ActivityLogger console output is either JSON event or `event.description()` | Yes | [FIXED] `ricecoder-common/src/logging.rs:142-177` |
| G6 | MEDIUM | Error cause-chain formatting | `formatError()` flattens `Error.cause` chain | No equivalent cause-chain formatting shown in tracing setup / CLI verbosity / ActivityLogger console output | Yes | [FIXED] `ricecoder-common/src/logging.rs:302-319` |
| G7 | MEDIUM | Lightweight performance timing helper in logger | `logger.time()` emits started/completed with duration, supports `Symbol.dispose` | No equivalent helper shown in logging setup modules; timing/perf appears to be handled elsewhere, not as a logging primitive | Yes | [FIXED] `ricecoder-common/src/logging.rs:47-74,109-127` |
| G8 | LOW | Per-service logger caching + tag mutation API | `Log.create({service})` caches logger; `.tag()` mutates tags; `.clone()` copies tags | No equivalent per-service cached logger + tag API; structured context appears via tracing fields and ActivityEvent metadata instead | Optional | [FIXED] `ricecoder-common/src/logging.rs:215-243` |

## Implementation Priority
1. Add a single "logging bootstrap" in RiceCoder that configures tracing + activity logging consistently (level + destinations).
2. Add level configuration plumbing (env/CLI) so the effective minimum level matches OpenCode-style filtering.
3. Implement file output for general logs (not just activity events), plus explicit log path exposure.
4. Implement real retention/cleanup deletion logic aligned with OpenCode's "keep newest logs" behavior.
5. Normalize formatting to include key=value fields and optionally `+{diff}ms` (or an equivalent monotonic delta).
6. Add error formatting helper that emits cause chains consistently.
7. Add a scoped timing helper (start/stop) that logs duration with structured fields.
8. (Optional) Add a service/tagged logger facade with caching semantics to mirror `Log.create({service})`.
