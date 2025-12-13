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

- **Project Setup** (new project, scaffold, microservice): learning/boilerplates/go-*+ learning/best-practices/project-structures/go-*
- **Quality** (testing, coverage, race detection): [quality-standards.md](./quality-standards.md) + learning/checklists/go-*
- **Security** (security, validation): [security-compliance.md](./security-compliance.md) + learning/best-practices/security/
- **Architecture** (architecture, microservices): [architecture-standards.md](./architecture-standards.md) + learning/best-practices/go/

## Resources

**Language**: [language-steering](./language-steering.md) | [quality-standards](./quality-standards.md) | [security-compliance](./security-compliance.md)

**Go-Specific**: learning/style-guides/go.md | learning/knowledge-base/go/ | learning/boilerplates/go-*

**Structure**: learning/best-practices/project-structures/go-gin.md | learning/checklists/go-*
