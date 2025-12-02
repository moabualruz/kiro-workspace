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

## Operational Standards

### Command Execution

- **Large Outputs**: Log to file if output exceeds 1000 lines. Use `executePwsh` with output redirection: `command > output.log 2>&1`
- **Long-Running Commands**: Use `timeout` parameter (milliseconds) to prevent blocking. For dev servers/watchers, use `controlPwshProcess` with `action: "start"` instead
- **Path Handling**: Always use `path` parameter in `executePwsh` instead of `cd` command. Example: `path: "automation"` instead of `cd automation`
- **Command Separator**: Use `;` (semicolon) for Windows CMD, not `&&`. PowerShell uses `;` as well
- **Error Handling**: Check command exit codes. Log errors to file for analysis. Never silently ignore failures

### Logging Standards

- **Log Location**: Store all logs in `.kiro/logs/` directory with descriptive names: `{feature}-{date}-{operation}.log`
- **Log Format**: Include timestamp, operation, status (success/failure), and relevant context
- **Sensitive Data**: Never log secrets, API keys, passwords, or PII. Sanitize logs before sharing
- **Retention**: Keep logs for 30 days minimum; archive older logs to `archive/` subdirectory
- **Searchability**: Use consistent naming and structure to enable grep/search across logs

### Workspace Maintenance

- **Steering Documents**: Update `.kiro/steering/*.md` when workspace patterns change. Keep in sync with actual practices
- **Documentation Links**: Verify all markdown links point to existing files. Use `grepSearch` to find broken references
- **Configuration**: Document all configuration in `.kiro/settings/` or project-level config files. Never hardcode values
- **Dependencies**: Keep `Cargo.toml`, `package.json`, and other dependency files up-to-date. Document breaking changes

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

## Common Patterns

### Pattern: Logging Large Command Output

```powershell
# ✓ Good: Log to file, check exit code
cargo build --release > build.log 2>&1
if ($LASTEXITCODE -ne 0) { Write-Error "Build failed"; exit 1 }

# ✗ Bad: Floods terminal, no error handling
cargo build --release
```

### Pattern: Long-Running Commands

```powershell
# ✓ Good: Use controlPwshProcess for dev servers
controlPwshProcess action: "start" command: "npm run dev" path: "projects/ricecoder"

# ✗ Bad: Blocks execution
executePwsh command: "npm run dev" path: "projects/ricecoder"
```

### Pattern: Path Navigation

```powershell
# ✓ Good: Use path parameter
executePwsh command: "cargo build" path: "automation"

# ✗ Bad: Uses cd command
executePwsh command: "cd automation; cargo build"
```

---

## See Also

- **Operations Guide**: [best-practices/operations/](../../best-practices/operations/) - Comprehensive patterns and examples
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Project isolation and structure
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality and testing
- **Observability**: [.kiro/steering/observability.md](./observability.md) - Logging, metrics, and tracing

---

**For detailed guidance, examples, implementation details, and best practices, see the [Operations Guide](../../best-practices/operations/).**
