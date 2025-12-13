# Operations & Maintenance (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [Operations Steering](./operations-steering.md) - Generic operations guidance with conditional links
- **Specialized Documents**:
  - [Command Execution](./operations-command-execution-steering.md)
  - [Logging](./operations-logging-steering.md)
  - [Process Management](./operations-process-management-steering.md)
  - [Deployment](./operations-deployment-steering.md)

---

# Operations & Maintenance (Original Content)

**Core Principle**: Windows-first operations with deterministic command execution, comprehensive logging, and proper tool selection for each task type.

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

## Logging Standards

| Output Size | Action | Log Location |
|-------------|--------|--------------|
| >1000 lines | Log to file | `.kiro/logs/{feature}-{date}-{operation}.log` |
| >30 seconds | Use `timeout` parameter | Same as above |
| <100 lines | Terminal output OK | No logging needed |
| Sensitive data | Never log | N/A |

## Process Management

**Use `controlPwshProcess` For**:

- npm run dev, yarn start, webpack --watch
- cargo watch, jest --watch
- Development servers and file watchers
- Any process that runs indefinitely

**Use `executePwsh` For**:

- One-time build commands
- Quick file operations
- Immediate output needed
- Commands that complete quickly

**Use `getDiagnostics` For**:

- Code quality checks
- Syntax errors and type checking
- Linting issues and warnings
- IDE-integrated analysis

## Tool Selection Guidelines

### getDiagnostics vs Shell Commands

**Always Use `getDiagnostics` For**:

- **Syntax Errors**: Language parser errors, missing semicolons, bracket mismatches
- **Type Checking**: TypeScript errors, Rust borrow checker, Python type hints
- **Linting Issues**: ESLint, Clippy, Pylint warnings and errors
- **Import/Module Errors**: Missing imports, circular dependencies, module resolution
- **Real-time Feedback**: Immediate error highlighting as you type
- **IDE Integration**: Leverages language servers and IDE intelligence
- **Cross-file Analysis**: Understanding project-wide dependencies and references

**Use Shell Commands When**:

- **Build Processes**: Complex build systems (Make, Gradle, Cargo build with custom flags)
- **Package Management**: Installing dependencies, updating packages
- **Git Operations**: Version control commands, branch management
- **File System Operations**: Creating directories, copying files, permissions
- **CI/CD Integration**: Automated testing pipelines, deployment scripts
- **Performance Profiling**: Benchmarking, memory analysis, performance testing
- **System Integration**: Environment setup, service management, system configuration
- **Batch Operations**: Processing multiple files, bulk transformations
- **Custom Tooling**: Project-specific scripts, custom build tools

### Decision Matrix

| Task Type | Use getDiagnostics | Use Shell Commands | Reason |
|-----------|-------------------|-------------------|---------|
| **Code Quality** | ✅ Primary | ❌ Fallback only | IDE integration provides better context |
| **Build/Compile** | ❌ No | ✅ Yes | Complex build systems need shell access |
| **Testing** | ⚠️ Simple tests | ✅ Full test suites | Shell commands handle test runners better |
| **Deployment** | ❌ No | ✅ Yes | Requires system-level operations |
| **File Operations** | ❌ No | ✅ Yes | Direct file system manipulation needed |
| **Package Management** | ❌ No | ✅ Yes | Requires package manager CLI tools |

## AI Assistant Behavior

### Automatic Loading Triggers

Load this file when detecting keywords: "deploy", "CI/CD", "ops", "build", "release", "automation", "process", "command", "shell", "powershell", "execution"

### Command Selection Rules

**Navigation**:

- Never use `cd` commands - always use `path` parameter
- Respect project boundaries when navigating between directories
- Use relative paths from workspace root

**Execution**:

- Prefer `getDiagnostics` over shell commands for code analysis
- Use appropriate timeout values for long-running operations
- Log outputs >1000 lines to `.kiro/logs/` directory
- Choose deterministic operations over interactive ones

**Error Handling**:

- Validate command success before proceeding
- Provide clear error messages with suggested fixes
- Log failed operations for debugging

## Conditional Loading

**Always Load**: This file for any operational task

**Load When Needed** (trigger keywords in parentheses):

- **Monitoring** (monitor, metrics, logs, observability): [observability.md](../detailed-steering/observability.md) + ../../learning/operations/observability/
- **Security Operations** (security, auth, permissions, vulnerability): [security-compliance.md](../detailed-steering/security-compliance.md) + ../../learning/best-practices/security/
- **Quality Automation** (quality, lint, test, coverage): [quality-standards.md](../detailed-steering/quality-standards.md) + ../../learning/operations/ci-examples/
- **Troubleshooting** (debug, error, issue, problem): ../../learning/knowledge-base/troubleshooting/ + ../../learning/operations/troubleshooting/

## Resources

**Operations Guides**: ../../learning/operations/{ci-cd-setup,deployment,monitoring-logging,database-migrations}.md

**CI/CD Examples**: ../../learning/operations/ci-examples/ + .github/workflows/

**Quality Checklists**: ../../learning/checklists/{deployment-preparation,security-review}.md

## See Also

**Core**: [product.md](./product.md) | [structure.md](./structure.md) | [tech.md](./tech.md)

**Detailed** (conditional): [observability](../detailed-steering/observability.md) | [security-compliance](../detailed-steering/security-compliance.md) | [quality-standards](../detailed-steering/quality-standards.md)
