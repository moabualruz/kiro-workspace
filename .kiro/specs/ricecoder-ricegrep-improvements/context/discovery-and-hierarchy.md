# Discovery and Hierarchy — RiceGrep CLI Improvements

## Problem Statement

RiceGrep’s current CLI, plugin lifecycle, and operations documentation lack the legacy-level detail needed for predictable automation and assistant integrations. Operators need a self-contained specification that preserves known behaviors and clarifies configuration, observability, and plugin flows without introducing new storage dependencies.

## Stakeholders and Audiences

- RiceGrep operators running CLI automation or CI pipelines
- Integrators configuring assistant plugins (Claude, OpenCode, Codex, Factory Droid)
- Documentation owners maintaining RiceGrep operational guidance

## Goals

- Standardize CLI verbs, flags, help output, and output contracts
- Restore the assisted plugin lifecycle specification with authentication and restart behavior
- Preserve watch/index/replace controls and observability endpoints
- Provide self-contained, traceable documentation for operators

## Non-Goals

- Introduce new storage engines or databases
- Expand scope beyond `projects/ricecoder/crates/ricegrep`
- Change observability endpoint payload shapes

## MVP Scope

- Documented CLI command language and shared flag registry
- Assisted plugin install/uninstall lifecycle requirements
- Watch/index/replace knobs and observability endpoints
- Documentation updates for operators

## Assumptions

- Existing CLI options and observability endpoints remain supported
- The `.ricecoder/.ricegrep/` state directory remains the sole persistent store

## Risks

- Incomplete mapping of legacy behaviors could break automation
- Inconsistent CLI flag behavior could regress operator workflows

## Dependencies

- `context/current-cli.md`
- `context/gap-analysis.md`
- `context/plugin-research.md`
- `context/plugin-best-practices.md`

## Success Criteria

- Requirements and design are self-contained, traceable, and SSD-compliant
- Tasks include explicit research and exit criteria
- Spec can be executed without external context

## Feature Hierarchy

### Priority 1
- CLI command language and output consistency
- Assisted plugin installation lifecycle
- Watch/index/replace controls and observability
- Documentation and traceability

## References

- `context/current-cli.md`
- `context/gap-analysis.md`
- `context/plugin-research.md`
- `context/plugin-best-practices.md`
