# Contributing to Flutter Monorepo

Thank you for your interest in contributing! This document provides guidelines for contributing to the Flutter monorepo.

## Getting Started

1. **Fork the repository**
2. **Clone your fork**:

   ```bash
   git clone https://github.com/your-username/flutter-monorepo.git
   cd flutter-monorepo
   ```

3. **Install dependencies**:

   ```bash
   melos bootstrap
   ```

## Development Workflow

### 1. Create a Feature Branch

```bash
git checkout -b feature/your-feature-name
```

Branch naming conventions:

- `feature/` - New features
- `fix/` - Bug fixes
- `docs/` - Documentation updates
- `refactor/` - Code refactoring
- `test/` - Test additions or updates

### 2. Make Your Changes

Follow the coding standards and best practices outlined below.

### 3. Run Tests

```bash
# Run all tests
melos test

# Run tests for specific package
cd packages/core/api_client
flutter test
```

### 4. Format and Analyze

```bash
# Format code
melos format

# Analyze code
melos analyze
```

### 5. Commit Your Changes

Follow conventional commit format:

```
type(scope): subject

body

footer
```

**Types**:

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Test additions or updates
- `chore`: Build process or auxiliary tool changes

**Examples**:

```
feat(api_client): add retry logic for failed requests

Add exponential backoff retry logic for network failures.
Retries up to 3 times with increasing delays.

Closes #123
```

```
fix(auth): handle token refresh race condition

Prevent multiple simultaneous token refresh requests
by using a mutex lock.

Fixes #456
```

### 6. Push and Create Pull Request

```bash
git push origin feature/your-feature-name
```

Then create a pull request on GitHub.

## Coding Standards

### Dart/Flutter Style

Follow the [Dart Style Guide](https://dart.dev/guides/language/effective-dart/style) and [Flutter Style Guide](https://github.com/flutter/flutter/wiki/Style-guide-for-Flutter-repo).

Key points:

- Use `lowerCamelCase` for variables, functions, and parameters
- Use `UpperCamelCase` for classes and types
- Use `lowercase_with_underscores` for file names
- Use `const` constructors where possible
- Prefer `final` over `var` for immutable variables
- Use trailing commas for better formatting

### Code Organization

#### Package Structure

```
package_name/
├── lib/
│   ├── src/           # Private implementation
│   │   ├── models/
│   │   ├── services/
│   │   └── widgets/
│   └── package_name.dart  # Public API
├── test/              # Tests mirror lib/ structure
└── pubspec.yaml
```

#### File Organization

```dart
// 1. Imports (grouped and sorted)
import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'package:third_party/third_party.dart';

import 'package:my_package/my_package.dart';

import 'relative_import.dart';

// 2. Part directives
part 'my_file.g.dart';

// 3. Class definition
class MyClass {
  // 3.1 Static constants
  static const String myConstant = 'value';
  
  // 3.2 Instance fields
  final String myField;
  
  // 3.3 Constructor
  const MyClass({required this.myField});
  
  // 3.4 Named constructors
  factory MyClass.fromJson(Map<String, dynamic> json) {
    return MyClass(myField: json['myField']);
  }
  
  // 3.5 Methods
  void myMethod() {
    // Implementation
  }
  
  // 3.6 Overrides
  @override
  String toString() => 'MyClass(myField: $myField)';
}
```

### Documentation

#### Public API Documentation

All public APIs must be documented:

```dart
/// A service for managing user authentication.
///
/// This service handles OAuth2 PKCE authentication flow,
/// token management, and user information retrieval.
///
/// Example:
/// ```dart
/// final authService = AuthService(
///   authorizationEndpoint: 'https://auth.example.com/authorize',
///   tokenEndpoint: 'https://auth.example.com/token',
///   clientId: 'my-client-id',
///   redirectUrl: 'myapp://callback',
///   scopes: ['openid', 'profile', 'email'],
///   tokenStorage: tokenStorage,
///   logger: logger,
/// );
///
/// final isAuthenticated = await authService.isAuthenticated();
/// ```
class AuthService {
  // ...
}
```

#### Method Documentation

```dart
/// Refreshes the access token using the refresh token.
///
/// Returns the new [AuthTokens] with updated access token.
/// Throws an [Exception] if no refresh token is available.
///
/// Example:
/// ```dart
/// try {
///   final newTokens = await authService.refreshToken();
///   print('New access token: ${newTokens.accessToken}');
/// } catch (e) {
///   print('Failed to refresh token: $e');
/// }
/// ```
Future<AuthTokens> refreshToken() async {
  // Implementation
}
```

### Testing

#### Test Structure

```dart
void main() {
  group('AuthService', () {
    late AuthService authService;
    late MockTokenStorage mockTokenStorage;
    
    setUp(() {
      mockTokenStorage = MockTokenStorage();
      authService = AuthService(
        // ...
        tokenStorage: mockTokenStorage,
      );
    });
    
    tearDown(() {
      // Cleanup
    });
    
    group('isAuthenticated', () {
      test('returns true when valid token exists', () async {
        // Arrange
        when(mockTokenStorage.getTokens()).thenAnswer(
          (_) async => AuthTokens(accessToken: 'valid-token'),
        );
        
        // Act
        final result = await authService.isAuthenticated();
        
        // Assert
        expect(result, isTrue);
      });
      
      test('returns false when no token exists', () async {
        // Arrange
        when(mockTokenStorage.getTokens()).thenAnswer((_) async => null);
        
        // Act
        final result = await authService.isAuthenticated();
        
        // Assert
        expect(result, isFalse);
      });
    });
  });
}
```

#### Test Coverage

- Aim for at least 80% code coverage
- Test happy paths and error cases
- Test edge cases and boundary conditions
- Use mocks for external dependencies

### Error Handling

#### Use Specific Exceptions

```dart
// Bad
throw Exception('Something went wrong');

// Good
throw AuthenticationException('Invalid credentials');
```

#### Provide Context

```dart
try {
  await apiClient.post('/api/users', data: userData);
} catch (e) {
  logger.e('Failed to create user', error: e);
  throw UserCreationException('Failed to create user: $e');
}
```

#### Handle Errors Gracefully

```dart
// In widgets
Widget build(BuildContext context) {
  final userAsync = ref.watch(userProvider);
  
  return userAsync.when(
    data: (user) => UserProfile(user: user),
    loading: () => CircularProgressIndicator(),
    error: (error, stack) => ErrorWidget(
      message: 'Failed to load user',
      onRetry: () => ref.refresh(userProvider),
    ),
  );
}
```

## Pull Request Guidelines

### PR Title

Use conventional commit format:

```
feat(api_client): add retry logic for failed requests
```

### PR Description

Include:

1. **What**: What changes were made
2. **Why**: Why these changes were necessary
3. **How**: How the changes were implemented
4. **Testing**: How the changes were tested
5. **Screenshots**: For UI changes (if applicable)

**Template**:

```markdown
## What

Add retry logic for failed API requests with exponential backoff.

## Why

Network requests can fail due to temporary issues. Retrying with
exponential backoff improves reliability.

## How

- Added `RetryInterceptor` to Dio client
- Implemented exponential backoff (1s, 2s, 4s)
- Maximum 3 retry attempts
- Only retries on network errors (not 4xx/5xx)

## Testing

- Added unit tests for `RetryInterceptor`
- Tested with simulated network failures
- Verified exponential backoff timing

## Checklist

- [x] Tests added/updated
- [x] Documentation updated
- [x] Code formatted (`melos format`)
- [x] Code analyzed (`melos analyze`)
- [x] All tests pass (`melos test`)
```

### PR Review Process

1. **Automated Checks**: CI must pass
2. **Code Review**: At least one approval required
3. **Testing**: Reviewer should test changes locally
4. **Merge**: Squash and merge to main branch

## Adding a New Package

### 1. Create Package Structure

```bash
# Core package
mkdir -p packages/core/my_package/lib/src
mkdir -p packages/core/my_package/test

# Feature package
mkdir -p packages/features/my_feature/lib/src
mkdir -p packages/features/my_feature/test
```

### 2. Create pubspec.yaml

```yaml
name: my_package
description: Description of my package
version: 1.0.0
publish_to: none

environment:
  sdk: '>=3.5.0 <4.0.0'
  flutter: '>=3.24.0'

dependencies:
  flutter:
    sdk: flutter

dev_dependencies:
  flutter_test:
    sdk: flutter
```

### 3. Create Library File

```dart
// lib/my_package.dart
library my_package;

export 'src/my_class.dart';
```

### 4. Bootstrap

```bash
melos bootstrap
```

### 5. Update Documentation

- Add package to README.md
- Document package purpose and usage
- Add examples

## Adding a New App

### 1. Create App

```bash
cd apps
flutter create my_app
```

### 2. Add Dependencies

```yaml
# apps/my_app/pubspec.yaml
dependencies:
  flutter:
    sdk: flutter
  
  # Core packages
  api_client:
    path: ../../packages/core/api_client
  auth:
    path: ../../packages/core/auth
  ui_kit:
    path: ../../packages/core/ui_kit
```

### 3. Bootstrap

```bash
melos bootstrap
```

## Release Process

### 1. Version Bump

```bash
melos version
```

### 2. Update Changelog

```bash
melos version --changelog
```

### 3. Create Release

```bash
git tag v1.0.0
git push origin v1.0.0
```

### 4. Build and Deploy

```bash
# Mobile
melos run build:mobile

# Web
melos run build:web
```

## Questions?

If you have questions, please:

1. Check existing documentation
2. Search existing issues
3. Create a new issue with the `question` label

## Code of Conduct

Be respectful and inclusive. We welcome contributions from everyone.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
