package repository

import (
	"context"

	"github.com/example/domain/entity"
	"github.com/example/domain/valueobject"
)

// {{EntityName}}Repository defines the contract for persisting and retrieving {{EntityName}} entities.
// This is a port in hexagonal architecture.
type {{EntityName}}Repository interface {
	// Save saves a {{entityName}} (create or update)
	Save(ctx context.Context, {{entityName}} *entity.{{EntityName}}) error

	// FindByID finds a {{entityName}} by ID
	// Returns nil if not found
	FindByID(ctx context.Context, id valueobject.{{IdType}}) (*entity.{{EntityName}}, error)

	// FindAll finds all {{entityName}}s
	FindAll(ctx context.Context) ([]*entity.{{EntityName}}, error)

	// Delete deletes a {{entityName}} by ID
	Delete(ctx context.Context, id valueobject.{{IdType}}) error

	// Exists checks if a {{entityName}} exists by ID
	Exists(ctx context.Context, id valueobject.{{IdType}}) (bool, error)

	// Count counts all {{entityName}}s
	Count(ctx context.Context) (int64, error)

	// Add custom query methods here
	// Example:
	// FindBy{{Property1}}(ctx context.Context, {{property1}} valueobject.{{property1Type}}) ([]*entity.{{EntityName}}, error)
}
