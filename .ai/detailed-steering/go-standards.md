# Go Standards

**Command**: Simplicity first. Explicit error handling. Composition over inheritance. Goroutines for concurrency. Standard library first.

## Tools & Commands

| Task | Command | Purpose |
|------|---------|---------|
| **Build** | `go build` | Build project |
| **Test** | `go test -cover -race ./...` | Test with coverage and race detection |
| **Format** | `go fmt ./...` | Format code |
| **Lint** | `go vet ./...; golangci-lint run` | Vet and comprehensive linting |
| **Modules** | `go mod tidy` | Clean dependencies |

## Standards

| Aspect | Requirement | Example |
|--------|-------------|---------|
| **Naming** | `lowercase` packages, `camelCase` unexported, `PascalCase` exported | `package user`, `func getName()`, `func GetUser()` |
| **Error Handling** | Explicit handling, custom types, wrap errors | `if err != nil { return fmt.Errorf("op failed: %w", err) }` |
| **Interfaces** | Small, focused, often end with `-er` | `type Reader interface { Read([]byte) (int, error) }` |
| **Testing** | Built-in `testing`, table-driven tests | `func TestUserService_CreateUser(t *testing.T)` |

## Code Examples

```go
// Error handling
result, err := someOperation()
if err != nil {
    return fmt.Errorf("operation failed: %w", err)
}

// Custom error types
type ValidationError struct {
    Field   string
    Message string
}

func (e ValidationError) Error() string {
    return fmt.Sprintf("validation failed for %s: %s", e.Field, e.Message)
}

// Table-driven tests
func TestValidateEmail(t *testing.T) {
    tests := []struct {
        name    string
        email   string
        wantErr bool
    }{
        {"valid email", "test@example.com", false},
        {"invalid email", "invalid", true},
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

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "go", "golang", "goroutine", "channel", "go mod", "go test", "go fmt", "microservice", "concurrent"

**Go Enforcement**:

- Enforce explicit error handling patterns
- Recommend composition over inheritance
- Use `getDiagnostics` for Go compiler errors
- Validate concurrency patterns and race conditions

## Conditional Loading

**Always Load**: When working with Go projects, microservices, concurrent systems, CLI tools

**Load When Needed** (trigger keywords in parentheses):

- **Project Setup** (new project, scaffold, microservice): Use Go boilerplates from learning/boilerplates/go-echo, learning/boilerplates/go-fiber, learning/boilerplates/go-gin. Follow project structure guide from learning/best-practices/project-structures/go-gin.md
- **Quality** (testing, coverage, race detection): Always follow [quality-standards.md](./quality-standards.md). For Go-specific quality checks, follow the general quality checklists
- **Security** (security, validation): Always follow [security-compliance.md](./security-compliance.md). For security best practices, follow the files in learning/best-practices/security/
- **Architecture** (architecture, microservices): Always follow [architecture-standards.md](./architecture-standards.md). For Go-specific architecture patterns, follow the general architecture guides

## Resources

**Language**: [language-steering](./language-steering.md) | [quality-standards](./quality-standards.md) | [security-compliance](./security-compliance.md)

**Go-Specific**: Always follow learning/style-guides/go.md for Go style guide, learning/knowledge-base/go/comprehensive-guide.md for Go knowledge base, and use boilerplates from learning/boilerplates/go-echo, learning/boilerplates/go-fiber, learning/boilerplates/go-gin

**Structure**: Always follow learning/best-practices/project-structures/go-gin.md for Go Gin project structure
