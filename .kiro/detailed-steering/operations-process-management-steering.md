# Operations Process Management Steering

**Command**: Use `controlPwshProcess` for long-running tasks. Manage processes properly. Handle interrupts gracefully. Monitor resource usage.

## Process Management Standards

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

## Process Lifecycle

**Start**: Validate environment, check dependencies, log startup
**Monitor**: Track resource usage, detect failures, log status
**Stop**: Graceful shutdown, cleanup resources, log completion
**Error Handling**: Restart on failure, alert on critical errors, log incidents

## Resource Management

**Limits**: Set memory limits, CPU quotas, timeout parameters
**Monitoring**: Track process health, resource consumption, error rates
**Cleanup**: Remove temporary files, close connections, free resources

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "process", "server", "watcher", "long-running", "dev server", "background"

**Process Rules**:
- Choose appropriate tool for process type
- Monitor process health continuously
- Handle interrupts and shutdowns gracefully
- Log process lifecycle events

## Conditional Loading

**Always Load**: When managing long-running processes, setting up development environments, deploying services

**Load When Needed** (trigger keywords in parentheses):
- **Development Servers** (dev server, hot reload, watch): ../../learning/operations/development-servers/
- **CI/CD Pipelines** (pipeline, automation, build): ../../learning/operations/ci-examples/
- **Deployment Processes** (deploy, release, orchestration): [operations-deployment-steering.md](./operations-deployment-steering.md)
- **Resource Monitoring** (memory, cpu, performance): ../../learning/operations/performance-monitoring/

## Resources

**Process Management**: ../../learning/operations/process-management/
**Development Setup**: ../../learning/operations/development-environment/
**Deployment**: ../../learning/operations/deployment/