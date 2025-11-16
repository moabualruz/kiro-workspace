# Kubernetes Deployment Strategies

## Overview

Deployment strategies define how application updates are rolled out to minimize downtime and risk. This guide covers rolling updates, blue-green deployments, canary deployments, and shadow traffic patterns.

## Rolling Updates

### Default Strategy

```yaml
apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: myapp\n  namespace: prod-tenant-1\nspec:\n  replicas: 3\n  strategy:\n    type: RollingUpdate\n    rollingUpdate:\n      maxSurge: 1        # Max pods above desired replicas\n      maxUnavailable: 0  # Max pods unavailable during update\n  selector:\n    matchLabels:\n      app: myapp\n  template:\n    metadata:\n      labels:\n        app: myapp\n    spec:\n      containers:\n        - name: app\n          image: myapp:2.0.0\n          ports:\n            - containerPort: 8080\n          livenessProbe:\n            httpGet:\n              path: /health\n              port: 8080\n            initialDelaySeconds: 30\n            periodSeconds: 10\n          readinessProbe:\n            httpGet:\n              path: /ready\n              port: 8080\n            initialDelaySeconds: 5\n            periodSeconds: 5\n```

### Rolling Update Parameters

- **maxSurge**: Maximum pods above desired replicas (default: 25%)
- **maxUnavailable**: Maximum pods unavailable (default: 25%)

**Fast rollout** (accept temporary overprovisioning):
```yaml
strategy:\n  type: RollingUpdate\n  rollingUpdate:\n    maxSurge: 2\n    maxUnavailable: 0\n```

**Conservative rollout** (minimize resource usage):
```yaml\nstrategy:\n  type: RollingUpdate\n  rollingUpdate:\n    maxSurge: 0\n    maxUnavailable: 1\n```

### Monitor Rolling Update

```bash\n# Watch deployment progress\nkubectl rollout status deployment/myapp -n prod-tenant-1\n\n# View rollout history\nkubectl rollout history deployment/myapp -n prod-tenant-1\n\n# Rollback to previous version\nkubectl rollout undo deployment/myapp -n prod-tenant-1\n\n# Rollback to specific revision\nkubectl rollout undo deployment/myapp --to-revision=2 -n prod-tenant-1\n```

## Blue-Green Deployment

### Architecture

Two identical production environments (blue and green). Switch traffic between them.

```yaml\napiVersion: v1\nkind: Service\nmetadata:\n  name: myapp\n  namespace: prod-tenant-1\nspec:\n  selector:\n    app: myapp\n    version: blue  # Currently serving traffic\n  ports:\n    - port: 80\n      targetPort: 8080\n---\n# Blue deployment (current)\napiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: myapp-blue\n  namespace: prod-tenant-1\nspec:\n  replicas: 3\n  selector:\n    matchLabels:\n      app: myapp\n      version: blue\n  template:\n    metadata:\n      labels:\n        app: myapp\n        version: blue\n    spec:\n      containers:\n        - name: app\n          image: myapp:1.0.0\n---\n# Green deployment (new version)\napiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: myapp-green\n  namespace: prod-tenant-1\nspec:\n  replicas: 3\n  selector:\n    matchLabels:\n      app: myapp\n      version: green\n  template:\n    metadata:\n      labels:\n        app: myapp\n        version: green\n    spec:\n      containers:\n        - name: app\n          image: myapp:2.0.0\n```

### Switch Traffic

```bash\n# Test green deployment\nkubectl port-forward svc/myapp-green 8080:80 -n prod-tenant-1\n\n# Switch service to green\nkubectl patch service myapp -p '{\"spec\":{\"selector\":{\"version\":\"green\"}}}' -n prod-tenant-1\n\n# Verify traffic is flowing to green\nkubectl get endpoints myapp -n prod-tenant-1\n\n# If issues, switch back to blue\nkubectl patch service myapp -p '{\"spec\":{\"selector\":{\"version\":\"blue\"}}}' -n prod-tenant-1\n```

### Blue-Green Advantages

- Instant rollback (just switch service selector)
- Full testing before traffic switch
- Zero downtime deployment
- Easy A/B testing

### Blue-Green Disadvantages

- Requires 2x resources during deployment
- Database migrations must be backward compatible
- Stateful applications are complex

## Canary Deployment

### Gradual Traffic Shift

```yaml\napiVersion: networking.istio.io/v1beta1\nkind: VirtualService\nmetadata:\n  name: myapp\n  namespace: prod-tenant-1\nspec:\n  hosts:\n    - myapp\n  http:\n    - match:\n        - headers:\n            user-agent:\n              regex: \".*Chrome.*\"\n      route:\n        - destination:\n            host: myapp\n            subset: v2\n    - route:\n        - destination:\n            host: myapp\n            subset: v1\n          weight: 95\n        - destination:\n            host: myapp\n            subset: v2\n          weight: 5\n---\napiVersion: networking.istio.io/v1beta1\nkind: DestinationRule\nmetadata:\n  name: myapp\n  namespace: prod-tenant-1\nspec:\n  host: myapp\n  subsets:\n    - name: v1\n      labels:\n        version: v1\n    - name: v2\n      labels:\n        version: v2\n```

### Canary Rollout Script

```bash\n#!/bin/bash\n\n# Deploy new version\nkubectl set image deployment/myapp-canary app=myapp:2.0.0 -n prod-tenant-1\n\n# Monitor metrics\nfor i in {1..5}; do\n  echo \"Canary phase $i/5\"\n  \n  # Check error rate\n  ERROR_RATE=$(kubectl exec -it prometheus-0 -n monitoring -- \\\n    promtool query instant 'rate(http_requests_total{status=~\"5..\"}[5m])')\n  \n  if [ \"$ERROR_RATE\" -gt \"0.01\" ]; then\n    echo \"High error rate detected, rolling back\"\n    kubectl rollout undo deployment/myapp-canary -n prod-tenant-1\n    exit 1\n  fi\n  \n  # Increase traffic\n  WEIGHT=$((i * 20))\n  kubectl patch virtualservice myapp --type merge -p \\\n    \"{\\\"spec\\\":{\\\"http\\\":[{\\\"route\\\":[{\\\"destination\\\":{\\\"host\\\":\\\"myapp\\\",\\\"subset\\\":\\\"v1\\\"},\\\"weight\\\":$((100-WEIGHT))},{\\\"destination\\\":{\\\"host\\\":\\\"myapp\\\",\\\"subset\\\":\\\"v2\\\"},\\\"weight\\\":$WEIGHT}]}]}}\" \\\n    -n prod-tenant-1\n  \n  sleep 300  # Wait 5 minutes between phases\ndone\n\necho \"Canary deployment successful\"\n```

### Canary Advantages

- Gradual risk reduction
- Real-world testing with subset of users
- Easy rollback if issues detected
- Minimal resource overhead

### Canary Disadvantages

- Slower rollout
- Complex monitoring required
- Requires traffic splitting capability

## Shadow Traffic Deployment

### Mirror Traffic to New Version

```yaml\napiVersion: networking.istio.io/v1beta1\nkind: VirtualService\nmetadata:\n  name: myapp\n  namespace: prod-tenant-1\nspec:\n  hosts:\n    - myapp\n  http:\n    - route:\n        - destination:\n            host: myapp\n            subset: v1\n      mirror:\n        host: myapp\n        subset: v2\n      mirrorPercent: 100  # Mirror 100% of traffic\n```

### Shadow Traffic Advantages

- Test new version with real traffic
- No impact on user experience
- Detect issues before full rollout
- Validate performance characteristics

## Recreate Strategy

### Full Replacement

```yaml\napiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: myapp\nspec:\n  strategy:\n    type: Recreate  # Delete all pods, then create new ones\n  replicas: 3\n```

### When to Use

- Database schema changes
- Breaking configuration changes
- Stateful applications
- When downtime is acceptable

## Deployment Checklist

### Pre-Deployment

- [ ] Test new version in staging
- [ ] Review changes and dependencies
- [ ] Prepare rollback plan
- [ ] Notify stakeholders
- [ ] Schedule maintenance window (if needed)
- [ ] Backup database
- [ ] Verify monitoring and alerting

### During Deployment

- [ ] Monitor error rates
- [ ] Monitor latency
- [ ] Monitor resource usage
- [ ] Check application logs
- [ ] Verify health checks passing
- [ ] Monitor user-facing metrics

### Post-Deployment

- [ ] Verify all pods are running
- [ ] Check application functionality
- [ ] Monitor for 24 hours
- [ ] Document deployment
- [ ] Update runbooks

## Deployment Monitoring

### Prometheus Queries

**Deployment replica status**:
```\nkube_deployment_status_replicas{deployment=\"myapp\"}\n```

**Pod restart count**:
```\nkube_pod_container_status_restarts_total{pod=~\"myapp-.*\"}\n```

**Error rate during deployment**:
```\nsum(rate(http_requests_total{status=~\"5..\"}[5m])) by (deployment)\n```

**Latency during deployment**:
```\nhistogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))\n```

### Alert Rules

```yaml\ngroups:\n  - name: deployment\n    rules:\n      - alert: DeploymentReplicasMismatch\n        expr: |\n          kube_deployment_spec_replicas != kube_deployment_status_replicas_available\n        for: 5m\n        annotations:\n          summary: \"Deployment {{ $labels.deployment }} replicas mismatch\"\n      \n      - alert: DeploymentGenerationMismatch\n        expr: |\n          kube_deployment_status_observed_generation != kube_deployment_metadata_generation\n        for: 5m\n        annotations:\n          summary: \"Deployment {{ $labels.deployment }} generation mismatch\"\n```

## Best Practices

1. **Always use health checks** - Readiness and liveness probes
2. **Test in staging first** - Validate before production
3. **Monitor during deployment** - Watch key metrics
4. **Have rollback plan** - Know how to revert quickly
5. **Use gradual rollouts** - Canary or blue-green for critical services
6. **Document procedures** - Create runbooks
7. **Automate deployments** - Use CI/CD pipelines
8. **Communicate changes** - Notify stakeholders
9. **Verify functionality** - Test after deployment
10. **Keep previous versions** - Enable quick rollback

## References

- [Kubernetes Deployments](https://kubernetes.io/docs/concepts/workloads/controllers/deployment/)\n- [Deployment Strategies](https://kubernetes.io/docs/tutorials/kubernetes-basics/update/update-intro/)\n- [Istio Traffic Management](https://istio.io/latest/docs/tasks/traffic-management/)\n- [Blue-Green Deployments](https://martinfowler.com/bliki/BlueGreenDeployment.html)\n- [Canary Deployments](https://martinfowler.com/bliki/CanaryRelease.html)\n```
