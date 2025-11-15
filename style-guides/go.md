# Go Style Guide

## Overview

This style guide provides comprehensive coding standards for Go development, covering backend services (Gin, Echo, Fiber) and general Go best practices. It follows Effective Go, the official Go style guide, and incorporates modern patterns for 2024-2025.

## Philosophy

- **Simplicity**: Write clear, straightforward code
- **Readability**: Code is read more often than written
- **Composition**: Favor composition over inheritance
- **Concurrency**: Use goroutines and channels for concurrent operations
- **Explicit Error Handling**: Handle errors explicitly, don't ignore them

## Naming Conventions

### General Rules

- Use **MixedCaps** or **mixedCaps** (camelCase) rather than underscores
- **Exported** names start with uppercase letter
- **Unexported** names start with lowercase letter
- Acronyms should be all caps (HTTP, URL, ID)
- Use short, concise names for local variables
- Use descriptive names for package-level declarations

### Packages

```go
// ✅ Good - short, lowercase, no underscores
package user
package httputil
package stringutil

// ❌ Bad
package User
package http_util
package string_util
```

### Types and Interfaces

```go
// ✅ Good
type UserRepository struct {
    db *sql.DB
}

type TaskService interface {
    Process(ctx context.Context) error
}

type HTTPClient struct {
    client *http.Client
}

// ❌ Bad
type user_repository struct {
}

type taskService interface {
}

type HttpClient struct {
}
```

### Functions and Methods

```go
// ✅ Good
func CalculateTotalPrice(items []Item) Money {
    // implementation
}

func (r *UserRepository) FindByID(ctx context.Context, id UserID) (*User, error) {
    // implementation
}

// ❌ Bad
func calculate_total_price(items []Item) Money {
}

func (r *UserRepository) findById(ctx context.Context, id UserID) (*User, error) {
}
```

### Variables and Constants

```go
// ✅ Good
var userName string
var isProcessing bool
const MaxRetryAttempts = 3
const defaultTimeout = 30 * time.Second

// Short names for local scope
for i, item := range items {
    // i and item are clear in context
}

// ❌ Bad
var user_name string
var UserName string // unexported should be lowercase
const max_retry_attempts = 3
```

### Getters and Setters

```go
// ✅ Good - no Get prefix for getters
type User struct {
    name string
    age  int
}

func (u *User) Name() string {
    return u.name
}

func (u *User) SetName(name string) {
    u.name = name
}

// ❌ Bad - don't use Get prefix
func (u *User) GetName() string {
    return u.name
}
```

## Code Organization

### File Structure

```go
// domain/entities/task.go

package entities

import (
    "time"

    "github.com/google/uuid"

    "myapp/domain/valueobjects"
)

// Task represents a task in the system.
type Task struct {
    ID        valueobjects.TaskID
    Title     string
    Status    valueobjects.TaskStatus
    CreatedAt time.Time
}

// NewTask creates a new task.
func NewTask(title string) *Task {
    return &Task{
        ID:        valueobjects.NewTaskID(),
        Title:     title,
        Status:    valueobjects.TaskStatusPending,
        CreatedAt: time.Now(),
    }
}

// UpdateTitle updates the task title.
func (t *Task) UpdateTitle(title string) {
    t.Title = title
}
```

### Package Organization

```go
// Project structure
myapp/
├── cmd/
│   └── server/
│       └── main.go
├── internal/
│   ├── domain/
│   │   ├── entities/
│   │   ├── repositories/
│   │   └── valueobjects/
│   ├── application/
│   │   ├── usecases/
│   │   └── commands/
│   ├── infrastructure/
│   │   ├── persistence/
│   │   └── http/
│   └── interfaces/
│       └── api/
├── pkg/
│   └── shared/
└── go.mod
```

### Import Organization

Group imports in this order:
1. Standard library
2. External packages
3. Internal packages

```go
// ✅ Good
import (
    "context"
    "fmt"
    "time"

    "github.com/gin-gonic/gin"
    "github.com/google/uuid"

    "myapp/domain/entities"
    "myapp/domain/repositories"
)

// ❌ Bad - mixed order
import (
    "myapp/domain/entities"
    "fmt"
    "github.com/gin-gonic/gin"
    "time"
)
```

## Formatting

### gofmt

Always use `gofmt` (or `goimports`) to format code:

```bash
# Format all files
gofmt -w .

# Or use goimports (also organizes imports)
goimports -w .
```

### Indentation

- Use **tabs** for indentation (gofmt default)
- Use **spaces** for alignment

### Line Length

- No hard limit, but aim for readability
- Break long lines at logical points
- Typical soft limit: 80-120 characters

### Braces

```go
// ✅ Good - opening brace on same line
func processTask(task *Task) error {
    if task.IsValid() {
        return saveTask(task)
    }
    return nil
}

// ❌ Bad - opening brace on new line (not Go style)
func processTask(task *Task) error
{
    // implementation
}
```

## Error Handling

### Return Errors

```go
// ✅ Good - return errors explicitly
func FindUser(ctx context.Context, id UserID) (*User, error) {
    user, err := repository.FindByID(ctx, id)
    if err != nil {
        return nil, fmt.Errorf("find user: %w", err)
    }
    return user, nil
}

// ❌ Bad - ignoring errors
func FindUser(ctx context.Context, id UserID) *User {
    user, _ := repository.FindByID(ctx, id)
    return user
}
```

### Error Wrapping

```go
// ✅ Good - wrap errors with context
func CreateUser(ctx context.Context, req CreateUserRequest) (*User, error) {
    if err := validateEmail(req.Email); err != nil {
        return nil, fmt.Errorf("validate email: %w", err)
    }

    user := NewUser(req.Email, req.Name)
    if err := repository.Save(ctx, user); err != nil {
        return nil, fmt.Errorf("save user: %w", err)
    }

    return user, nil
}

// Check for specific errors
if errors.Is(err, ErrUserNotFound) {
    // handle not found
}

// Check error type
var validationErr *ValidationError
if errors.As(err, &validationErr) {
    // handle validation error
}
```

### Custom Errors

```go
// ✅ Good - custom error types
type UserNotFoundError struct {
    ID UserID
}

func (e *UserNotFoundError) Error() string {
    return fmt.Sprintf("user not found: %s", e.ID)
}

// Sentinel errors
var (
    ErrUserNotFound     = errors.New("user not found")
    ErrInvalidEmail     = errors.New("invalid email")
    ErrDuplicateEmail   = errors.New("duplicate email")
)

// Usage
func GetUser(ctx context.Context, id UserID) (*User, error) {
    user, err := repository.FindByID(ctx, id)
    if err != nil {
        return nil, err
    }
    if user == nil {
        return nil, &UserNotFoundError{ID: id}
    }
    return user, nil
}
```

### Panic and Recover

```go
// ✅ Good - use panic only for truly exceptional cases
func MustLoadConfig(path string) *Config {
    config, err := LoadConfig(path)
    if err != nil {
        panic(fmt.Sprintf("failed to load config: %v", err))
    }
    return config
}

// ✅ Good - recover from panics in goroutines
func processInBackground(task *Task) {
    go func() {
        defer func() {
            if r := recover(); r != nil {
                log.Printf("panic in background task: %v", r)
            }
        }()
        process(task)
    }()
}

// ❌ Bad - using panic for normal error handling
func FindUser(id UserID) *User {
    user, err := repository.FindByID(id)
    if err != nil {
        panic(err) // Don't do this
    }
    return user
}
```

## Concurrency

### Goroutines

```go
// ✅ Good - spawn goroutines for concurrent work
func FetchUserData(ctx context.Context, userID UserID) (*UserData, error) {
    var (
        profile     *Profile
        settings    *Settings
        preferences *Preferences
        wg          sync.WaitGroup
        mu          sync.Mutex
        errs        []error
    )

    wg.Add(3)

    go func() {
        defer wg.Done()
        p, err := fetchProfile(ctx, userID)
        mu.Lock()
        defer mu.Unlock()
        if err != nil {
            errs = append(errs, err)
            return
        }
        profile = p
    }()

    go func() {
        defer wg.Done()
        s, err := fetchSettings(ctx, userID)
        mu.Lock()
        defer mu.Unlock()
        if err != nil {
            errs = append(errs, err)
            return
        }
        settings = s
    }()

    go func() {
        defer wg.Done()
        p, err := fetchPreferences(ctx, userID)
        mu.Lock()
        defer mu.Unlock()
        if err != nil {
            errs = append(errs, err)
            return
        }
        preferences = p
    }()

    wg.Wait()

    if len(errs) > 0 {
        return nil, fmt.Errorf("fetch user data: %v", errs)
    }

    return &UserData{
        Profile:     profile,
        Settings:    settings,
        Preferences: preferences,
    }, nil
}
```

### Channels

```go
// ✅ Good - use channels for communication
func ProcessTasks(ctx context.Context, tasks []Task) error {
    results := make(chan error, len(tasks))

    for _, task := range tasks {
        task := task // capture loop variable
        go func() {
            results <- processTask(ctx, &task)
        }()
    }

    for range tasks {
        if err := <-results; err != nil {
            return err
        }
    }

    return nil
}

// ✅ Good - use select for multiple channels
func WaitForResult(ctx context.Context) (*Result, error) {
    resultCh := make(chan *Result)
    errCh := make(chan error)

    go func() {
        result, err := fetchResult()
        if err != nil {
            errCh <- err
            return
        }
        resultCh <- result
    }()

    select {
    case result := <-resultCh:
        return result, nil
    case err := <-errCh:
        return nil, err
    case <-ctx.Done():
        return nil, ctx.Err()
    }
}
```

### Context

```go
// ✅ Good - always pass context as first parameter
func FindUser(ctx context.Context, id UserID) (*User, error) {
    // Check context cancellation
    select {
    case <-ctx.Done():
        return nil, ctx.Err()
    default:
    }

    // Use context in database calls
    return repository.FindByID(ctx, id)
}

// ✅ Good - create context with timeout
func FetchWithTimeout(userID UserID) (*User, error) {
    ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
    defer cancel()

    return FindUser(ctx, userID)
}

// ✅ Good - pass context to goroutines
func ProcessInBackground(ctx context.Context, task *Task) {
    go func() {
        if err := process(ctx, task); err != nil {
            log.Printf("background process failed: %v", err)
        }
    }()
}
```

## Interfaces

### Small Interfaces

```go
// ✅ Good - small, focused interfaces
type Reader interface {
    Read(p []byte) (n int, err error)
}

type Writer interface {
    Write(p []byte) (n int, err error)
}

type Closer interface {
    Close() error
}

// Compose interfaces
type ReadWriteCloser interface {
    Reader
    Writer
    Closer
}

// ❌ Bad - large interfaces
type UserService interface {
    Create(ctx context.Context, user *User) error
    Update(ctx context.Context, user *User) error
    Delete(ctx context.Context, id UserID) error
    FindByID(ctx context.Context, id UserID) (*User, error)
    FindAll(ctx context.Context) ([]*User, error)
    // ... many more methods
}
```

### Accept Interfaces, Return Structs

```go
// ✅ Good - accept interface, return concrete type
type UserRepository interface {
    FindByID(ctx context.Context, id UserID) (*User, error)
}

func NewUserService(repo UserRepository) *UserService {
    return &UserService{repo: repo}
}

// ❌ Bad - returning interface
func NewUserService(repo UserRepository) UserService {
    return &userService{repo: repo}
}
```

## Gin Specific Patterns

### Router Setup

```go
// ✅ Good - organized router
func SetupRouter(service *UserService) *gin.Engine {
    r := gin.Default()

    api := r.Group("/api")
    {
        users := api.Group("/users")
        {
            users.GET("", listUsers(service))
            users.POST("", createUser(service))
            users.GET("/:id", getUser(service))
            users.PUT("/:id", updateUser(service))
            users.DELETE("/:id", deleteUser(service))
        }
    }

    return r
}
```

### Handlers

```go
// ✅ Good - handler with dependency injection
func createUser(service *UserService) gin.HandlerFunc {
    return func(c *gin.Context) {
        var req CreateUserRequest
        if err := c.ShouldBindJSON(&req); err != nil {
            c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
            return
        }

        user, err := service.CreateUser(c.Request.Context(), req)
        if err != nil {
            c.JSON(http.StatusInternalServerError, gin.H{"error": err.Error()})
            return
        }

        c.JSON(http.StatusCreated, user)
    }
}

func getUser(service *UserService) gin.HandlerFunc {
    return func(c *gin.Context) {
        id := c.Param("id")
        userID, err := ParseUserID(id)
        if err != nil {
            c.JSON(http.StatusBadRequest, gin.H{"error": "invalid user ID"})
            return
        }

        user, err := service.FindByID(c.Request.Context(), userID)
        if err != nil {
            if errors.Is(err, ErrUserNotFound) {
                c.JSON(http.StatusNotFound, gin.H{"error": "user not found"})
                return
            }
            c.JSON(http.StatusInternalServerError, gin.H{"error": err.Error()})
            return
        }

        c.JSON(http.StatusOK, user)
    }
}
```

### Middleware

```go
// ✅ Good - custom middleware
func LoggingMiddleware() gin.HandlerFunc {
    return func(c *gin.Context) {
        start := time.Now()

        c.Next()

        duration := time.Since(start)
        log.Printf(
            "%s %s %d %v",
            c.Request.Method,
            c.Request.URL.Path,
            c.Writer.Status(),
            duration,
        )
    }
}

// Apply middleware
r := gin.Default()
r.Use(LoggingMiddleware())
```

## Echo Specific Patterns

### Router Setup

```go
// ✅ Good - Echo router
func SetupRouter(service *UserService) *echo.Echo {
    e := echo.New()

    api := e.Group("/api")
    users := api.Group("/users")
    {
        users.GET("", listUsers(service))
        users.POST("", createUser(service))
        users.GET("/:id", getUser(service))
        users.PUT("/:id", updateUser(service))
        users.DELETE("/:id", deleteUser(service))
    }

    return e
}
```

### Handlers

```go
// ✅ Good - Echo handler
func createUser(service *UserService) echo.HandlerFunc {
    return func(c echo.Context) error {
        var req CreateUserRequest
        if err := c.Bind(&req); err != nil {
            return echo.NewHTTPError(http.StatusBadRequest, err.Error())
        }

        user, err := service.CreateUser(c.Request().Context(), req)
        if err != nil {
            return echo.NewHTTPError(http.StatusInternalServerError, err.Error())
        }

        return c.JSON(http.StatusCreated, user)
    }
}
```

## Fiber Specific Patterns

### Router Setup

```go
// ✅ Good - Fiber router
func SetupRouter(service *UserService) *fiber.App {
    app := fiber.New()

    api := app.Group("/api")
    users := api.Group("/users")
    {
        users.Get("/", listUsers(service))
        users.Post("/", createUser(service))
        users.Get("/:id", getUser(service))
        users.Put("/:id", updateUser(service))
        users.Delete("/:id", deleteUser(service))
    }

    return app
}
```

### Handlers

```go
// ✅ Good - Fiber handler
func createUser(service *UserService) fiber.Handler {
    return func(c *fiber.Ctx) error {
        var req CreateUserRequest
        if err := c.BodyParser(&req); err != nil {
            return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
                "error": err.Error(),
            })
        }

        user, err := service.CreateUser(c.Context(), req)
        if err != nil {
            return c.Status(fiber.StatusInternalServerError).JSON(fiber.Map{
                "error": err.Error(),
            })
        }

        return c.Status(fiber.StatusCreated).JSON(user)
    }
}
```

## Testing

### Table-Driven Tests

```go
// ✅ Good - table-driven tests
func TestValidateEmail(t *testing.T) {
    tests := []struct {
        name    string
        email   string
        wantErr bool
    }{
        {
            name:    "valid email",
            email:   "user@example.com",
            wantErr: false,
        },
        {
            name:    "invalid email - no @",
            email:   "userexample.com",
            wantErr: true,
        },
        {
            name:    "invalid email - no domain",
            email:   "user@",
            wantErr: true,
        },
        {
            name:    "empty email",
            email:   "",
            wantErr: true,
        },
    }

    for _, tt := range tests {
        t.Run(tt.name, func(t *testing.T) {
            err := ValidateEmail(tt.email)
            if (err != nil) != tt.wantErr {
                t.Errorf("ValidateEmail() error = %v, wantErr %v", err, tt.wantErr)
            }
        })
    }
}
```

### Test Helpers

```go
// ✅ Good - test helpers
func createTestUser(t *testing.T) *User {
    t.Helper()
    return &User{
        ID:    NewUserID(),
        Email: "test@example.com",
        Name:  "Test User",
    }
}

func assertNoError(t *testing.T, err error) {
    t.Helper()
    if err != nil {
        t.Fatalf("unexpected error: %v", err)
    }
}
```

### Mocking

```go
// ✅ Good - interface-based mocking
type MockUserRepository struct {
    FindByIDFunc func(ctx context.Context, id UserID) (*User, error)
    SaveFunc     func(ctx context.Context, user *User) error
}

func (m *MockUserRepository) FindByID(ctx context.Context, id UserID) (*User, error) {
    if m.FindByIDFunc != nil {
        return m.FindByIDFunc(ctx, id)
    }
    return nil, nil
}

func (m *MockUserRepository) Save(ctx context.Context, user *User) error {
    if m.SaveFunc != nil {
        return m.SaveFunc(ctx, user)
    }
    return nil
}

// Usage in tests
func TestUserService_CreateUser(t *testing.T) {
    repo := &MockUserRepository{
        SaveFunc: func(ctx context.Context, user *User) error {
            return nil
        },
    }

    service := NewUserService(repo)
    user, err := service.CreateUser(context.Background(), CreateUserRequest{
        Email: "test@example.com",
        Name:  "Test User",
    })

    assertNoError(t, err)
    if user == nil {
        t.Fatal("expected user, got nil")
    }
}
```

## Documentation

### Package Comments

```go
// Package entities contains the core business entities.
//
// Entities represent the fundamental concepts in the domain model
// and encapsulate business logic and rules.
package entities
```

### Function Comments

```go
// CreateUser creates a new user in the system.
//
// It validates the email address and ensures no duplicate emails exist.
// Returns the created user or an error if validation fails or the email
// already exists.
func CreateUser(ctx context.Context, req CreateUserRequest) (*User, error) {
    // implementation
}
```

### Type Comments

```go
// User represents a user in the system.
type User struct {
    ID        UserID
    Email     string
    Name      string
    CreatedAt time.Time
}

// UserRepository defines the interface for user persistence.
type UserRepository interface {
    FindByID(ctx context.Context, id UserID) (*User, error)
    Save(ctx context.Context, user *User) error
}
```

## Common Idioms

### Defer for Cleanup

```go
// ✅ Good - use defer for cleanup
func ProcessFile(path string) error {
    f, err := os.Open(path)
    if err != nil {
        return err
    }
    defer f.Close()

    // process file
    return nil
}
```

### Early Returns

```go
// ✅ Good - early returns for error cases
func ValidateUser(user *User) error {
    if user == nil {
        return errors.New("user is nil")
    }

    if user.Email == "" {
        return errors.New("email is required")
    }

    if user.Name == "" {
        return errors.New("name is required")
    }

    return nil
}
```

### Zero Values

```go
// ✅ Good - leverage zero values
type Config struct {
    Host    string
    Port    int    // zero value is 0
    Timeout time.Duration // zero value is 0
    Enabled bool   // zero value is false
}

// No need for explicit initialization
var config Config
// config.Port is 0, config.Enabled is false
```

## Tooling

### Go Commands

```bash
# Format code
go fmt ./...

# Organize imports
goimports -w .

# Run tests
go test ./...

# Run tests with coverage
go test -cover ./...

# Run tests with race detector
go test -race ./...

# Build
go build ./cmd/server

# Install dependencies
go mod download

# Tidy dependencies
go mod tidy

# Vet code
go vet ./...
```

### golangci-lint

```yaml
# .golangci.yml
linters:
  enable:
    - gofmt
    - goimports
    - govet
    - errcheck
    - staticcheck
    - unused
    - gosimple
    - ineffassign
    - typecheck
```

## Summary

- Follow Effective Go and official style guide
- Use gofmt for consistent formatting
- Handle errors explicitly
- Use goroutines and channels for concurrency
- Keep interfaces small and focused
- Write table-driven tests
- Document exported identifiers
- Use context for cancellation and timeouts
- Follow framework-specific patterns (Gin, Echo, Fiber)

