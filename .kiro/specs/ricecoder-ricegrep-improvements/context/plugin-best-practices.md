# Research Notes — Plugin Installation & Agent Best Practices

This note records the external research gathered via the AryaXAI CLI vs GUI article and the `mixedbread-ai/mgrep` README so the Ricecoder Improvements spec reflects industry best practices for assistant plugins plus the concrete flows already proven by MGREP.

## Agent/CLI Best Practices (AryaXAI article, 30 Sep 2025)
- Agent/CLI-driven systems excel at large-scale refactors, end-to-end scripting, and remote/server workflows; they require disciplined planning, version control, and fast tests to keep automated actions safe.
- Key practices for agent-heavy environments include defining a clear plan before executing multi-file changes, committing frequently, keeping lint/test suites fast, documenting the agent context, automating workflows where possible (CI jobs, scheduled refactors), and monitoring costs/logs for accountability.
- Hybrid approaches are emerging where CLI agents launch editor-friendly tasks and observability dashboards, so RiceGrep should maintain telemetry hooks and logs that can later feed GUI tooling.

## Plugin Installation Insights (MGREP README)

- MGREP’s assisted installers (`install-claude-code`, `install-opencode`, `install-codex`, `install-droid`) authenticate once, add the plugin to the assistant’s marketplace/tool registry, and wire up hooks/skills, mirroring RiceGrep’s intended flows. Its documentation emphasizes quiet output, dry-run safeguards, and `--no-rerank` toggles so agents can trust deterministic results.
- MGREP exposes standard `watch`/`search` commands with `--max-file-size`, `--dry-run`, `--no-rerank`, and `.mgrepignore`, and it respects config precedence (flags > env > local > global > defaults), a pattern we must repeat while ensuring RiceGrep’s options stay synchronized with current CLI semantics.
- Environment variables (e.g., `MGREP_MAX_FILE_SIZE`, `MGREP_RERANK`) allow operators to pin behavior in CI or automations; RiceGrep should mirror this mindset with `RICEGREP_*` overrides but avoid inventing new database toggles if none exist.
- MGREP’s documentation notes a friendly device-login flow, deterministic log output during installs, and watchers that keep the Mixedbread store synced; the new RiceGrep spec should ensure plugin commands continue to log success/failure, mention authentication preconditions, and describe how plugin hooks trigger `ricegrep watch` for background updates.

## External CLI and plugin best practices

- **Command Line Interface Guidelines** (`clig.dev`: https://clig.dev/) reinforce human-first CLI design with consistent subcommands, shared flag names, deterministic help output, and explicit stdout/stderr separation. It also stresses discoverability through examples, clear error messages, and additive interface evolution—key guardrails for RiceGrep help and workflow UX.
- **npm install syntax** (`npm install`: https://docs.npmjs.com/cli/v10/commands/npm-install) documents explicit version pinning and tag syntax (`name@version`, `name@tag`), plus `--dry-run` and `--force` expectations; this reinforces the RiceGrep plugin CLI requirement to accept `assistant@<tag>` and honor dry-run and force flags while reporting touched artifacts.

## Web Research Notes (Blocked Sources)

- The Salesforce CLI plugin guide URL did not expose content in the current environment, so we are relying on the above accessible sources plus local legacy docs for version pinning and plugin workflow references.

