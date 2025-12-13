# Operations Deployment Steering

**Command**: Deploy deterministically. Validate before deployment. Rollback on failure. Monitor post-deployment.

## Deployment Standards

**Pre-deployment**:
- Validate environment and dependencies
- Run comprehensive tests
- Check configuration and secrets
- Backup current state

**Deployment Process**:
- Use deterministic deployment scripts
- Deploy to staging first
- Validate deployment success
- Monitor for errors

**Post-deployment**:
- Run smoke tests
- Monitor performance metrics
- Alert on anomalies
- Document deployment results

## Rollback Strategy

**Automatic Rollback**: On critical failures, deployment errors, performance degradation
**Manual Rollback**: When requested, on business decisions
**Validation**: Ensure rollback success, data integrity, service availability

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "deploy", "deployment", "release", "rollout", "production"

**Deployment Rules**:
- Validate all prerequisites before deployment
- Use staging environments for testing
- Monitor deployments continuously
- Have rollback plans ready

## Conditional Loading

**Always Load**: When deploying to production, releasing software, updating live systems

**Load When Needed** (trigger keywords in parentheses):
- **CI/CD Setup** (pipeline, automation, build): ../../learning/operations/ci-examples/
- **Environment Management** (staging, production, config): ../../learning/operations/environment-management/
- **Monitoring** (metrics, alerting, observability): [observability.md](../observability.md)
- **Security Deployment** (security, compliance, audit): [security-steering.md](../security-steering.md)

## Resources

**Deployment Guides**: ../../learning/operations/deployment/
**CI/CD Examples**: ../../learning/operations/ci-examples/
**Checklists**: ../../learning/checklists/deployment-preparation.md