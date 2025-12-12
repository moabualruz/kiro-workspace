# Architecture

This document describes the architecture of the Flutter monorepo.

## Overview

The monorepo follows a **modular architecture** with clear separation of concerns:

- **Core Packages**: Shared infrastructure (API, auth, storage, UI)
- **Feature Packages**: Business features (dashboard, profile, settings)
- **Overlay Packages**: Domain-specific features (healthcare, education, ecommerce)
- **Apps**: Platform-specific applications (mobile, web, admin)

## Architecture Principles

### 1. Separation of Concerns

Each package has a single, well-defined responsibility:

- `api_client`: HTTP communication
- `auth`: Authentication and authorization
- `storage`: Local data persistence
- `ui_kit`: UI components and theming
- `models`: Shared data models

### 2. Dependency Direction

Dependencies flow in one direction:

```
Apps → Feature Packages → Core Packages
```

- Apps depend on feature and core packages
- Feature packages depend on core packages
- Core packages are independent (except for models)

### 3. Offline-First

The architecture supports offline-first applications:

1. **Local Storage**: All data is stored locally using drift (SQLite)
2. **Sync Queue**: Operations are queued when offline
3. **Background Sync**: Queue is processed when connectivity is restored
4. **Conflict Resolution**: Last-write-wins strategy (customizable)

### 4. Multi-Tenancy

The architecture supports multi-tenant applications:

- **Tenant Context**: Tenant ID is propagated through all layers
- **Tenant Isolation**: Data is isolated by tenant in storage
- **Tenant Headers**: API requests include tenant ID header

### 5. White-Label Theming

The architecture supports runtime theming:

- **Brand Configuration**: Theme is loaded from API or local storage
- **Material 3**: Uses Material 3 design system
- **Design Tokens**: Consistent spacing, sizing, and elevation

## Package Architecture

### Core Packages

#### api_client

```
api_client/
├── lib/
│   ├── src/
│   │   ├── rest/
│   │   │   └── rest_client.dart
│   │   ├── graphql/
│   │   │   └── graphql_client.dart
│   │   ├── interceptors/
│   │   │   ├── auth_interceptor.dart
│   │   │   ├── tenant_interceptor.dart
│   │   │   └── logging_interceptor.dart
│   │   └── models/
│   │       ├── api_response.dart
│   │       └── api_error.dart
│   └── api_client.dart
└── pubspec.yaml
```

**Responsibilities**:

- HTTP communication (REST & GraphQL)
- Request/response interceptors
- Error handling
- Authentication headers
- Tenant headers

#### auth

```
auth/
├── lib/
│   ├── src/
│   │   ├── auth_service.dart
│   │   ├── token_storage.dart
│   │   ├── pkce_generator.dart
│   │   └── models/
│   │       ├── auth_tokens.dart
│   │       └── user_info.dart
│   └── auth.dart
└── pubspec.yaml
```

**Responsibilities**:

- OAuth2 PKCE authentication
- Token management (access & refresh)
- Secure token storage
- User information extraction

#### storage

```
storage/
├── lib/
│   ├── src/
│   │   ├── database.dart
│   │   ├── sync_queue.dart
│   │   └── models/
│   │       └── sync_operation.dart
│   └── storage.dart
└── pubspec.yaml
```

**Responsibilities**:

- Local data persistence (SQLite with drift)
- Sync queue management
- Offline-first support
- Database migrations

#### ui_kit

```
ui_kit/
├── lib/
│   ├── src/
│   │   ├── theme/
│   │   │   ├── app_theme.dart
│   │   │   ├── brand_config.dart
│   │   │   └── design_tokens.dart
│   │   └── widgets/
│   │       ├── buttons/
│   │       ├── cards/
│   │       └── inputs/
│   └── ui_kit.dart
└── pubspec.yaml
```

**Responsibilities**:

- Material 3 theming
- Design tokens
- Reusable UI components
- White-label branding

#### models

```
models/
├── lib/
│   ├── src/
│   │   ├── user.dart
│   │   └── tenant.dart
│   └── models.dart
└── pubspec.yaml
```

**Responsibilities**:

- Shared data models
- JSON serialization
- Type definitions

### Feature Packages

Feature packages contain business logic for specific features:

```
feature_package/
├── lib/
│   ├── src/
│   │   ├── models/
│   │   ├── providers/
│   │   ├── repositories/
│   │   ├── services/
│   │   └── widgets/
│   └── feature_package.dart
└── pubspec.yaml
```

**Example**: Dashboard feature

```
dashboard/
├── lib/
│   ├── src/
│   │   ├── models/
│   │   │   └── dashboard_data.dart
│   │   ├── providers/
│   │   │   └── dashboard_provider.dart
│   │   ├── repositories/
│   │   │   └── dashboard_repository.dart
│   │   └── widgets/
│   │       ├── dashboard_screen.dart
│   │       └── dashboard_card.dart
│   └── dashboard.dart
└── pubspec.yaml
```

### Apps

Apps are platform-specific entry points:

```
mobile_app/
├── lib/
│   ├── main.dart
│   ├── app.dart
│   └── l10n/
│       ├── app_en.arb
│       └── app_es.arb
├── android/
├── ios/
├── web/
├── windows/
├── macos/
├── linux/
└── pubspec.yaml
```

## Data Flow

### 1. API Request Flow

```
Widget → Provider → Repository → API Client → Server
```

1. **Widget**: Triggers action (e.g., button press)
2. **Provider**: Manages state and business logic
3. **Repository**: Abstracts data source (API or local)
4. **API Client**: Makes HTTP request
5. **Server**: Processes request and returns response

### 2. Offline-First Flow

```
Widget → Provider → Repository → Local Storage → Sync Queue
                                              ↓
                                         Background Sync
                                              ↓
                                          API Client → Server
```

1. **Widget**: Triggers action
2. **Provider**: Manages state
3. **Repository**: Saves to local storage
4. **Sync Queue**: Queues operation for sync
5. **Background Sync**: Processes queue when online
6. **API Client**: Syncs with server

### 3. Authentication Flow

```
Login Screen → Auth Service → OAuth2 Server
                    ↓
              Token Storage
                    ↓
              API Client (with auth header)
```

1. **Login Screen**: User enters credentials
2. **Auth Service**: Initiates OAuth2 PKCE flow
3. **OAuth2 Server**: Returns tokens
4. **Token Storage**: Securely stores tokens
5. **API Client**: Uses tokens for authenticated requests

## State Management

### Riverpod Architecture

```
Widget → Provider → Repository → Data Source
```

**Provider Types**:

- **StateProvider**: Simple state (e.g., counter)
- **FutureProvider**: Async data (e.g., API call)
- **StreamProvider**: Real-time data (e.g., WebSocket)
- **StateNotifierProvider**: Complex state (e.g., form)

**Example**:

```dart
// Provider
final userProvider = FutureProvider<User>((ref) async {
  final authService = ref.watch(authServiceProvider);
  return await authService.getCurrentUser();
});

// Widget
class UserProfile extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final userAsync = ref.watch(userProvider);
    
    return userAsync.when(
      data: (user) => Text(user.name),
      loading: () => CircularProgressIndicator(),
      error: (err, stack) => Text('Error: $err'),
    );
  }
}
```

## Testing Strategy

### Unit Tests

Test individual functions and classes:

```dart
test('PKCEGenerator generates valid code verifier', () {
  final pkce = PKCEGenerator.generate();
  
  expect(pkce.codeVerifier, isNotEmpty);
  expect(pkce.codeChallenge, isNotEmpty);
});
```

### Widget Tests

Test UI components:

```dart
testWidgets('PrimaryButton displays label', (tester) async {
  await tester.pumpWidget(
    MaterialApp(
      home: PrimaryButton(label: 'Click Me', onPressed: () {}),
    ),
  );
  
  expect(find.text('Click Me'), findsOneWidget);
});
```

### Integration Tests

Test complete user flows:

```dart
testWidgets('Login flow', (tester) async {
  app.main();
  await tester.pumpAndSettle();
  
  // Enter credentials
  await tester.enterText(find.byKey(Key('email')), 'user@example.com');
  await tester.enterText(find.byKey(Key('password')), 'password');
  
  // Tap login
  await tester.tap(find.byKey(Key('login')));
  await tester.pumpAndSettle();
  
  // Verify navigation
  expect(find.text('Home'), findsOneWidget);
});
```

## Build and Deployment

### Development

```bash
# Run mobile app
cd apps/mobile_app
flutter run

# Run web app
cd apps/web_app
flutter run -d chrome
```

### Production

```bash
# Build mobile app
melos run build:mobile

# Build web app
melos run build:web

# Build desktop apps
melos run build:windows
melos run build:macos
melos run build:linux
```

## Performance Considerations

### 1. Code Splitting

- Use lazy loading for feature packages
- Load only required packages per app

### 2. Caching

- Cache API responses locally
- Use drift for efficient local queries
- Implement cache invalidation strategies

### 3. Image Optimization

- Use cached_network_image for remote images
- Compress images before upload
- Use appropriate image formats (WebP)

### 4. Bundle Size

- Use tree shaking to remove unused code
- Analyze bundle size with `flutter build --analyze-size`
- Split large packages into smaller ones

## Security Considerations

### 1. Authentication

- Use OAuth2 PKCE for public clients
- Store tokens securely with flutter_secure_storage
- Implement token refresh logic
- Clear tokens on logout

### 2. API Security

- Use HTTPS for all API requests
- Validate SSL certificates
- Implement request signing for sensitive operations
- Use tenant headers for multi-tenancy

### 3. Local Storage

- Encrypt sensitive data in local storage
- Use secure storage for tokens and keys
- Implement data retention policies
- Clear data on logout

### 4. Code Obfuscation

- Enable code obfuscation in release builds
- Use ProGuard/R8 for Android
- Use bitcode for iOS

## Monitoring and Observability

### 1. Error Tracking

- Integrate Sentry for error tracking
- Capture exceptions with context
- Track user actions leading to errors

### 2. Performance Monitoring

- Track app startup time
- Monitor API response times
- Track frame rendering performance

### 3. Analytics

- Track user flows
- Monitor feature usage
- Track conversion funnels

## Future Enhancements

### 1. OpenTelemetry

- Add distributed tracing
- Implement custom spans
- Correlate traces across services

### 2. Feature Flags

- Implement feature flag system
- Enable A/B testing
- Gradual feature rollout

### 3. Push Notifications

- Add Firebase Cloud Messaging
- Implement notification handling
- Support deep linking

### 4. Real-Time Communication

- Add WebSocket support
- Implement real-time updates
- Support chat functionality
