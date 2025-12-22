# {{Template_Name}}

## Overview

{{overview}}

## Commit Message Format

**Subject line** (required):

```
{{type}}({{scope}}): {{summary}}
```

**Body** (required, at least two lines):

```
Why: {{why}}
Details: {{details}}
Impact: {{impact}}
Testing: {{testing}}
```

Guidance:
- Keep the subject under 72 characters.
- The body must explain intent and impact, not just list files.
- Use `Testing: not run (reason)` when tests are intentionally skipped.

## Commit Splitting Rules

{{splitting_rules}}

## Examples

```
feat(search-cli): default to local-first behavior

Why: keep local execution as the default and gate remote mode behind a feature flag.
Details: add local index storage, opt-in flag, and a local E2E runner.
Impact: offline workflows stay local; remote usage is explicit.
Testing: cargo test -p <package>; <binary> e2e
```

```
docs(standards): record validation evidence and commit rules

Why: capture validation evidence and formalize commit discipline.
Details: update status, traceability, and commit message guidance.
Impact: consistent documentation and repeatable commit discipline.
Testing: not run (docs only)
```

## References

{{references}}
