# Sentry Integration Guide

## Overview

This guide covers integrating Sentry with Spring Boot (Kotlin) and Flutter applications for error tracking and performance monitoring.

## Spring Boot Integration

### 1. Add Dependencies

```kotlin
// build.gradle.kts
dependencies {
    implementation("io.sentry:sentry-spring-boot-starter-jakarta:7.0.0")
    implementation("io.sentry:sentry-logback:7.0.0")
}
```

### 2. Configuration

```yaml
# application.yml
sentry:
  dsn: https://examplePublicKey@o0.ingest.sentry.io/0
  environment: production
  release: my-app@1.0.0
  
  # Trace sampling
  traces-sample-rate: 1.0  # 100% for development, 0.1 for production
  
  # Performance monitoring
  enable-tracing: true
  
  # Tags
  tags:
    tenant: ${TENANT_ID:default}
    region: ${AWS_REGION:us-east-1}
  
  # In-app packages
  in-app-packages:
    - com.example.myapp
  
  # Logging
  logging:
    minimum-event-level: error
    minimum-breadcrumb-level: info
```

### 3. Custom Configuration

```kotlin
import io.sentry.Sentry
import io.sentry.SentryOptions
import io.sentry.spring.jakarta.EnableSentry
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration

@Configuration
@EnableSentry(dsn = "\${sentry.dsn}")
class SentryConfiguration {
    
    @Bean
    fun sentryOptionsConfiguration(): Sentry.OptionsConfiguration<SentryOptions> {
        return Sentry.OptionsConfiguration { options ->
            // Set environment
            options.environment = System.getenv("ENVIRONMENT") ?: "development"
            
            // Set release
            options.release = "my-app@${System.getenv("APP_VERSION") ?: "unknown"}"
            
            // Before send callback (filter/modify events)
            options.beforeSend = SentryOptions.BeforeSendCallback { event, hint ->
                // Filter out health check errors
                if (event.request?.url?.contains("/health") == true) {
                    return@BeforeSendCallback null
                }
                
                // Add custom context
                event.setTag("tenant", getCurrentTenant())
                event.setExtra("user_id", getCurrentUserId())
                
                event
            }
            
            // Before breadcrumb callback
            options.beforeBreadcrumb = SentryOptions.BeforeBreadcrumbCallback { breadcrumb, hint ->
                // Filter sensitive breadcrumbs
                if (breadcrumb.message?.contains("password") == true) {
                    return@BeforeBreadcrumbCallback null
                }
                breadcrumb
            }
            
            // Traces sampler (dynamic sampling)
            options.tracesSampler = SentryOptions.TracesSamplerCallback { samplingContext ->
                val transactionName = samplingContext.transactionContext.name
                
                when {
                    transactionName.contains("/health") -> 0.0  // Never sample health checks
                    transactionName.contains("/api/critical") -> 1.0  // Always sample critical endpoints
                    else -> 0.1  // 10% for everything else
                }
            }
        }
    }
}
```

### 4. Manual Error Capture

```kotlin
import io.sentry.Sentry
import io.sentry.SentryLevel
import io.sentry.protocol.User
import org.springframework.stereotype.Service

@Service
class UserService {
    
    fun getUser(userId: String): User {
        try {
            // Business logic
            return userRepository.findById(userId)
                ?: throw UserNotFoundException("User not found: $userId")
        } catch (e: Exception) {
            // Capture exception with context
            Sentry.withScope { scope ->
                scope.setTag("user_id", userId)
                scope.setTag("tenant", getCurrentTenant())
                scope.setLevel(SentryLevel.ERROR)
                scope.setContexts("user_context", mapOf(
                    "attempted_user_id" to userId,
                    "current_user_id" to getCurrentUserId()
                ))
                Sentry.captureException(e)
            }
            throw e
        }
    }
    
    fun processOrder(order: Order) {
        // Add breadcrumb
        Sentry.addBreadcrumb("Processing order ${order.id}")
        
        try {
            // Business logic
            orderProcessor.process(order)
            
            // Add success breadcrumb
            Sentry.addBreadcrumb("Order ${order.id} processed successfully")
        } catch (e: Exception) {
            // Breadcrumbs will be included automatically
            Sentry.captureException(e)
            throw e
        }
    }
}
```

### 5. Set User Context

```kotlin
import io.sentry.Sentry
import io.sentry.protocol.User
import org.springframework.security.core.context.SecurityContextHolder
import org.springframework.stereotype.Component
import org.springframework.web.filter.OncePerRequestFilter
import javax.servlet.FilterChain
import javax.servlet.http.HttpServletRequest
import javax.servlet.http.HttpServletResponse

@Component
class SentryUserContextFilter : OncePerRequestFilter() {
    
    override fun doFilterInternal(
        request: HttpServletRequest,
        response: HttpServletResponse,
        filterChain: FilterChain
    ) {
        val authentication = SecurityContextHolder.getContext().authentication
        
        if (authentication != null && authentication.isAuthenticated) {
            val user = User().apply {
                id = authentication.name
                username = authentication.name
                email = getUserEmail(authentication)
                ipAddress = request.remoteAddr
            }
            
            Sentry.setUser(user)
            
            // Add tenant context
            Sentry.setTag("tenant", getTenantFromAuth(authentication))
        }
        
        try {
            filterChain.doFilter(request, response)
        } finally {
            // Clear user context after request
            Sentry.setUser(null)
        }
    }
}
```

### 6. Performance Monitoring

```kotlin
import io.sentry.Sentry
import io.sentry.SpanStatus
import org.springframework.stereotype.Service

@Service
class PaymentService {
    
    fun processPayment(payment: Payment): PaymentResult {
        // Start transaction
        val transaction = Sentry.startTransaction("payment.process", "task")
        
        try {
            // Span for validation
            val validationSpan = transaction.startChild("payment.validate")
            try {
                validatePayment(payment)
                validationSpan.status = SpanStatus.OK
            } catch (e: Exception) {
                validationSpan.status = SpanStatus.INTERNAL_ERROR
                validationSpan.throwable = e
                throw e
            } finally {
                validationSpan.finish()
            }
            
            // Span for external API call
            val apiSpan = transaction.startChild("payment.api_call")
            apiSpan.setTag("provider", payment.provider)
            try {
                val result = paymentGateway.charge(payment)
                apiSpan.status = SpanStatus.OK
                return result
            } catch (e: Exception) {
                apiSpan.status = SpanStatus.INTERNAL_ERROR
                apiSpan.throwable = e
                throw e
            } finally {
                apiSpan.finish()
            }
        } finally {
            transaction.finish()
        }
    }
}
```

## Flutter Integration

### 1. Add Dependencies

```yaml
# pubspec.yaml
dependencies:
  sentry_flutter: ^7.14.0
```

### 2. Initialize Sentry

```dart
import 'package:flutter/material.dart';
import 'package:sentry_flutter/sentry_flutter.dart';

Future<void> main() async {
  await SentryFlutter.init(
    (options) {
      options.dsn = 'https://examplePublicKey@o0.ingest.sentry.io/0';
      options.environment = const String.fromEnvironment('ENVIRONMENT', defaultValue: 'development');
      options.release = 'my-app@1.0.0';
      
      // Performance monitoring
      options.tracesSampleRate = 1.0;  // 100% for development
      
      // Attach screenshots on errors
      options.attachScreenshot = true;
      
      // Attach view hierarchy
      options.attachViewHierarchy = true;
      
      // Before send callback
      options.beforeSend = (event, hint) async {
        // Filter health check errors
        if (event.request?.url?.contains('/health') ?? false) {
          return null;
        }
        
        // Add custom context
        event.tags?.addAll({
          'tenant': await getTenantId(),
          'user_type': await getUserType(),
        });
        
        return event;
      };
      
      // Before breadcrumb callback
      options.beforeBreadcrumb = (breadcrumb, hint) {
        // Filter sensitive breadcrumbs
        if (breadcrumb.message?.contains('password') ?? false) {
          return null;
        }
        return breadcrumb;
      };
    },
    appRunner: () => runApp(const MyApp()),
  );
}

class MyApp extends StatelessWidget {
  const MyApp({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'My App',
      // Sentry navigation observer
      navigatorObservers: [
        SentryNavigatorObserver(),
      ],
      home: const HomePage(),
    );
  }
}
```

### 3. Manual Error Capture

```dart
import 'package:sentry_flutter/sentry_flutter.dart';

class UserService {
  Future<User> getUser(String userId) async {
    try {
      final user = await userRepository.findById(userId);
      if (user == null) {
        throw UserNotFoundException('User not found: $userId');
      }
      return user;
    } catch (e, stackTrace) {
      // Capture exception with context
      await Sentry.captureException(
        e,
        stackTrace: stackTrace,
        withScope: (scope) {
          scope.setTag('user_id', userId);
          scope.setTag('tenant', getCurrentTenant());
          scope.setContexts('user_context', {
            'attempted_user_id': userId,
            'current_user_id': getCurrentUserId(),
          });
        },
      );
      rethrow;
    }
  }
  
  Future<void> processOrder(Order order) async {
    // Add breadcrumb
    Sentry.addBreadcrumb(Breadcrumb(
      message: 'Processing order ${order.id}',
      category: 'order',
      level: SentryLevel.info,
    ));
    
    try {
      await orderProcessor.process(order);
      
      // Add success breadcrumb
      Sentry.addBreadcrumb(Breadcrumb(
        message: 'Order ${order.id} processed successfully',
        category: 'order',
        level: SentryLevel.info,
      ));
    } catch (e, stackTrace) {
      await Sentry.captureException(e, stackTrace: stackTrace);
      rethrow;
    }
  }
}
```

### 4. Set User Context

```dart
import 'package:sentry_flutter/sentry_flutter.dart';

Future<void> setUserContext(User user) async {
  await Sentry.configureScope((scope) {
    scope.setUser(SentryUser(
      id: user.id,
      username: user.username,
      email: user.email,
      ipAddress: '{{auto}}',
      extras: {
        'tenant': user.tenantId,
        'subscription_plan': user.subscriptionPlan,
      },
    ));
  });
}

Future<void> clearUserContext() async {
  await Sentry.configureScope((scope) {
    scope.setUser(null);
  });
}
```

### 5. Performance Monitoring

```dart
import 'package:sentry_flutter/sentry_flutter.dart';

class PaymentService {
  Future<PaymentResult> processPayment(Payment payment) async {
    // Start transaction
    final transaction = Sentry.startTransaction(
      'payment.process',
      'task',
    );
    
    try {
      // Span for validation
      final validationSpan = transaction.startChild('payment.validate');
      try {
        await validatePayment(payment);
        validationSpan.status = const SpanStatus.ok();
      } catch (e) {
        validationSpan.status = const SpanStatus.internalError();
        validationSpan.throwable = e;
        rethrow;
      } finally {
        await validationSpan.finish();
      }
      
      // Span for API call
      final apiSpan = transaction.startChild('payment.api_call');
      apiSpan.setTag('provider', payment.provider);
      try {
        final result = await paymentGateway.charge(payment);
        apiSpan.status = const SpanStatus.ok();
        return result;
      } catch (e) {
        apiSpan.status = const SpanStatus.internalError();
        apiSpan.throwable = e;
        rethrow;
      } finally {
        await apiSpan.finish();
      }
    } finally {
      await transaction.finish();
    }
  }
}
```

### 6. Network Monitoring

```dart
import 'package:dio/dio.dart';
import 'package:sentry_dio/sentry_dio.dart';

final dio = Dio();

// Add Sentry interceptor
dio.addSentry();

// Now all HTTP requests will be tracked
final response = await dio.get('https://api.example.com/users');
```

## Best Practices

### 1. Filter Sensitive Data

```kotlin
// Spring Boot
options.beforeSend = SentryOptions.BeforeSendCallback { event, hint ->
    event.request?.data?.let { data ->
        if (data is Map<*, *>) {
            data.remove("password")
            data.remove("credit_card")
            data.remove("api_key")
        }
    }
    event
}
```

```dart
// Flutter
options.beforeSend = (event, hint) async {
  event.request?.data?.remove('password');
  event.request?.data?.remove('credit_card');
  event.request?.data?.remove('api_key');
  return event;
};
```

### 2. Use Appropriate Sample Rates

```yaml
# Development
sentry:
  traces-sample-rate: 1.0

# Production
sentry:
  traces-sample-rate: 0.1
```

### 3. Add Context

```kotlin
Sentry.setTag("tenant", tenantId)
Sentry.setExtra("request_id", requestId)
Sentry.setContext("business_context", mapOf(
    "order_id" to orderId,
    "customer_id" to customerId
))
```

### 4. Use Breadcrumbs

```kotlin
Sentry.addBreadcrumb("User logged in")
Sentry.addBreadcrumb("Fetching user profile")
Sentry.addBreadcrumb("Profile loaded successfully")
```

## References

- [Sentry Spring Boot Documentation](https://docs.sentry.io/platforms/java/guides/spring-boot/)
- [Sentry Flutter Documentation](https://docs.sentry.io/platforms/flutter/)
- [Sentry Performance Monitoring](https://docs.sentry.io/product/performance/)
