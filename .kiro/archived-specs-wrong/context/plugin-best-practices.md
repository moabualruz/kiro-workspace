# Research Notes — Plugin Installation & Agent Best Practices

This note records the external research gathered via the AryaXAI CLI vs GUI article and the `mixedbread-ai/mgrep` README so the Ricecoder Improvements spec reflects industry best practices for assistant plugins plus the concrete flows already proven by MGREP.

## Agent/CLI Best Practices (AryaXAI article, 30 Sep 2025)
- Agent/CLI-driven systems excel at large-scale refactors, end-to-end scripting, and remote/server workflows; they require disciplined planning, version control, and fast tests to keep automated actions safe.
- Key practices for agent-heavy environments include defining a clear plan before executing multi-file changes, committing frequently, keeping lint/test suites fast, documenting the agent context, automating workflows where possible (CI jobs, scheduled refactors), and monitoring costs/logs for accountability.
- Hybrid approaches are emerging where CLI agents launch editor-friendly tasks and observability dashboards, so RiceGrep should maintain telemetry hooks and logs that can later feed GUI tooling.

## Plugin Installation Insights (MGREP README)

- MGREP’s assisted installers (`install-claude-code`, `install-opencode`, `install-codex`, `install-droid`) authenticate once, add the plugin to the assistant’s marketplace/tool registry, and wire up hooks/skills, mirroring RiceGrep’s intended flows. Its documentation emphasizes quiet output, dry-run safeguards, and `--no-rerank` toggles so agents can trust deterministic results.
- MGREP exposes standard `watch`/`search` commands with `--max-file-size`, `--dry-run`, `--no-rerank`, and `.mgrepignore`, and it respects config precedence (flags > env > local > global > defaults), a pattern we must repeat while ensuring RiceGrep’s options stay synchronized with current CLI semantics.
- Environment variables (e.g., `MGREP_MAX_FILE_SIZE`, `MGREP_RERANK`) allow operators to pin behavior in CI or automations; RiceGrep should mirror this mindset with `RICEGREP_*` overrides aligned to current capabilities.
- MGREP’s documentation notes a friendly device-login flow, deterministic log output during installs, and watchers that keep the Mixedbread store synced; the new RiceGrep spec should ensure plugin commands continue to log success/failure, mention authentication preconditions, and describe how plugin hooks trigger `ricegrep watch` for background updates.

## External CLI and plugin best practices

- **Command Line Interface Guidelines** (`clig.dev`: https://clig.dev/) reinforce human-first CLI design with consistent subcommands, shared flag names, deterministic help output, and explicit stdout/stderr separation. It also stresses discoverability through examples, clear error messages, and additive interface evolution—key guardrails for RiceGrep help and workflow UX.
- **npm install syntax** (`npm install`: https://docs.npmjs.com/cli/v10/commands/npm-install) documents explicit version pinning and tag syntax (`name@version`, `name@tag`), plus `--dry-run` and `--force` expectations; this reinforces the RiceGrep plugin CLI requirement to accept `assistant@<tag>` and honor dry-run and force flags while reporting touched artifacts.

## OpenCode tool surface mapping

- OpenCode exposes built-in tools: `bash`, `edit`, `write`, `read`, `grep`, `glob`, `list`, `patch`, `todowrite`, `todoread`, `webfetch` (`https://opencode.ai/docs/tools/`).
- `grep` is regex search; `glob` returns file paths matching patterns; `list` returns directory contents; `read` returns file contents with optional line range; `edit`/`patch` are the write-safe primitives. These tool names and semantics should be mirrored in RiceGrep MCP tool definitions to preserve drop-in compatibility.
- OpenCode tools rely on ripgrep ignore semantics (respect `.gitignore` by default, allow `.ignore` to re-include paths), so RiceGrep MCP tools should honor ignore patterns in the same way where possible (`https://opencode.ai/docs/tools/`).
- MCP tool definitions should advertise deterministic output, honor ignore patterns, and follow OpenCode tool schemas so they can replace built-ins when explicitly enabled.

## Rust MCP Server Options

- Model Context Protocol docs note `rmcp` as the Rust SDK with server support, macros, and stdio transport (`https://modelcontextprotocol.io/docs/develop/build-server`).
- The Rust quickstart uses `rmcp` with features `server`, `macros`, `transport-io`, and demonstrates `#[tool_router]` + `#[tool]` for tool registration and a `ServerHandler` impl for capability advertising.
- STDIO MCP servers must avoid writing to stdout outside JSON-RPC responses; logs should go to stderr.
- Candidate Rust crates: `rmcp` (official SDK), `mcpr`, `mcp_rs`; prefer `rmcp` for alignment with official docs unless constraints require otherwise.

## Mgrep Performance Claims and Tool Variants

- `projects/mgrep/README.md` claims a 50-task benchmark where `mgrep`+Claude Code used ~2x fewer tokens than grep workflows and shows a benchmark image, but no dataset, methodology, or reproducible script is present in the repo.
- OpenCode and Codex installer skills describe mgrep as “substantially better” and mandate replacing built-in search tools (`projects/mgrep/src/install/opencode.ts`, `projects/mgrep/src/install/codex.ts`, `projects/mgrep/plugins/mgrep/skills/mgrep/SKILL.md`), which should be treated as vendor guidance rather than validated performance evidence.
- For RiceGrep MCP design, separate a drop-in `grep` tool (schema-compatible) from a natural-language/semantic tool (explicit NL query + answer flags) and keep tool overrides opt-in to avoid policy conflicts.

## Web Research Notes (Blocked Sources)

- The Salesforce CLI plugin guide URL did not expose content in the current environment, so we are relying on the above accessible sources plus local legacy docs for version pinning and plugin workflow references.

