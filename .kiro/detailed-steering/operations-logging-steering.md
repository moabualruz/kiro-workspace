# Operations Logging Steering

**Command**: Log large outputs to files. Use structured logging. Monitor operations continuously. Archive logs appropriately.

## Logging Standards

| Output Size | Action | Log Location |
|-------------|--------|--------------|
| >1000 lines | Log to file | `.kiro/logs/{feature}-{date}-{operation}.log` |
| >30 seconds | Use `timeout` parameter | Same as above |
| <100 lines | Terminal output OK | No logging needed |
| Sensitive data | Never log | N/A |

## Logging Requirements

**Always Log**: Command outputs >1000 lines, failed operations, deployment results, performance metrics
**Never Log**: Sensitive data, secrets, passwords, authentication tokens
**Structured Format**: Include timestamps, operation names, success/failure status, execution time

## Monitoring Integration

**Use `controlPwshProcess` For**:
- Continuous monitoring of logs
- Real-time error detection
- Performance metric collection
- Automated alerting on failures

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "log", "logging", "monitor", "observability", "metrics", "output"

**Logging Rules**:
- Log large outputs to `.kiro/logs/` directory
- Use structured logging formats
- Monitor operations for errors
- Archive logs appropriately

## Conditional Loading

**Always Load**: When executing long-running operations, setting up monitoring, establishing observability

**Load When Needed** (trigger keywords in parentheses):
- **Observability Setup** (metrics, tracing, monitoring): [observability.md](../observability.md)
- **Deployment Logging** (deploy, release, pipeline): [operations-deployment-steering.md](./operations-deployment-steering.md)
- **Error Monitoring** (error, exception, failure): ../../learning/operations/troubleshooting/
- **Performance Monitoring** (performance, benchmark, profiling): ../../learning/operations/performance-monitoring/

## Resources

**Logging Guides**: ../../learning/operations/monitoring-logging.md
**Observability**: ../../learning/operations/observability/
**Troubleshooting**: ../../learning/operations/troubleshooting/