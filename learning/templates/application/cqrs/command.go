package commands

import (
	"context"
	"errors"
	"fmt"
	"strings"

	"github.com/example/domain/entities"
	"github.com/example/domain/events"
	"github.com/example/domain/repositories"
	"github.com/example/domain/valueobjects"
)

// {{CommandName}}Command represents the intent to {{commandName}}
// Commands are immutable and represent user intentions
type {{CommandName}}Command struct {
	{{Field1}} string
	{{Field2}} string
	// Add more command fields as needed
}

// EventBus interface for publishing domain events
type EventBus interface {
	Publish(ctx context.Context, event events.DomainEvent) error
}

// {{CommandName}}CommandHandler executes the {{commandName}} command
type {{CommandName}}CommandHandler struct {
	{{repositoryName}} repositories.{{RepositoryName}}
	eventBus           EventBus
	// Inject additional repositories or domain services here
}

// New{{CommandName}}CommandHandler creates a new command handler
func New{{CommandName}}CommandHandler(
	{{repositoryName}} repositories.{{RepositoryName}},
	eventBus EventBus,
) *{{CommandName}}CommandHandler {
	return &{{CommandName}}CommandHandler{
		{{repositoryName}}: {{repositoryName}},
		eventBus:           eventBus,
	}
}

// Handle executes the {{commandName}} command
func (h *{{CommandName}}CommandHandler) Handle(ctx context.Context, command {{CommandName}}Command) error {
	// 1. Validate command
	if err := h.validate(command); err != nil {
		return err
	}

	// 2. Check business rules
	if err := h.checkBusinessRules(ctx, command); err != nil {
		return err
	}

	// 3. Create or retrieve domain entity
	{{entityName}}, err := h.createOrRetrieve{{EntityName}}(ctx, command)
	if err != nil {
		return err
	}

	// 4. Execute business logic (in entity)
	// if err := {{entityName}}.SomeBusinessMethod(); err != nil {
	//     return err
	// }

	// 5. Persist entity
	if err := h.{{repositoryName}}.Save(ctx, {{entityName}}); err != nil {
		return fmt.Errorf("failed to save {{entityName}}: %w", err)
	}

	// 6. Publish domain events
	if err := h.publishDomainEvents(ctx, {{entityName}}); err != nil {
		return err
	}

	return nil
}

func (h *{{CommandName}}CommandHandler) validate(command {{CommandName}}Command) error {
	if strings.TrimSpace(command.{{Field1}}) == "" {
		return NewValidationError("{{Field1}} is required")
	}
	if strings.TrimSpace(command.{{Field2}}) == "" {
		return NewValidationError("{{Field2}} is required")
	}
	return nil
}

func (h *{{CommandName}}CommandHandler) checkBusinessRules(ctx context.Context, command {{CommandName}}Command) error {
	// Example: Check if entity already exists
	// existing, err := h.{{repositoryName}}.FindBy{{Field1}}(ctx, command.{{Field1}})
	// if err != nil {
	//     return fmt.Errorf("failed to check existing {{entityName}}: %w", err)
	// }
	// if existing != nil {
	//     return NewConflictError("{{EntityName}} with this {{field1}} already exists")
	// }
	return nil
}

func (h *{{CommandName}}CommandHandler) createOrRetrieve{{EntityName}}(ctx context.Context, command {{CommandName}}Command) (*entities.{{EntityName}}, error) {
	// Example: Create new entity
	{{entityName}}, err := entities.New{{EntityName}}(
		valueobjects.Generate{{IdType}}(),
		command.{{Field1}},
		command.{{Field2}},
	)
	if err != nil {
		return nil, fmt.Errorf("failed to create {{entityName}}: %w", err)
	}

	return {{entityName}}, nil
}

func (h *{{CommandName}}CommandHandler) publishDomainEvents(ctx context.Context, {{entityName}} *entities.{{EntityName}}) error {
	domainEvents := {{entityName}}.GetDomainEvents()
	for _, event := range domainEvents {
		if err := h.eventBus.Publish(ctx, event); err != nil {
			return fmt.Errorf("failed to publish event: %w", err)
		}
	}
	{{entityName}}.ClearDomainEvents()
	return nil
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

type ConflictError struct {
	message string
}

func NewConflictError(message string) *ConflictError {
	return &ConflictError{message: message}
}

func (e *ConflictError) Error() string {
	return fmt.Sprintf("conflict error: %s", e.message)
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

func IsConflictError(err error) bool {
	var conflictErr *ConflictError
	return errors.As(err, &conflictErr)
}

func IsNotFoundError(err error) bool {
	var notFoundErr *NotFoundError
	return errors.As(err, &notFoundErr)
}
