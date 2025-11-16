# Feature Flag Templates

This directory contains reusable feature flag templates for runtime feature control.

## Overview

These templates follow feature flag best practices including:

- **Scope Support**: Global, tenant, plan, and environment scopes
- **Rollout Strategies**: Percentage-based gradual rollouts
- **Caching**: Redis caching for performance
- **Metrics**: Feature usage tracking
- **Annotations**: Declarative feature flag usage

## Templates

- `feature-flag-annotation.kt` - Feature flag annotation
- `feature-flag-service.kt` - Feature flag service implementation
- `feature-flag-aspect.kt` - AOP aspect for annotation processing

## Feature Flag Scopes

### Global Flags

Enabled/disabled for entire system:

```kotlin
@FeatureFlag("new_dashboard")
fun getNewDashboard(): Dashboard { }
```

### Tenant Flags

Enabled/disabled per tenant:

```kotlin
@FeatureFlag("advanced_analytics", scope = FeatureFlagScope.TENANT)
fun getAdvancedAnalytics(): Analytics { }
```

### Plan Flags

Enabled/disabled per subscription plan:

```kotlin
@FeatureFlag("premium_features", scope = FeatureFlagScope.PLAN)
fun getPremiumFeatures(): Features { }
```

### Environment Flags

Enabled/disabled per environment:

```kotlin
@FeatureFlag("beta_feature", scope = FeatureFlagScope.ENVIRONMENT)
fun getBetaFeature(): Feature { }
```

## Rollout Strategies

### Percentage-Based Rollout

Gradually roll out to percentage of users:

```kotlin
featureFlagService.setRolloutPercentage("new_feature", 10) // 10% of users
featureFlagService.setRolloutPercentage("new_feature", 50) // 50% of users
featureFlagService.setRolloutPercentage("new_feature", 100) // All users
```

### User-Based Rollout

Enable for specific users:

```kotlin
featureFlagService.enableForUser("new_feature", userId)
featureFlagService.disableForUser("new_feature", userId)
```

## Usage

### Annotation-Based

```kotlin
@Service
class DashboardService {
  @FeatureFlag("new_dashboard")
  fun getNewDashboard(): Dashboard {
    return Dashboard(/* new implementation */)
  }

  fun getDashboard(): Dashboard {
    return if (featureFlagService.isEnabled("new_dashboard")) {
      getNewDashboard()
    } else {
      getOldDashboard()
    }
  }
}
```

### Programmatic

```kotlin
@Service
class AnalyticsService(
  private val featureFlagService: FeatureFlagService
) {
  fun getAnalytics(): Analytics {
    return if (featureFlagService.isEnabled("advanced_analytics")) {
      getAdvancedAnalytics()
    } else {
      getBasicAnalytics()
    }
  }
}
```

## Best Practices

### 1. Naming Conventions

Use clear, descriptive names:

```kotlin
// ✅ Good
@FeatureFlag("new_user_dashboard")
@FeatureFlag("advanced_analytics_v2")
@FeatureFlag("payment_retry_logic")

// ❌ Avoid
@FeatureFlag("feature1")
@FeatureFlag("new_thing")
@FeatureFlag("temp_fix")
```

### 2. Cleanup

Remove flags after full rollout:

```kotlin
// After 100% rollout, remove the flag
// Delete @FeatureFlag annotation
// Remove feature flag from database
// Update code to use new implementation directly
```

### 3. Monitoring

Track feature flag usage:

```kotlin
featureFlagService.getMetrics("new_feature")
// Returns: {
//   enabled_count: 1000,
//   disabled_count: 500,
//   rollout_percentage: 50,
//   last_updated: "2024-01-15T10:30:00Z"
// }
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- Feature flag service
- Annotation processing
- Caching strategy
- Metrics collection

## References

- [Feature Flags Best Practices](https://martinfowler.com/articles/feature-toggles.html)
- [LaunchDarkly Documentation](https://docs.launchdarkly.com/)
- [Unleash Feature Toggles](https://www.getunleash.io/)
