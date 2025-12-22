# Commit Messaging and Per-Project Split Standard

## Overview

This standard defines the required multi-line, conventional-ish commit message format and the
per-project split rule used across this workspace.

## Commit Message Format

**Subject line** (required):

```
<type>(<scope>): <summary>
```

**Body** (required, at least two lines):

```
Why: <reason for change>
Details: <what changed at a high level>
Impact: <user/system impact>
Testing: <commands run or "not run (reason)">
```

**Type guidance**:
- `feat`, `fix`, `docs`, `refactor`, `test`, `chore`

**Scope guidance**:
- Use the project or area name (e.g., `ricegrep`, `specs`, `steering`).

## Commit Splitting Rules

1. If changes touch a project under `projects/<name>/`, create a commit containing only that
   project's changes.
2. If changes touch root-level specs/learning/steering or other shared assets, create a separate
   commit for those changes.
3. If multiple projects are touched, create one commit per project plus one for root-level changes.
4. Never mix project and root-level changes in the same commit.

## New File Tracking Rule

1. Every new file must be explicitly classified as tracked or ignored.
2. If ignored, add it to the nearest git root `.gitignore` (project root if under `projects/<name>/`, workspace root otherwise).
3. If tracked, always `git add` the new file so IDEs show it as versioned.

## Examples

```
feat(search-cli): default to local-first behavior

Why: keep local execution as the default and gate remote mode behind a feature flag.
Details: add local index storage, opt-in flag, and an E2E runner.
Impact: offline workflows stay local; remote usage is explicit.
Testing: cargo test -p <package>; <binary> e2e
```

```
docs(standards): record validation evidence and commit rules

Why: capture validation evidence and formalize commit discipline.
Details: update status, traceability, and commit guidance.
Impact: documentation reflects current delivery state.
Testing: not run (docs only)
```

## References

- Template: `learning/templates/documentation/commit-message-template.md`
