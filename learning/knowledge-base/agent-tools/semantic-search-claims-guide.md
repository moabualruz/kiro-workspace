# Semantic Search Tooling Claims Guide

## Overview

This guide captures how to validate semantic search performance claims and how to structure agent tool surfaces when vendors market natural-language search as faster or more efficient.

**Status**: Draft

**Introduced in**: 2025.12

**Last Updated**: 2025-12-22

### Key Benefits

- Establishes evidence levels for performance claims
- Separates drop-in tool compatibility from natural-language enhancements
- Reduces risk of adopting unverified marketing claims

### When to Use

Use this guide when evaluating semantic search tools (e.g., mgrep) or when designing MCP tool surfaces that combine drop-in compatibility with natural-language search modes.

## Table of Contents

1. [Getting Started](#getting-started)
2. [Use Cases](#use-cases)
3. [Configuration](#configuration)
4. [Examples](#examples)
5. [Best Practices](#best-practices)
6. [Troubleshooting](#troubleshooting)
7. [Advanced Topics](#advanced-topics)

## Getting Started

### Prerequisites

Before using this guide, ensure you have:

- Access to the vendor repository or docs
- A list of claimed outcomes (tokens saved, latency, accuracy, etc.)
- A baseline comparison tool (e.g., grep/ripgrep workflows)

### Installation

No installation is required. This guide is a validation checklist.

**Step 1**: Collect claims and evidence references

```bash
rg "benchmark|token|performance" projects/mgrep
```

**Step 2**: Identify benchmark artifacts or datasets

```bash
rg "bench" projects/mgrep
```

**Step 3**: Record findings in spec context and learning notes

```bash
# Update .kiro/specs/.../context/*.md with findings
```

### Basic Setup

Record claims and evidence into a structured note (sources, evidence strength, gaps).

```text
Claim: “2x fewer tokens”
Evidence: README statement + image only
Status: Unverified (no dataset or methodology in repo)
```

## Use Cases

### Use Case 1: Validate performance claims

**Scenario**: A README claims a “2x token reduction” for a semantic search tool.

**Benefits**:
- Avoids adopting unverified claims
- Captures evidence quality for decision making

**When to use**: Before adding tool-specific behaviors based on claimed gains.

**Example**:

```text
Evidence level: marketing claim only
Action: treat as hypothesis; request benchmark data before relying on claim
```

### Use Case 2: Design tool variants

**Scenario**: You want both a drop-in replacement for `grep` and a natural-language-aware tool.

**Benefits**:
- Preserves compatibility with existing tool schemas
- Enables NL queries without breaking defaults

**When to use**: MCP tool design or agent integration planning.

**Example**:

```text
Tool A: grep (drop-in schema)
Tool B: nl_search (semantic query + answer flags)
```

### Use Case 3: Evaluate tool override guidance

**Scenario**: Plugin skills mandate replacing all built-in search tools.

**Benefits**:
- Ensures override guidance aligns with user policy
- Prevents unintentional tool shadowing

**When to use**: Reviewing plugin skills or agent policies.

**Example**:

```text
Policy: allow opt-in overrides only; keep defaults intact
```

## Configuration

### Configuration Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| Evidence threshold | Enum | Unverified | Required proof level for claims |
| Tool variant mode | Enum | Dual | Drop-in + NL tool exposure |
| Override policy | Enum | Opt-in | Whether to replace built-ins |

### Basic Configuration

Define what counts as validated evidence (dataset + methodology + reproducible script).

```text
evidence_threshold = "reproducible"
```

### Advanced Configuration

Add guardrails for tool overrides in agent configs.

```json
{"tools": {"mgrep_*": false}}
```

### Environment Variables

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| N/A | N/A | N/A | No environment variables required |

## Examples

### Example 1: Recording evidence gaps

Capture missing benchmark details alongside the claim.

**Code**:

```text
Claim: “2x fewer tokens”
Evidence: README + image only
Gap: no dataset, methodology, or reproducible script
```

**Output**:

```
Status: Unverified
```

**Explanation**:

Without benchmark artifacts, treat the claim as marketing rather than validated performance.

### Example 2: Dual tool exposure

Define separate tools for compatibility and NL behavior.

**Code**:

```text
grep: schema-compatible content search
nl_search: semantic query + answer flags
```

**Output**:

```
Drop-in compatibility retained; NL features opt-in
```

**Explanation**:

This approach preserves existing clients while offering NL enhancements.

### Example 3: Ignore semantics alignment

Ensure tool variants honor ignore rules consistently.

**Code**:

```text
Use .gitignore by default; allow .ignore for re-includes
```

**Output**:

```
Ignore behavior matches OpenCode tooling expectations
```

**Explanation**:

Consistency prevents surprising results across tool variants.

## Best Practices

### 1. Treat performance claims as hypotheses

Capture the claim and list missing evidence before acting on it.

**Do**:

```text
Record claim + evidence level in context notes
```

**Don't**:

```text
Assume the claim is validated without data
```

### 2. Separate drop-in and NL tool variants

Keep a strict drop-in tool for compatibility and a separate NL tool for semantic features.

**Do**:

```text
Expose `grep` and `nl_search` as distinct MCP tools
```

**Don't**:

```text
Overwrite drop-in behavior with NL-only semantics
```

### 3. Require opt-in overrides

Only replace built-ins when the user explicitly configures it.

**Do**:

```text
Ship `grep` as opt-in MCP tool
```

**Don't**:

```text
Force tool replacement without user policy
```

## Troubleshooting

### Common Issues

#### Issue: No benchmark artifacts

**Symptoms**: README claims performance gains without data.

**Cause**: Marketing or unpublished benchmark materials.

**Solution**:

1. Record the claim as unverified
2. Ask for benchmark data or methodology
3. Avoid product decisions based solely on the claim

**Example**:

```bash
rg "benchmark" projects/mgrep
```

#### Issue: Tool overrides conflict with policy

**Symptoms**: Plugin skills insist on replacing built-ins.

**Cause**: Vendor-provided guidance conflicts with user policy.

**Solution**:

1. Keep drop-in tools opt-in
2. Provide NL tool as an alternate

**Example**:

```bash
# Disable MCP tool overrides by default
```

### Getting Help

If you encounter issues not covered here:

1. **Check the README** in the relevant project
2. **Review plugin skill definitions** for tool replacement mandates
3. **Create a spec context note** with findings and open questions

## Advanced Topics

### Topic 1: Define evidence tiers

Create a rubric for evidence strength (marketing, benchmark, reproducible).

```text
Tier 1: marketing claims only
Tier 2: benchmark summary + dataset
Tier 3: reproducible benchmark script
```

### Topic 2: Measure agent performance

Define metrics (tokens, latency, accuracy) and compare workflows.

```text
Collect token usage and success rate across 50 tasks
```

### Performance Optimization

- Prefer indexed semantic search for broad queries
- Fall back to exact search for precise symbol matches
- Use answer generation only when summaries are needed

### Security Considerations

- Avoid forced tool overrides without consent
- Treat external web search as opt-in
- Record all tool capabilities in agent policy

## Related Documentation

- [mgrep README](../../../../projects/mgrep/README.md)
- [RiceGrep spec context](../../../../.kiro/specs/ricecoder-ricegrep-improvements/context/plugin-best-practices.md)
- [OpenCode tools docs](https://opencode.ai/docs/tools/)

---

**Last Updated**: 2025-12-22

**Version**: 1.0

**Maintained By**: AI Assistant

**Status**: Draft
