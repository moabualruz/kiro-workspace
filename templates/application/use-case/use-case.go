package usecases

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"

	"github.com/example/domain/entities"
	"github.com/example/domain/repositories"
	"github.com/example/domain/valueobjects"
)

// {{UseCaseName}}Input represents the input DTO for {{UseCaseName}} use case
type {{UseCaseName}}Input struct {
	{{InputField1}} string
	{{InputField2}} string
	// Add more input fields as needed
}

// {{UseCaseName}}Output represents the output DTO for {{UseCaseName}} use case
type {{UseCaseName}}Output struct {
	{{OutputField1}} string
	{{OutputField2}} string
	CreatedAt        time.Time
	// Add more output fields as needed
}

// {{UseCaseName}}UseCase orchestrates the {{useCaseName}} operation
type {{UseCaseName}}UseCase struct {
	{{repositoryName}} repositories.{{RepositoryName}}
	// Inject additional repositories or domain services here
}

// New{{UseCaseName}}UseCase creates a new instance of {{UseCaseName}}UseCase
func New{{UseCaseName}}UseCase({{repositoryName}} repositories.{{RepositoryName}}) *{{UseCaseName}}UseCase {
	return &{{UseCaseName}}UseCase{
		{{repositoryName}}: {{repositoryName}},
	}
}

// Execute executes the {{useCaseName}} operation
//
// Returns the result of the operation or an error if:
// - Input validation fails
// - Entity already exists (conflict)
// - Required entity is not found
// - Repository operation fails
func (uc *{{UseCaseName}}UseCase) Execute(ctx context.Context, input {{UseCaseName}}Input) (*{{UseCaseName}}Output, error) {
	// 1. Validate input (basic validation, domain validation in entity)
	if err := uc.validateInput(input); err != nil {
		return nil, err
	}

	// 2. Check business rules (e.g., uniqueness, existence)
	if err := uc.checkBusinessRules(ctx, input); err != nil {
		return nil, err
	}

	// 3. Create or retrieve domain entity
	{{entityName}}, err := uc.createOrRetrieve{{EntityName}}(ctx, input)
	if err != nil {
		return nil, err
	}

	// 4. Execute business logic (in entity)
	// if err := {{entityName}}.SomeBusinessMethod(); err != nil {
	//     return nil, err
	// }

	// 5. Persist entity
	if err := uc.{{repositoryName}}.Save(ctx, {{entityName}}); err != nil {
		return nil, fmt.Errorf("failed to save {{entityName}}: %w", err)
	}

	// 6. Publish domain events
	if err := uc.publishDomainEvents(ctx, {{entityName}}); err != nil {
		return nil, err
	}

	// 7. Return output DTO
	return uc.toOutput({{entityName}}), nil
}

// validateInput validates the input data
func (uc *{{UseCaseName}}UseCase) validateInput(input {{UseCaseName}}Input) error {
	if strings.TrimSpace(input.{{InputField1}}) == "" {
		return NewValidationError("{{InputField1}} is required")
	}

	if strings.TrimSpace(input.{{InputField2}}) == "" {
		return NewValidationError("{{InputField2}} is required")
	}

	// Add more validation rules here

	return nil
}

// checkBusinessRules checks business rules before creating/updating entity
func (uc *{{UseCaseName}}UseCase) checkBusinessRules(ctx context.Context, input {{UseCaseName}}Input) error {
	// Example: Check if entity already exists
	// existing, err := uc.{{repositoryName}}.FindBy{{InputField1}}(ctx, input.{{InputField1}})
	// if err != nil {
	//     return fmt.Errorf("failed to check existing {{entityName}}: %w", err)
	// }
	// if existing != nil {
	//     return NewConflictError("{{EntityName}} with this {{inputField1}} already exists")
	// }

	// Add more business rule checks here

	return nil
}

// createOrRetrieve{{EntityName}} creates or retrieves the domain entity
func (uc *{{UseCaseName}}UseCase) createOrRetrieve{{EntityName}}(ctx context.Context, input {{UseCaseName}}Input) (*entities.{{EntityName}}, error) {
	// Example: Create new entity
	{{entityName}}, err := entities.New{{EntityName}}(
		valueobjects.Generate{{IdType}}(),
		input.{{InputField1}},
		input.{{InputField2}},
	)
	if err != nil {
		return nil, fmt.Errorf("failed to create {{entityName}}: %w", err)
	}

	// Example: Retrieve existing entity
	// {{entityName}}, err := uc.{{repositoryName}}.FindByID(ctx, input.ID)
	// if err != nil {
	//     return nil, fmt.Errorf("failed to find {{entityName}}: %w", err)
	// }
	// if {{entityName}} == nil {
	//     return nil, NewNotFoundError(fmt.Sprintf("{{EntityName}} %s not found", input.ID))
	// }

	return {{entityName}}, nil
}

// publishDomainEvents publishes domain events from the entity
func (uc *{{UseCaseName}}UseCase) publishDomainEvents(ctx context.Context, {{entityName}} *entities.{{EntityName}}) error {
	events := {{entityName}}.GetDomainEvents()

	for _, event := range events {
		// Publish event to event bus
		// if err := uc.eventPublisher.Publish(ctx, event); err != nil {
		//     return fmt.Errorf("failed to publish event: %w", err)
		// }
		fmt.Printf("Domain event: %+v\n", event)
	}

	{{entityName}}.ClearDomainEvents()

	return nil
}

// toOutput converts domain entity to output DTO
func (uc *{{UseCaseName}}UseCase) toOutput({{entityName}} *entities.{{EntityName}}) *{{UseCaseName}}Output {
	return &{{UseCaseName}}Output{
		{{OutputField1}}: {{entityName}}.ID().Value(),
		{{OutputField2}}: {{entityName}}.{{InputField1}}(),
		CreatedAt:        {{entityName}}.CreatedAt(),
		// Map more fields as needed
	}
}

// Custom error types

// ValidationError represents a validation error
type ValidationError struct {
	message string
}

func NewValidationError(message string) *ValidationError {
	return &ValidationError{message: message}
}

func (e *ValidationError) Error() string {
	return fmt.Sprintf("validation error: %s", e.message)
}

// ConflictError represents a conflict error
type ConflictError struct {
	message string
}

func NewConflictError(message string) *ConflictError {
	return &ConflictError{message: message}
}

func (e *ConflictError) Error() string {
	return fmt.Sprintf("conflict error: %s", e.message)
}

// NotFoundError represents a not found error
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
