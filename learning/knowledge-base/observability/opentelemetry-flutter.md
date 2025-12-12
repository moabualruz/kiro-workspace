# OpenTelemetry Integration for Flutter

## Overview

This guide covers integrating OpenTelemetry and Sentry into Flutter applications for comprehensive observability with traces, metrics, and error tracking.

## Current State (2024)

**Important**: As of 2024, there is no official OpenTelemetry SDK for Dart/Flutter. The community is working on a donation proposal for a full Dart SDK. In the meantime, we use:

1. **Sentry** for error tracking, performance monitoring, and basic tracing
2. **Custom HTTP instrumentation** for manual trace propagation
3. **Future OpenTelemetry Dart SDK** (when available)

## Dependencies

Add to your `pubspec.yaml`:

```yaml
dependencies:
  # Sentry for error tracking and performance monitoring
  sentry_flutter: ^8.11.0
  
  # HTTP client with interceptors for trace propagation
  dio: ^5.7.0
  
  # Logging
  logger: ^2.4.0
  
  # For structured logging
  json_annotation: ^4.9.0

dev_dependencies:
  # Code generation
  build_runner: ^2.4.13
  json_serializable: ^6.8.0
```

## Sentry Integration

### Basic Setup

Initialize Sentry in your `main.dart`:

```dart
import 'package:flutter/material.dart';
import 'package:sentry_flutter/sentry_flutter.dart';

Future<void> main() async {
  await SentryFlutter.init(
    (options) {
      options.dsn = 'YOUR_SENTRY_DSN';
      options.environment = const String.fromEnvironment(
        'ENVIRONMENT',
        defaultValue: 'development',
      );
      options.release = 'app-name@1.0.0+1';
      
      // Performance Monitoring
      options.tracesSampleRate = 1.0; // 100% in dev, reduce in prod (0.1 = 10%)
      options.profilesSampleRate = 1.0; // Profiling sample rate
      
      // Enable automatic breadcrumbs
      options.enableAutoSessionTracking = true;
      options.sessionTrackingIntervalMillis = 30000;
      
      // Attach screenshots on errors
      options.attachScreenshot = true;
      options.screenshotQuality = SentryScreenshotQuality.medium;
      
      // Debug options
      options.debug = false; // Set to true for debugging
      
      // Before send callback for filtering
      options.beforeSend = (event, hint) {
        // Filter out specific errors or add custom data
        if (event.exceptions?.any((e) => 
            e.type == 'NetworkException') ?? false) {
          // Don't send network exceptions
          return null;
        }
        return event;
      };
    },
    appRunner: () => runApp(const MyApp()),
  );
}
```

### Performance Monitoring

#### Automatic Transaction Tracking

Sentry automatically tracks:

- **App Start**: Cold and warm start times
- **Navigation**: Route changes
- **HTTP Requests**: When using Sentry's HTTP client

#### Manual Transaction Tracking

```dart
import 'package:sentry_flutter/sentry_flutter.dart';

class UserService {
  Future<User> fetchUser(String userId) async {
    // Start a transaction
    final transaction = Sentry.startTransaction(
      'fetchUser',
      'http.client',
      bindToScope: true,
    );
    
    try {
      // Create a child span
      final span = transaction.startChild(
        'database.query',
        description: 'Query user from local database',
      );
      
      // Set span data
      span.setData('user.id', userId);
      span.setData('db.system', 'sqlite');
      
      final user = await _queryDatabase(userId);
      
      // Finish span
      await span.finish(status: const SpanStatus.ok());
      
      // Create another span for API call
      final apiSpan = transaction.startChild(
        'http.client',
        description: 'Fetch user from API',
      );
      
      apiSpan.setData('http.method', 'GET');
      apiSpan.setData('http.url', '/api/users/$userId');
      
      final apiUser = await _fetchFromApi(userId);
      
      await apiSpan.finish(status: const SpanStatus.ok());
      
      return apiUser;
    } catch (e, stackTrace) {
      // Record exception
      await Sentry.captureException(
        e,
        stackTrace: stackTrace,
      );
      
      // Mark transaction as error
      transaction.status = const SpanStatus.internalError();
      rethrow;
    } finally {
      // Always finish transaction
      await transaction.finish();
    }
  }
}
```

### HTTP Client Instrumentation

#### Using Dio with Sentry Interceptor

```dart
import 'package:dio/dio.dart';
import 'package:sentry_flutter/sentry_flutter.dart';

class ApiClient {
  late final Dio _dio;
  
  ApiClient({required String baseUrl}) {
    _dio = Dio(BaseOptions(
      baseUrl: baseUrl,
      connectTimeout: const Duration(seconds: 30),
      receiveTimeout: const Duration(seconds: 30),
    ));
    
    // Add Sentry interceptor for automatic tracing
    _dio.addSentry();
    
    // Add custom interceptor for trace propagation
    _dio.interceptors.add(TracePropagationInterceptor());
  }
  
  Future<Response> get(String path) => _dio.get(path);
  Future<Response> post(String path, dynamic data) => _dio.post(path, data: data);
}

/// Custom interceptor for W3C Trace Context propagation
class TracePropagationInterceptor extends Interceptor {
  @override
  void onRequest(RequestOptions options, RequestInterceptorHandler handler) {
    // Get current span/transaction
    final span = Sentry.getSpan();
    
    if (span != null) {
      // Add W3C Trace Context headers
      final traceId = span.context.traceId.toString();
      final spanId = span.context.spanId.toString();
      
      options.headers['traceparent'] = 
          '00-$traceId-$spanId-01';
      
      // Add tenant context if available
      final tenantId = TenantContext.current?.tenantId;
      if (tenantId != null) {
        options.headers['X-Tenant-ID'] = tenantId;
        
        // Add to baggage for propagation
        options.headers['baggage'] = 'tenant.id=$tenantId';
      }
    }
    
    super.onRequest(options, handler);
  }
}
```

### Error Tracking

#### Automatic Error Capture

Sentry automatically captures:

- Unhandled exceptions
- Flutter framework errors
- Platform-specific crashes

#### Manual Error Capture

```dart
import 'package:sentry_flutter/sentry_flutter.dart';

class OrderService {
  Future<void> createOrder(Order order) async {
    try {
      await _processOrder(order);
    } on ValidationException catch (e, stackTrace) {
      // Capture with context
      await Sentry.captureException(
        e,
        stackTrace: stackTrace,
        withScope: (scope) {
          scope.setTag('order.type', order.type);
          scope.setExtra('order.id', order.id);
          scope.setExtra('order.amount', order.amount);
          scope.level = SentryLevel.warning;
        },
      );
      rethrow;
    } catch (e, stackTrace) {
      // Capture unexpected errors
      await Sentry.captureException(
        e,
        stackTrace: stackTrace,
        withScope: (scope) {
          scope.setTag('operation', 'create_order');
          scope.level = SentryLevel.error;
        },
      );
      rethrow;
    }
  }
}
```

### Breadcrumbs

Add breadcrumbs for debugging context:

```dart
import 'package:sentry_flutter/sentry_flutter.dart';

class UserService {
  Future<void> updateProfile(String userId, UserProfile profile) async {
    // Add breadcrumb
    Sentry.addBreadcrumb(
      Breadcrumb(
        message: 'Updating user profile',
        category: 'user.action',
        level: SentryLevel.info,
        data: {
          'user.id': userId,
          'fields_updated': profile.updatedFields.length,
        },
      ),
    );
    
    try {
      await _updateProfile(userId, profile);
      
      Sentry.addBreadcrumb(
        Breadcrumb(
          message: 'Profile updated successfully',
          category: 'user.action',
          level: SentryLevel.info,
        ),
      );
    } catch (e) {
      Sentry.addBreadcrumb(
        Breadcrumb(
          message: 'Profile update failed',
          category: 'user.action',
          level: SentryLevel.error,
          data: {'error': e.toString()},
        ),
      );
      rethrow;
    }
  }
}
```

## Multi-Tenant Context

### Tenant Context Management

```dart
class TenantContext {
  static TenantContext? _current;
  
  final String tenantId;
  final String tenantName;
  final String tier;
  
  TenantContext({
    required this.tenantId,
    required this.tenantName,
    required this.tier,
  });
  
  static TenantContext? get current => _current;
  
  static void set(TenantContext context) {
    _current = context;
    
    // Set Sentry user context
    Sentry.configureScope((scope) {
      scope.setUser(SentryUser(
        id: context.tenantId,
        username: context.tenantName,
      ));
      
      // Add tenant tags
      scope.setTag('tenant.id', context.tenantId);
      scope.setTag('tenant.tier', context.tier);
      
      // Add to context
      scope.setContexts('tenant', {
        'id': context.tenantId,
        'name': context.tenantName,
        'tier': context.tier,
      });
    });
  }
  
  static void clear() {
    _current = null;
    Sentry.configureScope((scope) {
      scope.setUser(null);
      scope.removeTag('tenant.id');
      scope.removeTag('tenant.tier');
    });
  }
}
```

### Usage in App

```dart
class AuthService {
  Future<void> login(String email, String password) async {
    final user = await _authenticate(email, password);
    
    // Set tenant context after login
    TenantContext.set(TenantContext(
      tenantId: user.tenantId,
      tenantName: user.tenantName,
      tier: user.tier,
    ));
  }
  
  Future<void> logout() async {
    await _performLogout();
    
    // Clear tenant context
    TenantContext.clear();
  }
}
```

## Structured Logging

### Logger Setup

```dart
import 'package:logger/logger.dart';
import 'package:sentry_flutter/sentry_flutter.dart';

class AppLogger {
  static final Logger _logger = Logger(
    printer: PrettyPrinter(
      methodCount: 0,
      errorMethodCount: 5,
      lineLength: 80,
      colors: true,
      printEmojis: true,
    ),
  );
  
  static void info(String message, {Map<String, dynamic>? data}) {
    _logger.i(message);
    
    // Add breadcrumb to Sentry
    Sentry.addBreadcrumb(
      Breadcrumb(
        message: message,
        level: SentryLevel.info,
        data: data,
      ),
    );
  }
  
  static void warning(String message, {Map<String, dynamic>? data}) {
    _logger.w(message);
    
    Sentry.addBreadcrumb(
      Breadcrumb(
        message: message,
        level: SentryLevel.warning,
        data: data,
      ),
    );
  }
  
  static void error(
    String message, {
    Object? error,
    StackTrace? stackTrace,
    Map<String, dynamic>? data,
  }) {
    _logger.e(message, error: error, stackTrace: stackTrace);
    
    // Capture in Sentry
    if (error != null) {
      Sentry.captureException(
        error,
        stackTrace: stackTrace,
        withScope: (scope) {
          scope.setExtra('message', message);
          if (data != null) {
            data.forEach((key, value) {
              scope.setExtra(key, value);
            });
          }
        },
      );
    }
  }
}
```

### Usage

```dart
class UserService {
  Future<User> fetchUser(String userId) async {
    AppLogger.info(
      'Fetching user',
      data: {'user.id': userId},
    );
    
    try {
      final user = await _fetchUser(userId);
      
      AppLogger.info(
        'User fetched successfully',
        data: {
          'user.id': userId,
          'user.status': user.status,
        },
      );
      
      return user;
    } catch (e, stackTrace) {
      AppLogger.error(
        'Failed to fetch user',
        error: e,
        stackTrace: stackTrace,
        data: {'user.id': userId},
      );
      rethrow;
    }
  }
}
```

## Performance Monitoring Best Practices

### 1. Sample Appropriately

```dart
// Development
options.tracesSampleRate = 1.0; // 100%

// Production
options.tracesSampleRate = 0.1; // 10%
```

### 2. Use Meaningful Transaction Names

```dart
// ❌ Bad: Too generic
final transaction = Sentry.startTransaction('api_call', 'http');

// ✅ Good: Specific and descriptive
final transaction = Sentry.startTransaction(
  'GET /api/users/:id',
  'http.client',
);
```

### 3. Add Relevant Data to Spans

```dart
span.setData('user.id', userId);
span.setData('cache.hit', true);
span.setData('db.query.duration_ms', queryDuration);
```

### 4. Finish Spans Properly

```dart
// Always use try-finally to ensure spans are finished
final span = transaction.startChild('operation');
try {
  await performOperation();
  await span.finish(status: const SpanStatus.ok());
} catch (e) {
  await span.finish(status: const SpanStatus.internalError());
  rethrow;
}
```

## Offline Support

### Queue Events When Offline

Sentry automatically queues events when offline and sends them when connectivity is restored.

Configure caching:

```dart
SentryFlutter.init(
  (options) {
    options.dsn = 'YOUR_DSN';
    
    // Cache directory for offline events
    options.cacheDirPath = await getApplicationCacheDirectory();
    
    // Maximum cached events
    options.maxCacheItems = 30;
  },
);
```

## Testing

### Disable Sentry in Tests

```dart
void main() {
  setUpAll(() {
    // Disable Sentry in tests
    SentryFlutter.init(
      (options) {
        options.dsn = ''; // Empty DSN disables Sentry
      },
    );
  });
  
  test('user service test', () {
    // Your tests
  });
}
```

## Future: OpenTelemetry Dart SDK

When the official OpenTelemetry Dart SDK becomes available, migration will involve:

1. **Replace Sentry SDK** with OpenTelemetry SDK
2. **Configure OTLP Exporter** to send to OpenTelemetry Collector
3. **Keep Sentry** as a backend (Sentry supports OTLP ingestion)
4. **Update instrumentation** to use OpenTelemetry APIs

Example future setup:

```dart
// Future OpenTelemetry setup (not yet available)
import 'package:opentelemetry/opentelemetry.dart';

void main() async {
  // Initialize OpenTelemetry
  final provider = TracerProvider(
    resource: Resource([
      Attribute.string('service.name', 'flutter-app'),
      Attribute.string('service.version', '1.0.0'),
    ]),
    processors: [
      BatchSpanProcessor(
        OtlpSpanExporter(
          endpoint: 'https://otel-collector.example.com:4318',
        ),
      ),
    ],
  );
  
  OpenTelemetry.registerGlobal(provider);
  
  runApp(const MyApp());
}
```

## References

- [Sentry Flutter Documentation](https://docs.sentry.io/platforms/flutter/)
- [OpenTelemetry Dart SDK Proposal](https://github.com/open-telemetry/community/issues/2718)
- [W3C Trace Context Specification](https://www.w3.org/TR/trace-context/)
- [Sentry Performance Monitoring](https://docs.sentry.io/platforms/flutter/performance/)
