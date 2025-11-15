package service

import (
	"context"
	"errors"

	"github.com/example/domain/entity"
	"github.com/example/domain/repository"
)

// {{ServiceName}} domain service
// Encapsulates domain logic that doesn't naturally fit within a single entity.
// This service is stateless and contains business rules.
type {{ServiceName}} struct {
	{{repository1}} repository.{{Repository1}}
}

// New{{ServiceName}} creates a new {{ServiceName}}
func New{{ServiceName}}({{repository1}} repository.{{Repository1}}) *{{ServiceName}} {
	return &{{ServiceName}}{
		{{repository1}}: {{repository1}},
	}
}

// PerformOperation performs a domain-specific operation involving business logic
func (s *{{ServiceName}}) PerformOperation(ctx context.Context, {{entity1}} *entity.{{Entity1}}) error {
	// Validate business rules
	if err := s.validateBusinessRules({{entity1}}); err != nil {
		return err
	}

	// Perform domain logic
	// Add your business logic here

	// Persist changes if needed
	if err := s.{{repository1}}.Save(ctx, {{entity1}}); err != nil {
		return err
	}

	return nil
}

// validateBusinessRules validates business rules
func (s *{{ServiceName}}) validateBusinessRules({{entity1}} *entity.{{Entity1}}) error {
	// Add validation logic here
	if {{entity1}} == nil {
		return errors.New("{{entity1}} cannot be nil")
	}
	return nil
}

// Add more domain operations here
