# Operations Steering

**Command**: Use Windows-first operations. Execute commands deterministically. Log large outputs. Prefer `getDiagnostics` for code analysis.

## Core Principles

Windows-first cross-platform development. Deterministic command execution. Comprehensive logging. Proper tool selection for each task type.

## Platform Requirements

**Environment**: Windows (win32), CMD shell, VS Code + Kiro IDE
**Commands**: Use `executePwsh` for PowerShell, `;` for command separation
**Navigation**: Use `path` parameter, never `cd` command
**Long-Running**: Use `controlPwshProcess` for dev servers, watchers

## Critical Rules

### Command Execution
- **NEVER use `cd` commands** - Always use `path` parameter for directory operations
- **Log large outputs** (>1000 lines) to `.kiro/logs/{feature}-{date}-{operation}.log`
- **Use timeout parameters** for operations >30 seconds
- **Prefer `getDiagnostics`** over shell commands for code quality checks

### Tool Selection Priority
1. **`getDiagnostics`** - First choice for code analysis, syntax errors, type checking
2. **`executePwsh`** - One-time commands, quick operations, immediate output
3. **`controlPwshProcess`** - Long-running processes, dev servers, watchers

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "deploy", "CI/CD", "ops", "build", "release", "automation", "process", "command", "shell", "powershell", "execution"

### Command Selection Rules
- Never use `cd` commands - always use `path` parameter
- Respect project boundaries when navigating
- Use appropriate timeout values for long-running operations
- Log outputs >1000 lines to `.kiro/logs/` directory
- Choose deterministic operations over interactive ones

## Conditional Loading

**Always Load**: For any operational task, command execution, process management

**Load When Needed** (trigger keywords in parentheses):
- **Command Execution** (command, shell, powershell, execute): [operations-command-execution-steering.md](./operations-command-execution-steering.md)
- **Logging & Monitoring** (log, monitor, observability, metrics): [operations-logging-steering.md](./operations-logging-steering.md)
- **Process Management** (process, dev server, watcher, long-running): [operations-process-management-steering.md](./operations-process-management-steering.md)
- **Deployment & Release** (deploy, release, CI/CD, pipeline): [operations-deployment-steering.md](./operations-deployment-steering.md)
- **Troubleshooting** (debug, error, issue, problem): ../../learning/knowledge-base/troubleshooting/ + ../../learning/operations/troubleshooting/

## Resources

**Operations Guides**: ../../learning/operations/{ci-cd-setup,deployment,monitoring-logging,database-migrations}.md
**CI/CD Examples**: ../../learning/operations/ci-examples/ + .github/workflows/
**Quality Checklists**: ../../learning/checklists/{deployment-preparation,security-review}.md