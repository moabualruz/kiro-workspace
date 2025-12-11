# Go Standards

**Purpose**: Go-specific development standards, tooling, and best practices for workspace projects.

---

## Core Principles

1. **Simplicity First**: Write clear, straightforward code that's easy to understand and maintain
2. **Explicit Error Handling**: Handle errors explicitly, never ignore them
3. **Composition Over Inheritance**: Use interfaces and composition for flexible design
4. **Concurrency with Goroutines**: Use goroutines and channels for concurrent operations
5. **Standard Library First**: Prefer standard library solutions over external dependencies

---

## Development Commands

### Project Commands
```bash
# Build and run
go build                      # Build the project
go run main.go               # Run the project
go install                   # Install the binary

# Testing
go test ./...                # Run all tests
go test -v ./...            # Run tests with verbose output
go test -cover ./...        # Run tests with coverage
go test -race ./...         # Run tests with race detection

# Code quality
go fmt ./...                 # Format code
go vet ./...                # Vet code for issues
golangci-lint run           # Run comprehensive linter
```

### Module Management
```bash
# Module operations
go mod init module-name      # Initialize new module
go mod tidy                 # Clean up dependencies
go mod download             # Download dependencies
go mod verify               # Verify dependencies
```

## Code Quality Standards

### Naming Conventions
- **Packages**: `lowercase`, short, descriptive names
- **Variables/Functions**: `camelCase` (unexported), `PascalCase` (exported)
- **Constants**: `PascalCase` or `camelCase` depending on visibility
- **Interfaces**: Often end with `-er` (e.g., `Reader`, `Writer`)

### Error Handling
```go
// Always handle errors explicitly
result, err := someOperation()
if err != nil {
    return fmt.Errorf("operation failed: %w", err)
}

// Use custom error types for domain errors
type ValidationError struct {
    Field   string
    Message string
}

func (e ValidationError) Error() string {
    return fmt.Sprintf("validation failed for %s: %s", e.Field, e.Message)
}
```

### Interface Design
```go
// Keep interfaces small and focused
type Reader interface {
    Read([]byte) (int, error)
}

// Use composition for complex behavior
type ReadWriter interface {
    Reader
    Writer
}
```

## Testing Standards

### Testing Framework
- **Built-in testing**: Use Go's standard `testing` package
- **Testify**: For assertions and mocking (optional)
- **Ginkgo/Gomega**: For BDD-style testing (optional)

### Test Structure
```go
func TestUserService_CreateUser(t *testing.T) {
    // Arrange
    service := NewUserService()
    userData := User{Name: "John", Email: "john@example.com"}
    
    // Act
    result, err := service.CreateUser(userData)
    
    // Assert
    if err != nil {
        t.Fatalf("expected no error, got %v", err)
    }
    if result.ID == "" {
        t.Error("expected user ID to be set")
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
        {"valid email", "test@example.com", false},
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

## Framework-Specific Standards

### Gin Framework
```go
// Use middleware for cross-cutting concerns
func LoggingMiddleware() gin.HandlerFunc {
    return gin.LoggerWithFormatter(func(param gin.LogFormatterParams) string {
        return fmt.Sprintf("%s - [%s] \"%s %s %s %d %s \"%s\" %s\"\n",
            param.ClientIP,
            param.TimeStamp.Format(time.RFC1123),
            param.Method,
            param.Path,
            param.Request.Proto,
            param.StatusCode,
            param.Latency,
            param.Request.UserAgent(),
            param.ErrorMessage,
        )
    })
}

// Structure handlers properly
func (h *UserHandler) CreateUser(c *gin.Context) {
    var req CreateUserRequest
    if err := c.ShouldBindJSON(&req); err != nil {
        c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
        return
    }
    
    user, err := h.userService.CreateUser(req)
    if err != nil {
        c.JSON(http.StatusInternalServerError, gin.H{"error": err.Error()})
        return
    }
    
    c.JSON(http.StatusCreated, user)
}
```

## See Also

- **[Go Style Guide](../style-guides/go.md)** - Comprehensive Go coding standards
- **[Go Knowledge Base](../knowledge-base/go/)** - Go technical documentation
- **[Go Boilerplates](../boilerplates/go-*)** - Go project templates
- **[Language Steering](./language-steering.md)** - General language guidance
- **[Quality Standards](./quality-standards.md)** - General quality standards
- **[Security and Compliance](./security-compliance.md)** - Security practices

---

*For general technology standards, see [Technology Standards](../steering/tech.md)*