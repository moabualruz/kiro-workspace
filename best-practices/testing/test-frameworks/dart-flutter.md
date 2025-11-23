# Dart/Flutter Test Framework Guide

**⚠️ AI Agent Use Only**: This guide is designed for AI agents implementing test quarantine and filtering mechanisms.

## Overview

This guide documents how to implement test skipping, filtering, and quarantine mechanisms for Dart and Flutter projects using the built-in test framework.

## Test Skipping Mechanisms

### 1. Built-in Skip Functions

Dart/Flutter provides native skip functionality:

```dart
test('should do something', () {
  expect(true, isTrue);
}, skip: true);

test('should do something', () {
  expect(true, isTrue);
}, skip: 'Not implemented yet');
```

**Use Case**: Not recommended for quarantine system (requires file modifications)

### 2. Environment Variable Filtering (Recommended for Quarantine)

Skip tests based on environment variables without modifying test files:

```dart
// test/quarantine_helper.dart
import 'dart:io';
import 'package:yaml/yaml.dart';

Future<List<String>> loadQuarantineRegistry() async {
  final registryPath = '.kiro/test-quarantine-registry.yaml';
  final file = File(registryPath);
  
  if (!await file.exists()) {
    return [];
  }
  
  try {
    final content = await file.readAsString();
    final yaml = loadYaml(content) as Map;
    final tests = yaml['quarantined_tests'] as List? ?? [];
    return tests
        .map((t) => (t as Map)['test_location'] as String)
        .toList();
  } catch (e) {
    print('Failed to load quarantine registry: $e');
    return [];
  }
}

bool isTestQuarantined(String testName, List<String> quarantined) {
  return quarantined.any((q) => q.contains(testName));
}
```

**Use Case**: Recommended for quarantine system

### 3. Test Name Patterns

Filter tests by name pattern without modifying test files:

```bash
flutter test --name "user"
flutter test --exclude-name "slow"
flutter test test/user_service_test.dart
```

**Use Case**: Ad-hoc test filtering

## Differentiating Assertion Failures vs Structural Errors

### Assertion Failure

Test reaches assertions but condition fails:

```
Expected: <'John'>
  Actual: <'Jane'>
```

**Action**: Fix the code or test logic

### Structural Error

Test fails before reaching assertions:

```
Error: Could not find 'package:my_app/user_service.dart'
```

**Common Structural Errors**:
- Import/package errors
- Setup/teardown failures
- Fixture errors
- Timeouts before assertions
- Dependency injection errors

**Action**: Attempt fixes, then quarantine if persistent

## Test Filtering in Flutter

### Run Specific Tests

```bash
flutter test --name "user"
flutter test test/user_service_test.dart
flutter test --tags unit
flutter test --exclude-tags slow
```

### Run with Coverage

```bash
flutter test --coverage
lcov --remove coverage/lcov.info 'lib/generated/*' -o coverage/lcov_filtered.info
genhtml coverage/lcov_filtered.info -o coverage/html
```

## Dart/Flutter Configuration

### pubspec.yaml

```yaml
name: my_app
environment:
  sdk: '>=3.0.0 <4.0.0'
  flutter: '>=3.0.0'

dev_dependencies:
  flutter_test:
    sdk: flutter
  test: ^1.24.0
  mockito: ^5.4.0
  yaml: ^3.1.0
```

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: subosito/flutter-action@v2
        with:
          flutter-version: '3.13.0'
      
      - name: Get dependencies
        run: flutter pub get
      
      - name: Run tests (skip quarantined)
        run: flutter test
      
      - name: Run full test suite (include quarantined)
        if: github.ref == 'refs/heads/main'
        run: INCLUDE_QUARANTINED=1 flutter test
      
      - name: Generate coverage
        run: flutter test --coverage
      
      - name: Upload coverage
        uses: codecov/codecov-action@v3
        with:
          files: ./coverage/lcov.info
```

## Local Test Execution

```bash
flutter test
INCLUDE_QUARANTINED=1 flutter test
flutter test --coverage
flutter test test/user_service_test.dart
flutter test --verbose
flutter test --tags unit
flutter test --watch
```

## Test Organization Best Practices

### File Structure

```
lib/
├── src/
│   ├── user/
│   │   ├── user.dart
│   │   └── user_service.dart
│   └── order/
│       └── order_service.dart

test/
├── quarantine_helper.dart
├── user/
│   ├── user_service_test.dart
│   └── user_fixtures.dart
└── order/
    └── order_service_test.dart
```

### Test Fixtures

```dart
class UserFixtures {
  static User validUser() => User(
    id: '1',
    name: 'John Doe',
    email: 'john@example.com',
    age: 30,
  );
  
  static User invalidUser() => User(
    id: '2',
    name: '',
    email: 'invalid-email',
    age: -5,
  );
}
```

### Mocking

```dart
import 'package:mockito/mockito.dart';

class MockUserRepository extends Mock implements UserRepository {}

void main() {
  late MockUserRepository mockRepository;
  
  setUp(() {
    mockRepository = MockUserRepository();
  });
  
  test('should create user', () {
    final user = User(id: '1', name: 'John', email: 'john@example.com');
    when(mockRepository.save(user)).thenAnswer((_) async => user);
    
    expect(mockRepository.save(user), completes);
  });
}
```

## Handling Async Tests

### Futures

```dart
test('should fetch user', () async {
  final user = await fetchUser(1);
  expect(user.name, equals('John'));
});
```

### Timeout Handling

```dart
test('should handle timeout', () async {
  final future = Future.delayed(Duration(seconds: 10), () => 'done');
  
  expect(
    future.timeout(Duration(seconds: 5)),
    throwsA(isA<TimeoutException>()),
  );
}, timeout: Timeout(Duration(seconds: 15)));
```

## Debugging Test Failures

### Verbose Output

```bash
flutter test --verbose
```

### Debug Mode

```bash
flutter test --start-paused
```

### Logging

```dart
import 'package:flutter/foundation.dart';

void main() {
  test('should create user', () {
    debugPrint('Test starting');
    final user = createUser('john@example.com');
    debugPrint('User created: $user');
    expect(user, isNotNull);
  });
}
```

## Common Issues and Solutions

### Issue: Test Hangs

**Solution**:
```dart
test('should complete', () async {
  final result = await Future.wait([
    operation1(),
    operation2(),
  ]).timeout(Duration(seconds: 5));
  
  expect(result, isNotEmpty);
}, timeout: Timeout(Duration(seconds: 10)));
```

### Issue: Flaky Tests

**Solution**:
```dart
test('should update state', () async {
  updateState();
  await Future.delayed(Duration(milliseconds: 100));
  expect(getState(), equals('updated'));
});
```

### Issue: Test Pollution

**Solution**:
```dart
void main() {
  setUp(() {
    resetDatabase();
  });
  
  tearDown(() {
    cleanupResources();
  });
}
```

## Quick Reference

| Task | Command |
|------|---------|
| Run all tests | `flutter test` |
| Run specific test | `flutter test test/user_service_test.dart` |
| Run matching pattern | `flutter test --name "user"` |
| Run with coverage | `flutter test --coverage` |
| Run with tag | `flutter test --tags unit` |
| Exclude tag | `flutter test --exclude-tags slow` |
| Verbose output | `flutter test --verbose` |
| Watch mode | `flutter test --watch` |
