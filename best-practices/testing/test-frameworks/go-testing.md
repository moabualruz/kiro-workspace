# Go (testing) Test Framework Guide

**⚠️ AI Agent Use Only**: This guide is designed for AI agents implementing test quarantine and filtering mechanisms.

## Overview

This guide documents how to implement test skipping, filtering, and quarantine mechanisms for Go projects using the built-in testing package.

## Test Skipping Mechanisms

### 1. Built-in Skip Function

Go provides native skip functionality:

```go
func TestFeature(t *testing.T) {
    t.Skip("Not implemented yet")
    // Test logic here
}

func TestConditionalSkip(t *testing.T) {
    if os.Getenv("SKIP_SLOW_TESTS") != "" {
        t.Skip("Skipped in CI")
    }
    // Test logic here
}
```

**Use Case**: Not recommended for quarantine system (requires file modifications)

### 2. Environment Variable Filtering (Recommended for Quarantine)

Skip tests based on environment variables without modifying test files:

```go
// test_helper.go
package mypackage

import (
    "os"
    "path/filepath"
    "strings"
    "gopkg.in/yaml.v2"
    "io/ioutil"
)

type QuarantineRegistry struct {
    QuarantinedTests []struct {
        TestLocation string `yaml:"test_location"`
    } `yaml:"quarantined_tests"`
}

func LoadQuarantineRegistry() []string {
    registryPath := ".kiro/test-quarantine-registry.yaml"
    
    data, err := ioutil.ReadFile(registryPath)
    if err != nil {
        return []string{}
    }
    
    var registry QuarantineRegistry
    if err := yaml.Unmarshal(data, &registry); err != nil {
        return []string{}
    }
    
    var tests []string
    for _, t := range registry.QuarantinedTests {
        tests = append(tests, t.TestLocation)
    }
    return tests
}

func IsTestQuarantined(testName string) bool {
    quarantined := LoadQuarantineRegistry()
    for _, q := range quarantined {
        if strings.Contains(q, testName) {
            return true
        }
    }
    return false
}

// user_test.go
func TestUserCreation(t *testing.T) {
    if IsTestQuarantined("TestUserCreation") {
        t.Skip("Test is quarantined")
    }
    
    user := CreateUser("john@example.com")
    if user == nil {
        t.Fatal("Expected user, got nil")
    }
}
```

**Use Case**: Recommended for quarantine system

### 3. Test Name Patterns

Filter tests by name pattern without modifying test files:

```bash
go test -run TestUser
go test -run TestUser/Create
go test -run "^TestUser$"
```

**Use Case**: Ad-hoc test filtering

### 4. Build Tags

Organize tests with build tags:

```go
// +build integration

package mypackage

func TestWithExternalAPI(t *testing.T) {
    // Integration test
}

// Run with: go test -tags integration
```

**Use Case**: Test organization and categorization

## Differentiating Assertion Failures vs Structural Errors

### Assertion Failure

Test reaches assertions but condition fails:

```
--- FAIL: TestUserCreation (0.00s)
    user_test.go:15: Expected user name "John", got "Jane"
FAIL
```

**Action**: Fix the code or test logic

### Structural Error

Test fails before reaching assertions:

```
--- FAIL: TestUserCreation (0.00s)
    user_test.go:1: cannot find package "mypackage/user"
FAIL
```

**Common Structural Errors**:
- Import/package errors
- Setup/teardown failures
- Fixture errors
- Timeouts before assertions
- Dependency injection errors

**Action**: Attempt fixes, then quarantine if persistent

## Test Filtering in Go

### Run Specific Tests

```bash
go test -run TestUser
go test -run TestUser/Create
go test -run "^TestUser$"
go test ./...
go test ./services/...
```

### Run with Coverage

```bash
go test -cover
go test -cover -coverprofile=coverage.out
go tool cover -html=coverage.out
```

### Filter by Build Tags

```bash
go test -tags integration
go test -tags "integration,slow"
```

### Filter by Custom Environment

```bash
QUARANTINE_SKIP_TESTS="TestUserCreation,TestOrderProcessing" go test
INCLUDE_QUARANTINED=1 go test
```

## Go Configuration

### go.mod

```
module github.com/example/myapp

go 1.21

require (
    gopkg.in/yaml.v2 v2.4.0
)
```

### Makefile

```makefile
.PHONY: test test-all test-coverage

test:
	go test ./...

test-all:
	INCLUDE_QUARANTINED=1 go test ./...

test-coverage:
	go test -cover -coverprofile=coverage.out ./...
	go tool cover -html=coverage.out -o coverage.html

test-verbose:
	go test -v ./...

test-race:
	go test -race ./...
```

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        go-version: ['1.20', '1.21']
    
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions/setup-go@v4
        with:
          go-version: ${{ matrix.go-version }}
      
      - name: Run tests (skip quarantined)
        run: go test ./...
      
      - name: Run full test suite (include quarantined)
        if: github.ref == 'refs/heads/main'
        run: INCLUDE_QUARANTINED=1 go test ./...
      
      - name: Generate coverage
        run: |
          go test -cover -coverprofile=coverage.out ./...
          go tool cover -html=coverage.out -o coverage.html
      
      - name: Upload coverage
        uses: codecov/codecov-action@v3
        with:
          files: ./coverage.out
```

## Local Test Execution

```bash
go test ./...
INCLUDE_QUARANTINED=1 go test ./...
go test -cover ./...
go test -v ./...
go test -run TestUser ./...
go test -race ./...
```

## Test Organization Best Practices

### File Structure

```
project/
├── user/
│   ├── user.go
│   ├── user_test.go
│   ├── service.go
│   └── service_test.go
├── order/
│   ├── order.go
│   └── order_test.go
├── testhelper/
│   ├── fixtures.go
│   └── mocks.go
└── go.mod
```

### Test Fixtures

```go
// testhelper/fixtures.go
package testhelper

type UserFixtures struct {
    ValidUser   map[string]interface{}
    InvalidUser map[string]interface{}
}

func NewUserFixtures() *UserFixtures {
    return &UserFixtures{
        ValidUser: map[string]interface{}{
            "name":  "John Doe",
            "email": "john@example.com",
            "age":   30,
        },
        InvalidUser: map[string]interface{}{
            "name":  "",
            "email": "invalid-email",
            "age":   -5,
        },
    }
}

// user_test.go
func TestCreateUserWithValidData(t *testing.T) {
    fixtures := testhelper.NewUserFixtures()
    user := CreateUser(fixtures.ValidUser)
    if user.Name != "John Doe" {
        t.Fatalf("Expected name 'John Doe', got '%s'", user.Name)
    }
}
```

### Mocking

```go
// testhelper/mocks.go
package testhelper

type MockUserRepository struct {
    SaveFunc func(user *User) error
}

func (m *MockUserRepository) Save(user *User) error {
    if m.SaveFunc != nil {
        return m.SaveFunc(user)
    }
    return nil
}

// user_test.go
func TestCreateUser(t *testing.T) {
    mock := &testhelper.MockUserRepository{
        SaveFunc: func(user *User) error {
            return nil
        },
    }
    
    user := &User{Name: "John", Email: "john@example.com"}
    if err := mock.Save(user); err != nil {
        t.Fatalf("Expected no error, got %v", err)
    }
}
```

## Handling Concurrent Tests

### Parallel Execution

```go
func TestConcurrent(t *testing.T) {
    t.Parallel()
    // Test logic here
}

// Run with: go test -parallel 4
```

### Race Detection

```bash
go test -race ./...
```

## Debugging Test Failures

### Verbose Output

```bash
go test -v ./...
go test -v -run TestUser ./...
```

### Debug Mode

```bash
go test -run TestUser -v -count=1
```

### Logging

```go
func TestWithLogging(t *testing.T) {
    t.Log("Test starting")
    result := operation()
    t.Logf("Result: %v", result)
    if result == nil {
        t.Fatal("Expected result, got nil")
    }
}

// Run with: go test -v
```

## Common Issues and Solutions

### Issue: Test Hangs

**Solution**:
```go
func TestWithTimeout(t *testing.T) {
    done := make(chan bool, 1)
    go func() {
        // Test logic
        done <- true
    }()
    
    select {
    case <-done:
        // Test completed
    case <-time.After(5 * time.Second):
        t.Fatal("Test timed out")
    }
}
```

### Issue: Flaky Tests

**Solution**:
```go
func TestFlaky(t *testing.T) {
    operation()
    time.Sleep(100 * time.Millisecond)
    if getState() != "updated" {
        t.Fatal("Expected state 'updated'")
    }
}
```

### Issue: Test Pollution

**Solution**:
```go
func TestIsolated(t *testing.T) {
    // Setup
    setupDatabase()
    defer cleanupDatabase()
    
    // Test logic
}
```

## Quick Reference

| Task | Command |
|------|---------|
| Run all tests | `go test ./...` |
| Run specific test | `go test -run TestUser ./...` |
| Run with coverage | `go test -cover ./...` |
| Run with race detector | `go test -race ./...` |
| Verbose output | `go test -v ./...` |
| Run in parallel | `go test -parallel 4 ./...` |
| Run with timeout | `go test -timeout 30s ./...` |
| Generate coverage HTML | `go tool cover -html=coverage.out` |
