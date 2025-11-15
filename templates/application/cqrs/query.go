package queries

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"

	"github.com/example/domain/entities"
	"github.com/example/domain/repositories"
)

// {{QueryName}}Query represents a request to {{queryName}}
// Queries are immutable and represent read operations
type {{QueryName}}Query struct {
	{{Parameter1}} string
	// Add more query parameters as needed
}

// {{ResultType}} is the result DTO for {{QueryName}} query
type {{ResultType}} struct {
	{{Field1}}  string
	{{Field2}}  string
	CreatedAt   time.Time
	// Add more result fields as needed
}

// {{QueryName}}QueryHandler executes the {{queryName}} query
type {{QueryName}}QueryHandler struct {
	{{repositoryName}} repositories.{{RepositoryName}}
	// Inject additional repositories or read models here
}

// New{{QueryName}}QueryHandler creates a new query handler
func New{{QueryName}}QueryHandler({{repositoryName}} repositories.{{RepositoryName}}) *{{QueryName}}QueryHandler {
	return &{{QueryName}}QueryHandler{
		{{repositoryName}}: {{repositoryName}},
	}
}

// Handle executes the {{queryName}} query
func (h *{{QueryName}}QueryHandler) Handle(ctx context.Context, query {{QueryName}}Query) (*{{ResultType}}, error) {
	// 1. Validate query parameters
	if err := h.validate(query); err != nil {
		return nil, err
	}

	// 2. Fetch data from repository or read model
	{{entityName}}, err := h.fetch{{EntityName}}(ctx, query)
	if err != nil {
		return nil, err
	}

	// 3. Map to DTO
	return h.toDTO({{entityName}}), nil
}

func (h *{{QueryName}}QueryHandler) validate(query {{QueryName}}Query) error {
	if strings.TrimSpace(query.{{Parameter1}}) == "" {
		return NewValidationError("{{Parameter1}} is required")
	}
	return nil
}

func (h *{{QueryName}}QueryHandler) fetch{{EntityName}}(ctx context.Context, query {{QueryName}}Query) (*entities.{{EntityName}}, error) {
	// Example: Find by ID
	{{entityName}}, err := h.{{repositoryName}}.FindByID(ctx, query.{{Parameter1}})
	if err != nil {
		return nil, fmt.Errorf("failed to find {{entityName}}: %w", err)
	}
	if {{entityName}} == nil {
		return nil, NewNotFoundError(fmt.Sprintf("{{EntityName}} %s not found", query.{{Parameter1}}))
	}

	return {{entityName}}, nil
}

func (h *{{QueryName}}QueryHandler) toDTO({{entityName}} *entities.{{EntityName}}) *{{ResultType}} {
	return &{{ResultType}}{
		{{Field1}}:  {{entityName}}.ID().Value(),
		{{Field2}}:  {{entityName}}.{{Field2}}(),
		CreatedAt:   {{entityName}}.CreatedAt(),
		// Map more fields as needed
	}
}

// Custom error types

type ValidationError struct {
	message string
}

func NewValidationError(message string) *ValidationError {
	return &ValidationError{message: message}
}

func (e *ValidationError) Error() string {
	return fmt.Sprintf("validation error: %s", e.message)
}

type NotFoundError struct {
	message string
}

func NewNotFoundError(message string) *NotFoundError {
	return &NotFoundError{message: message}
}

func (e *NotFoundError) Error() string {
	return fmt.Sprintf("not found error: %s", e.message)
}

// Error type checking helpers

func IsValidationError(err error) bool {
	var validationErr *ValidationError
	return errors.As(err, &validationErr)
}

func IsNotFoundError(err error) bool {
	var notFoundErr *NotFoundError
	return errors.As(err, &notFoundErr)
}
