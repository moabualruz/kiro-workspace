# Go Comprehensive Guide

**Purpose**: Unified reference for all Go development in the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Language Conventions](#language-conventions)
- [Error Handling](#error-handling)
- [Interfaces](#interfaces)
- [Concurrency](#concurrency)
- [Testing](#testing)
- [Frameworks](#frameworks)
- [Code Quality](#code-quality)
- [Resources](#resources)

---

## Language Conventions

### Naming Conventions

**Variables and Functions**: `camelCase`
```go
var userName string
func createUser(email string) User { }
```

**Exported (Public)**: `PascalCase`
```go
type User struct { }
func GetUser(id string) User { }
```

**Unexported (Private)**: `camelCase`
```go
type userRepository struct { }
func (r *userRepository) save(user User) error { }
```

**Constants**: `PascalCase` (exported) or `camelCase` (unexported)
```go
const MaxRetries = 3
const defaultTimeoutMs = 5000
```

**Files**: `snake_case`
```
src/
├── user_service.go
├── database.go
└── main.go
```

**Packages**: `lowercase` (single word)
```
src/
├── domain/
├── application/
└── infrastructure/
```

---

## Error Handling

### Error Interface

```go
// ❌ Weak: Ignoring errors
user := getUser(id)

// ✅ Strong: Explicit error handling
user, err := getUser(id)
if err != nil {
    return fmt.Errorf("failed to get user: %w", err)
}
```

### Custom Error Types

```go
type UserError struct {
    Code    string
    Message string
    Err     error
}

func (e *UserError) Error() string {
    return fmt.Sprintf("%s: %s", e.Code, e.Message)
}

func (e *UserError) Unwrap() error {
    return e.Err
}

// Usage
if err != nil {
    if userErr, ok := err.(*UserError); ok {
        log.Printf("User error: %s", userErr.Code)
    }
}
```

---

## Interfaces

### Interface Design

```go
// ❌ Weak: Large interface
type Repository interface {
    Save(user User) error
    FindByID(id string) (User, error)
    FindByEmail(email string) (User, error)
    Delete(id string) error
    Update(user User) error
}

// ✅ Strong: Small, focused interfaces
type UserSaver interface {
    Save(user User) error
}

type UserFinder interface {
    FindByID(id string) (User, error)
}

type UserRepository interface {
    UserSaver
    UserFinder
}
```

### Dependency Injection

```go
type UserService struct {
    repository UserRepository
    emailSvc   EmailService
}

func NewUserService(repo UserRepository, email EmailService) *UserService {
    return &UserService{
        repository: repo,
        emailSvc:   email,
    }
}

func (s *UserService) CreateUser(email, name string) (User, error) {
    user := User{Email: email, Name: name}
    if err := s.repository.Save(user); err != nil {
        return User{}, err
    }
    if err := s.emailSvc.SendWelcome(user); err != nil {
        return User{}, err
    }
    return user, nil
}
```

---

## Concurrency

### Goroutines

```go
// Run function concurrently
go func() {
    result := expensiveOperation()
    fmt.Println(result)
}()

// Wait for goroutine
var wg sync.WaitGroup
wg.Add(1)
go func() {
    defer wg.Done()
    result := expensiveOperation()
    fmt.Println(result)
}()
wg.Wait()
```

### Channels

```go
// Unbuffered channel
results := make(chan User)

go func() {
    user := getUser("123")
    results <- user
}()

user := <-results

// Buffered channel
results := make(chan User, 10)

// Select statement
select {
case user := <-userChan:
    fmt.Println(user)
case err := <-errChan:
    fmt.Println(err)
case <-time.After(5 * time.Second):
    fmt.Println("Timeout")
}
```

---

## Testing

### Unit Tests

```go
func TestCreateUser(t *testing.T) {
    repo := &MockUserRepository{}
    svc := NewUserService(WithRepository(repo))

    user, err := svc.CreateUser("user@example.com", "John")

    if err != nil {
        t.Fatalf("unexpected error: %v", err)
    }

    if user.Email != "user@example.com" {
        t.Errorf("expected email user@example.com, got %s", user.Email)
    }
}
```

### Table-Driven Tests

```go
func TestValidateEmail(t *testing.T) {
    tests := []struct {
        name    string
        email   string
        wantErr bool
    }{
        {"valid email", "user@example.com", false},
        {"invalid email", "invalid", true},
        {"empty email", "", true},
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

---

## Frameworks

### Web Frameworks

**Gin** (Recommended for most projects):
```go
func main() {
    r := gin.Default()

    r.GET("/users/:id", func(c *gin.Context) {
        id := c.Param("id")
        user, err := userService.GetUser(id)
        if err != nil {
            c.JSON(http.StatusNotFound, gin.H{"error": err.Error()})
            return
        }
        c.JSON(http.StatusOK, user)
    })

    r.POST("/users", func(c *gin.Context) {
        var createUserReq CreateUserRequest
        if err := c.BindJSON(&createUserReq); err != nil {
            c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
            return
        }
        user, err := userService.CreateUser(createUserReq)
        if err != nil {
            c.JSON(http.StatusInternalServerError, gin.H{"error": err.Error()})
            return
        }
        c.JSON(http.StatusCreated, user)
    })

    r.Run(":3000")
}
```

**Echo** (Lightweight):
```go
func main() {
    e := echo.New()

    e.GET("/users/:id", func(c echo.Context) error {
        id := c.Param("id")
        user, err := userService.GetUser(id)
        if err != nil {
            return echo.NewHTTPError(http.StatusNotFound, err.Error())
        }
        return c.JSON(http.StatusOK, user)
    })

    e.Start(":3000")
}
```

---

## Code Quality

### Formatting

```bash
# Format code
go fmt ./...

# Lint code
golangci-lint run ./...

# Vet code
go vet ./...
```

### golangci-lint Configuration

```yaml
linters:
  enable:
    - errcheck
    - gosimple
    - govet
    - ineffassign
    - staticcheck
    - typecheck
    - unused

linters-settings:
  errcheck:
    check-type-assertions: true
```

---

## Resources

### Steering Guidance
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Go conventions

### Style Guide
- [Go Style Guide](../../style-guides/go.md)

### Boilerplates
- [Gin Boilerplate](../../boilerplates/go-gin/)

---

## Anti-Patterns to Avoid

### ❌ Ignoring Errors
```go
// Bad
user, _ := getUser(id)

// Good
user, err := getUser(id)
if err != nil {
    return err
}
```

### ❌ Naked Returns
```go
// Bad
func getUser(id string) (user User, err error) {
    user = User{ID: id}
    return
}

// Good
func getUser(id string) (User, error) {
    return User{ID: id}, nil
}
```

### ❌ Defer in Loops
```go
// Bad
for _, file := range files {
    f, _ := os.Open(file)
    defer f.Close()
}

// Good
for _, file := range files {
    f, _ := os.Open(file)
    f.Close()
}
```

---

## Quick Reference

| Topic | Pattern | Example |
|-------|---------|---------|
| Variables | camelCase | `userName` |
| Functions | PascalCase (exported) | `GetUser()` |
| Types | PascalCase | `User`, `UserService` |
| Constants | PascalCase | `MaxRetries` |
| Error Handling | if err != nil | `if err != nil { return err }` |
| Concurrency | goroutines | `go func() { }()` |
| Testing | func Test | `func TestCreate(t *testing.T)` |

---

## Getting Help

- **Community**: [Go Docs](https://golang.org/doc/)
- **Gin**: [Gin Docs](https://gin-gonic.com/)
- **Echo**: [Echo Docs](https://echo.labstack.com/)
