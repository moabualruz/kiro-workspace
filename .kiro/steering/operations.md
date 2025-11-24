---
inclusion: always
---

# Operations and Maintenance Steering

**Purpose**: High-level guidance for operational procedures, command logging, technology stack, and steering document maintenance. For comprehensive details, see [Operations Guide](../../best-practices/operations/).

---

## Core Principles

1. **Persistent Logging**: Commands with large outputs must be logged to files for easier analysis
2. **Clear Technology Stack**: Maintain awareness of workspace technology and configuration
3. **Proactive Maintenance**: Keep steering documents synchronized with workspace changes
4. **Automation-Ready**: Design processes to support automation through agent hooks
5. **Searchability**: Enable easy discovery and analysis of operational data

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Command Logging** | Log large outputs to files, never flood terminal | [Command Output Logging](../../best-practices/operations/command-logging.md) |
| **Technology Stack** | Windows (win32), CMD shell, VS Code with Kiro | [Technology Stack](../../best-practices/operations/tech-stack.md) |
| **Steering Maintenance** | Update steering docs when workspace changes | [Steering Maintenance](../../best-practices/operations/steering-maintenance.md) |
| **Log Organization** | Store in `logs/` directory with descriptive names | [Log File Organization](../../best-practices/operations/log-organization.md) |
| **MCP Configuration** | User-level at `~/.kiro/settings/mcp.json` | [Model Context Protocol](../../best-practices/operations/mcp-configuration.md) |

---

## See Also

- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Observability**: [.kiro/steering/observability.md](./observability.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Operations Guide](../../best-practices/operations/).**
