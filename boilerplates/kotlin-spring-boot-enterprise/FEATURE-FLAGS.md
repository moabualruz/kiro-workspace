# Feature Flags Best Practices

This guide documents best practices for implementing and managing feature flags in multi-tenant SaaS applications.

## Overview

Feature flags enable runtime control of features without code deployment. They support:

- Gradual rollout to users
- A/B testing
- Kill switches for problematic features
- Tenant-specific feature access
- Plan-based feature availability

## Scope Hierarchy

Feature flags support multiple scopes with a clear priority order:

```
TENANT (highest priority)
  ↓
PLAN
  ↓
ENVIRONMENT
  ↓
GLOBAL (lowest priority)
```

When checking if a feature is enabled, the system evaluates scopes in order and returns the first match.

### Scope Types

#### GLOBAL Scope

Applies to all tenants, all plans, all environments.

**Use Cases:**

- Infrastructure features (logging, monitoring)
- Security features (authentication, encryption)
- Core platform features

**Example:**

```kotlin
val flag = FeatureFlag(
    key = "feature.structured-logging",
    enabled = true,
    scope = FeatureFlagScope.GLOBAL
)
```

#### ENVIRONMENT Scope

Applies to specific environments (dev, staging, production).

**Use Cases:**

- Beta features in staging only
- Debug features in dev only
- Performance optimizations in production

**Example:**

```kotlin
val flag = FeatureFlag(
    key = "feature.debug-endpoints",
    enabled = true,
    scope = FeatureFlagScope.ENVIRONMENT,
    environment = "dev"
)
```

#### PLAN Scope

Applies to all tenants on a specific plan (free, pro, enterprise).

**Use Cases:**

- Premium features for paid plans
- Advanced analytics for enterprise
- API rate limits by plan

**Example:**

```kotlin
val flag = FeatureFlag(
    key = "feature.advanced-analytics",
    enabled = true,
    scope = FeatureFlagScope.PLAN,
    plan = TenantPlan.ENTERPRISE
)
```

#### TENANT Scope

Applies to a specific tenant only.

**Use Cases:**

- Early access for specific customers
- Custom features for enterprise clients
- Tenant-specific bug fixes

**Example:**

```kotlin
val flag = FeatureFlag(
    key = "feature.custom-branding",
    enabled = true,
    scope = FeatureFlagScope.TENANT,
    tenantId = UUID.fromString("...")
)
```

## Rollout Strategies

### Percentage-Based Rollout

Gradually roll out features to a percentage of users.

**Benefits:**

- Detect issues with small user base first
- Minimize blast radius of bugs
- Gather feedback before full rollout
- A/B testing capabilities

**Implementation:**

```kotlin
val flag = FeatureFlag(
    key = "feature.new-dashboard",
    enabled = true,
    scope = FeatureFlagScope.GLOBAL,
    rolloutPercentage = 10  // 10% of users
)

// Check if enabled for specific user
val enabled = featureFlagService.isEnabled(
    flagKey = "feature.new-dashboard",
    tenantId = tenantId,
    userId = userId  // Used for consistent rollout
)
```

**Rollout Schedule:**

```
Day 1:  10% rollout
Day 3:  25% rollout
Day 5:  50% rollout
Day 7:  100% rollout
```

### Canary Deployment

Deploy to a small subset of infrastructure first.

**Process:**

1. Deploy to canary environment (10% of traffic)
2. Monitor metrics and errors
3. If healthy, increase to 25%
4. Continue until 100%

**Feature Flag Integration:**

```kotlin
val flag = FeatureFlag(
    key = "feature.new-api-version",
    enabled = true,
    scope = FeatureFlagScope.ENVIRONMENT,
    environment = "canary",
    rolloutPercentage = 10
)
```

### Blue-Green Deployment

Run two identical environments and switch traffic.

**Process:**

1. Deploy new version to "green" environment
2. Run smoke tests
3. Switch traffic from "blue" to "green"
4. Keep "blue" as rollback target

**Feature Flag Integration:**

```kotlin
val flag = FeatureFlag(
    key = "feature.use-green-environment",
    enabled = false,  // Initially disabled
    scope = FeatureFlagScope.GLOBAL,
    rolloutPercentage = 0
)

// When ready to switch
flag.copy(rolloutPercentage = 100)
```

## Naming Conventions

Use clear, hierarchical naming for feature flags.

**Format:** `feature.{domain}.{feature-name}`

**Examples:**

```
feature.analytics.advanced-reporting
feature.billing.usage-metering
feature.auth.webauthn
feature.api.graphql-persisted-queries
feature.ui.dark-mode
feature.infrastructure.structured-logging
```

**Avoid:**

- Generic names: `feature.new-thing`, `feature.beta`
- Abbreviations: `feature.adv-rpt` (use `feature.analytics.advanced-reporting`)
- Unclear domains: `feature.x`, `feature.temp`

## Implementation Patterns

### Kill Switch Pattern

Quickly disable a problematic feature without redeployment.

```kotlin
@Service
class PaymentService(private val featureFlagService: FeatureFlagService) {
    
    fun processPayment(tenantId: UUID, payment: Payment): PaymentResult {
        // Kill switch: disable if issues detected
        if (!featureFlagService.isEnabled("feature.payments.enabled", tenantId)) {
            throw FeatureDisabledException("Payments temporarily disabled")
        }
        
        return processPaymentInternal(payment)
    }
}
```

### Gradual Migration Pattern

Migrate from old to new implementation gradually.

```kotlin
@Service
class DataService(private val featureFlagService: FeatureFlagService) {
    
    fun getData(tenantId: UUID, id: String): Data {
        return if (featureFlagService.isEnabled("feature.data.new-storage", tenantId)) {
            // New implementation
            getDataFromNewStorage(id)
        } else {
            // Old implementation
            getDataFromLegacyStorage(id)
        }
    }
}
```

### Experiment Pattern

Run A/B tests with feature flags.

```kotlin
@Service
class UIService(private val featureFlagService: FeatureFlagService) {
    
    fun renderDashboard(tenantId: UUID, userId: UUID): Dashboard {
        return if (featureFlagService.isEnabled("feature.ui.new-dashboard", tenantId, userId)) {
            // Variant A: New dashboard
            renderNewDashboard()
        } else {
            // Variant B: Old dashboard
            renderOldDashboard()
        }
    }
}
```

### Permission Pattern

Use feature flags for permission-based access.

```kotlin
@Service
class AnalyticsService(private val featureFlagService: FeatureFlagService) {
    
    @CheckQuota(type = QuotaType.API_CALLS_PER_HOUR)
    fun getAdvancedAnalytics(tenantId: UUID): Analytics {
        if (!featureFlagService.isEnabled("feature.analytics.advanced", tenantId)) {
            throw FeatureNotEnabledException("Advanced analytics not available for your plan")
        }
        
        return computeAdvancedAnalytics()
    }
}
```

## Monitoring and Observability

### Metrics to Track

```promql
# Feature flag checks
rate(feature_flag_checks_total{flag="feature.new-dashboard"}[5m])

# Feature flag enabled percentage
feature_flag_enabled_percentage{flag="feature.new-dashboard"}

# Feature adoption
rate(feature_usage_total{flag="feature.new-dashboard"}[1h])

# Feature errors
rate(feature_errors_total{flag="feature.new-dashboard"}[5m])
```

### Grafana Dashboard

Create a dashboard showing:

- Feature flag status (enabled/disabled)
- Rollout percentage
- Adoption rate
- Error rate by feature
- Performance impact

### Logging

Log feature flag decisions for debugging:

```kotlin
logger.debug(
    "Feature flag check",
    mapOf(
        "flag_key" to "feature.new-dashboard",
        "tenant_id" to tenantId,
        "user_id" to userId,
        "enabled" to true,
        "scope" to "TENANT",
        "rollout_percentage" to 50
    )
)
```

## Lifecycle Management

### Creation

1. Create flag with 0% rollout
2. Deploy code that checks the flag
3. Verify flag is working
4. Start gradual rollout

```kotlin
val flag = FeatureFlag(
    key = "feature.new-api",
    enabled = true,
    scope = FeatureFlagScope.GLOBAL,
    rolloutPercentage = 0  // Start at 0%
)
featureFlagService.createOrUpdateFlag(flag)
```

### Rollout

Gradually increase rollout percentage:

```
Day 1:  0% → 5%
Day 2:  5% → 10%
Day 3:  10% → 25%
Day 4:  25% → 50%
Day 5:  50% → 100%
```

### Monitoring

Monitor metrics during rollout:

- Error rate
- Latency
- User complaints
- Resource usage

### Completion

Once at 100% rollout:

1. Remove feature flag checks from code
2. Simplify code to use new implementation only
3. Delete feature flag from database
4. Deploy code changes

```kotlin
// Before: with feature flag
fun getData(tenantId: UUID): Data {
    return if (featureFlagService.isEnabled("feature.new-api", tenantId)) {
        getDataFromNewApi()
    } else {
        getDataFromOldApi()
    }
}

// After: feature flag removed
fun getData(tenantId: UUID): Data {
    return getDataFromNewApi()
}
```

### Deprecation

For deprecated features:

1. Set rollout to 0%
2. Add deprecation notice in logs
3. Notify users of deprecation date
4. Remove after deprecation period

```kotlin
val flag = FeatureFlag(
    key = "feature.legacy-api",
    enabled = false,
    scope = FeatureFlagScope.GLOBAL,
    rolloutPercentage = 0,
    metadata = mapOf(
        "deprecated_at" to "2024-11-16",
        "removal_date" to "2025-02-16",
        "migration_guide" to "https://docs.example.com/migration"
    )
)
```

## Common Pitfalls

### 1. Feature Flag Debt

**Problem:** Accumulating old feature flags that are never cleaned up.

**Solution:**

- Set removal dates when creating flags
- Regularly audit and remove completed flags
- Document flag lifecycle

### 2. Inconsistent Rollout

**Problem:** Same user gets different flag values on different requests.

**Solution:**

- Use user ID for consistent hashing
- Cache flag decisions
- Use sticky sessions if needed

### 3. Cascading Failures

**Problem:** Feature flag service goes down, breaking entire application.

**Solution:**

- Cache flag values locally
- Default to safe behavior if service unavailable
- Use circuit breakers

### 4. Performance Impact

**Problem:** Feature flag checks add latency.

**Solution:**

- Use multi-level caching (L1 + L2)
- Batch flag checks
- Use async flag updates

### 5. Scope Confusion

**Problem:** Flags not working as expected due to scope priority.

**Solution:**

- Document scope hierarchy clearly
- Test flag combinations
- Use logging to debug scope resolution

## Testing

### Unit Tests

```kotlin
@Test
fun testFeatureFlagRollout() {
    val flag = FeatureFlag(
        key = "test.feature",
        enabled = true,
        scope = FeatureFlagScope.GLOBAL,
        rolloutPercentage = 50
    )
    
    // Test that ~50% of users get the feature
    val enabledCount = (1..1000).count { userId ->
        featureFlagService.isEnabled("test.feature", tenantId, UUID.randomUUID())
    }
    
    assertTrue(enabledCount in 400..600)  // ~50% ± 10%
}
```

### Integration Tests

```kotlin
@SpringBootTest
class FeatureFlagIntegrationTest {
    
    @Test
    fun testScopeHierarchy() {
        val tenantId = UUID.randomUUID()
        
        // Create global flag (disabled)
        featureFlagService.createOrUpdateFlag(FeatureFlag(
            key = "test.feature",
            enabled = false,
            scope = FeatureFlagScope.GLOBAL
        ))
        
        // Create tenant flag (enabled)
        featureFlagService.createOrUpdateFlag(FeatureFlag(
            key = "test.feature",
            enabled = true,
            scope = FeatureFlagScope.TENANT,
            tenantId = tenantId
        ))
        
        // Tenant flag should take precedence
        assertTrue(featureFlagService.isEnabled("test.feature", tenantId))
    }
}
```

## References

- [Feature Toggles (Martin Fowler)](https://martinfowler.com/articles/feature-toggles.html)
- [LaunchDarkly Feature Management](https://launchdarkly.com/)
- [Unleash Feature Flags](https://www.getunleash.io/)
- [Continuous Deployment with Feature Flags](https://www.atlassian.com/continuous-delivery/continuous-deployment)
