# Plugin Installation Research

This note summarizes how `projects/mgrep` currently implements plugin installation for Claude Code, OpenCode, Codex, and Factory Droid so the new Ricecoder Improvements spec can capture the essential behaviors.

## Claude Code (`projects/mgrep/src/install/claude-code.ts`)

- Executes `claude plugin marketplace add mixedbread-ai/mgrep` followed by `claude plugin install mgrep` and surfaces success messages, exits on failure, and ensures Claude Code is at least version 2.0.36 (`claude-code.ts:14-40`).
- Exposes symmetric uninstall commands that remove the plugin and the marketplace entry (`claude-code.ts:43-71`).
- Requires authentication before any install/uninstall action (`claude-code.ts:74-84`).

## OpenCode (`projects/mgrep/src/install/opencode.ts`)

- Writes an OpenCode tool file (`~/.config/opencode/tool/mgrep.ts`) containing the plugin description, usage guidance, and keywords (`opencode.ts:7-72`).
- Ensures `opencode.json` registers the `mgrep` tool under the MCP section so OpenCode can invoke `mgrep mcp` as a local command (`opencode.ts:74-104`).
- The uninstall path removes both the tool file and the MCP registration (`opencode.ts:114-135`).

## Codex (`projects/mgrep/src/install/codex.ts`)

- Adds `mgrep` as a background MCP tool via `codex mcp add mgrep mgrep mcp` and appends a skill definition to `~/.codex/AGENTS.md` if it is not already present (`codex.ts:53-78`).
- Removal runs `codex mcp remove mgrep` and strips out the skill entry while cleaning up the `AGENTS.md` file (`codex.ts:85-112`).
- Authentication is required before either operation (`codex.ts:14-25`, `codex.ts:114-125`).

## Factory Droid (`projects/mgrep/src/install/droid.ts`)

- Writes hook scripts and skills from the packaged plugin assets into the Factory Droid directory (`droid.ts:29-76`).
- Merges new hooks (`SessionStart/SessionEnd`) into the existing `settings.json`, enabling background watch mode and graceful shutdown via `mergeHooks` (`droid.ts:48-184`).
- Uninstall removes the hooks, skills, and prunes the `settings.json` entries (`droid.ts:192-236`).
- Requires Factory Droid to have been launched at least once so the `.factory` root exists (`droid.ts:36-44`).

## Summary insights for Ricecoder Improvements

1. Each assistant has a two-phase install/uninstall (platform registration + runtime hook update) and is gated by authentication.
2. The spec should describe the desired CLI verbs, expected marketplaces/tool config changes, and persistence locations (AGENTS.md, `.config/opencode/opencode.json`, Factory Droid settings, Claude marketplace state) without prescribing exactly the same implementation.
3. The Factory Droid workflow also illustrates the need for idempotent hook merges, background watch startup, and safe removal, which should be reflected in the spec’s acceptance criteria.
4. The new RiceGrep CLI must communicate progress/outcome similarly (e.g., success/failure messaging, version requirements) so operators know what happened.
