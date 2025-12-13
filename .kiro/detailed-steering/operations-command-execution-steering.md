# Operations Command Execution Steering

**Command**: Execute commands deterministically. Use appropriate tools for each task. Log outputs properly. Respect platform constraints.

## Command Execution Standards

**Navigation**:
- **NEVER use `cd` commands** - Always use `path` parameter for directory operations
- Respect project boundaries when navigating between directories
- Use relative paths from workspace root

**Execution**:
- Prefer `getDiagnostics` over shell commands for code analysis
- Use appropriate timeout values for long-running operations
- Log outputs >1000 lines to `.kiro/logs/` directory
- Choose deterministic operations over interactive ones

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

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "command", "execute", "shell", "powershell", "run", "script"

**Execution Rules**:
- Validate command success before proceeding
- Provide clear error messages with suggested fixes
- Log failed operations for debugging
- Use appropriate tools for each task type

## Conditional Loading

**Always Load**: When executing any commands, running scripts, performing operations

**Load When Needed** (trigger keywords in parentheses):
- **Code Analysis** (lint, type check, syntax): [quality-steering.md](../quality-steering.md)
- **Build Operations** (build, compile, package): ../../learning/operations/ci-examples/
- **File Operations** (file, directory, copy, move): Use shell commands directly
- **Git Operations** (git, commit, push, pull): Use shell commands directly

## Resources

**Command Examples**: ../../learning/operations/command-examples/
**Troubleshooting**: ../../learning/operations/troubleshooting/