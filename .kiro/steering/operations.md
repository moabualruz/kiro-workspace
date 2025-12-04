---
inclusion: always
---

# Operations and Maintenance Steering

**Purpose**: High-level guidance for operational procedures, command execution, logging, and workspace maintenance. Ensures consistent, auditable operations across all agent executions and manual tasks.

---

## Core Principles

1. **Persistent Logging**: Commands with large outputs (>1000 lines) must be logged to files. Never flood terminal output; use `timeout` parameter for long-running commands.
2. **Platform-Aware Execution**: All commands must be adapted to Windows (win32) with CMD shell. Use `executePwsh` for PowerShell commands; never use `cd` command (use `path` parameter instead).
3. **Explicit Technology Stack**: Maintain awareness of workspace tech: Windows (win32), CMD shell, VS Code with Kiro IDE. Adapt all guidance to this environment.
4. **Deterministic Operations**: All operations must be reproducible. Same input → identical output. No timestamps, random data, or environment-dependent behavior in generated code.
5. **Searchability and Auditability**: Enable easy discovery and analysis of operational data. Log commands, outputs, and decisions for audit trail and debugging.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Large Output** | Log to file; use `timeout` parameter | Command output >1000 lines or long-running |
| **Path Navigation** | Use `path` parameter; never use `cd` | All `executePwsh` commands |
| **Command Separator** | Use `;` (semicolon) | Windows CMD/PowerShell multi-command |
| **Dev Servers** | Use `controlPwshProcess` with `action: "start"` | npm run dev, yarn start, webpack --watch |
| **Log Organization** | `.kiro/logs/{feature}-{date}-{operation}.log` | All persistent logging |
| **Error Handling** | Check exit codes; log failures | All command execution |

---

## Decision Criteria

### When to Log Output

✅ **Log to file when**:
- Command output exceeds 1000 lines
- Long-running commands (>30 seconds)
- Build or test output
- Deployment or migration logs

❌ **Don't log when**:
- Output is minimal (<100 lines)
- Output is sensitive (secrets, PII)
- Output is temporary/diagnostic only

### When to Use Long-Running Process Tools

✅ **Use `controlPwshProcess` for**:
- Development servers (npm run dev, yarn start)
- Build watchers (webpack --watch, cargo watch)
- Test watchers (jest --watch, vitest --watch)
- Long-running background tasks

❌ **Don't use for**:
- One-time commands
- Commands that should complete quickly
- Commands that need immediate output

---

## See Also

- **Operations Guide**: [best-practices/operations/](../../best-practices/operations/) - Comprehensive patterns and examples
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Project isolation and structure
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality and testing
- **Observability**: [.kiro/steering/observability.md](./observability.md) - Logging, metrics, and tracing

---

**For detailed guidance, examples, implementation details, and best practices, see the [Operations Guide](../../best-practices/operations/).**
