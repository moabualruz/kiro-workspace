# RiceGrep Legacy Gap Analysis

This document records the differences between the archived legacy RiceGrep (`.kiro/archived-crates/ricegrep-legacy/ricegrep/README.md`) and the current RiceGrep surface so the new spec can capture the essential behaviors without being bound to the legacy implementation.

## Legacy features still missing or undocumented in the new RiceGrep

1. **Per-assistant plugin install/uninstall flows** – the archived README enumerates `ricegrep install-claude-code`, `install-opencode`, `install-codex`, and `install-droid` (and their uninstall counterparts) complete with marketplace and MCP steps (`README.md:44-85` and `README.md:145-210`). The current documentation only notes that assistant integrations exist without detailing the CLI experience, marketplace interaction, or post-install hooks.
2. **Indexing/watch/safe replace commands with configuration knobs** – the legacy document dedicates entire sections to `ricegrep watch`, `ricegrep index --build/update/status/clear`, `ricegrep replace --dry-run/--force`, size limits, custom ignore files, and `.ricegrepignore` syntax (`README.md:31-143`). The new doc lists the commands more generally but lacks the explicit operational guidance, configuration binding, and file-size/ignore handling (e.g., `.ricegrepignore`, `--max-file-size`, `--quiet`).
3. **Configuration & storage details** – legacy instructions describe cascading config files under `.ricecoder/.ricegrep`, global config paths, the optional `ricegrep.db`, and environment variables such as `RICEGREP_DATABASE_ENABLED`, `RICEGREP_AI_ENABLED`, and `RICEGREP_COLOR` (`README.md:234-300`). The new RiceGrep spec has not yet captured these storage/setting expectations, leaving operators uncertain where to persist state or which env vars control AI/behavior toggles.
4. **MCP server behavior and skill registry** – the archived project explains how `ricegrep mcp` starts a server, triggers background watch mode after a few seconds, and exposes rich skill definitions (`README.md:188-232`). The new spec mentions MCP integration but omits lifecycle guarantees (auto-watch, AGENTS/skill files) and the ability to export/import skill definitions for each assistant.
5. **AI assistant automation hints** – the legacy document includes instructions on what `ricegrep install` does for each assistant (marketplace addition, tool definition creation, skill export) plus environment guidance (`README.md:180-230`). Those implementation expectations are not yet mirrored in the new docs or spec, so we need the Ricecoder Improvements spec to articulate what the CLI must do when operators request assistant plugins.

## Implication for the Ricecoder Improvements spec

- Capture the plugin install/uninstall requirements, including CLI verbs, environment expectations, and post-install state updates inspired by both the archived README and the `projects/mgrep` adapters.
- Reintroduce the operational detail around watchers, indexes, replace flows, ignore files, config precedence, and env vars so everyday operators have guidance matching the legacy experience.
- Ensure the MCP/skill lifecycle (auto watch, AGENTS/skill changes, hook insertion) is documented as part of the improved plugin story rather than presuming the old tooling is still the source of truth.
