package repository

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"time"

	"{{module}}/internal/domain/entities"
	"{{module}}/internal/domain/repositories"
	"{{module}}/internal/domain/valueobjects"
	
	"gorm.io/gorm"
)

// Gorm{{EntityName}}Repository implements {{EntityName}}Repository using GORM
type Gorm{{EntityName}}Repository struct {
	db *gorm.DB
}

// NewGorm{{EntityName}}Repository creates a new GORM repository instance
func NewGorm{{EntityName}}Repository(db *gorm.DB) repositories.{{EntityName}}Repository {
	return &Gorm{{EntityName}}Repository{
		db: db,
	}
}

// Save persists a {{entity_name}} (create or update)
func (r *Gorm{{EntityName}}Repository) Save(ctx context.Context, {{entityName}} *entities.{{EntityName}}) (*entities.{{EntityName}}, error) {
	model := r.toModel({{entityName}})
	
	// Use GORM's Save which handles both create and update
	if err := r.db.WithContext(ctx).Save(model).Error; err != nil {
		return nil, fmt.Errorf("failed to save {{entity_name}}: %w", err)
	}
	
	return r.toEntity(model)
}

// FindByID retrieves a {{entity_name}} by its ID
func (r *Gorm{{EntityName}}Repository) FindByID(ctx context.Context, id valueobjects.{{IdType}}) (*entities.{{EntityName}}, error) {
	var model {{EntityName}}Model
	
	err := r.db.WithContext(ctx).
		Where("id = ?", id.Value()).
		First(&model).Error
	
	if err != nil {
		if errors.Is(err, gorm.ErrRecordNotFound) {
			return nil, nil
		}
		return nil, fmt.Errorf("failed to find {{entity_name}} by id: %w", err)
	}
	
	return r.toEntity(&model)
}

// FindAll retrieves all {{entity_name}}s
func (r *Gorm{{EntityName}}Repository) FindAll(ctx context.Context) ([]*entities.{{EntityName}}, error) {
	var models []{{EntityName}}Model
	
	if err := r.db.WithContext(ctx).
		Order("created_at DESC").
		Find(&models).Error; err != nil {
		return nil, fmt.Errorf("failed to find all {{entity_name}}s: %w", err)
	}
	
	entities := make([]*entities.{{EntityName}}, 0, len(models))
	for _, model := range models {
		entity, err := r.toEntity(&model)
		if err != nil {
			return nil, err
		}
		entities = append(entities, entity)
	}
	
	return entities, nil
}

// Delete removes a {{entity_name}} by its ID
func (r *Gorm{{EntityName}}Repository) Delete(ctx context.Context, id valueobjects.{{IdType}}) error {
	result := r.db.WithContext(ctx).
		Where("id = ?", id.Value()).
		Delete(&{{EntityName}}Model{})
	
	if result.Error != nil {
		return fmt.Errorf("failed to delete {{entity_name}}: %w", result.Error)
	}
	
	if result.RowsAffected == 0 {
		return ErrNotFound
	}
	
	return nil
}

// Exists checks if a {{entity_name}} exists by its ID
func (r *Gorm{{EntityName}}Repository) Exists(ctx context.Context, id valueobjects.{{IdType}}) (bool, error) {
	var count int64
	
	err := r.db.WithContext(ctx).
		Model(&{{EntityName}}Model{}).
		Where("id = ?", id.Value()).
		Count(&count).Error
	
	if err != nil {
		return false, fmt.Errorf("failed to check {{entity_name}} existence: %w", err)
	}
	
	return count > 0, nil
}

// Add custom query methods here
// Example:
// func (r *Gorm{{EntityName}}Repository) FindBy{{Property1}}(ctx context.Context, {{property1}} valueobjects.{{Property1Type}}) ([]*entities.{{EntityName}}, error) {
// 	var models []{{EntityName}}Model
// 	
// 	if err := r.db.WithContext(ctx).
// 		Where("{{property1}} = ?", {{property1}}.Value()).
// 		Find(&models).Error; err != nil {
// 		return nil, fmt.Errorf("failed to find {{entity_name}}s by {{property1}}: %w", err)
// 	}
// 	
// 	entities := make([]*entities.{{EntityName}}, 0, len(models))
// 	for _, model := range models {
// 		entity, err := r.toEntity(&model)
// 		if err != nil {
// 			return nil, err
// 		}
// 		entities = append(entities, entity)
// 	}
// 	
// 	return entities, nil
// }

// {{EntityName}}Model represents the database model
type {{EntityName}}Model struct {
	ID        string         `gorm:"primaryKey;type:varchar(255)"`
	// Add other fields here
	CreatedAt time.Time      `gorm:"not null"`
	UpdatedAt time.Time      `gorm:"not null"`
	DeletedAt gorm.DeletedAt `gorm:"index"`
}

// TableName specifies the table name for GORM
func ({{EntityName}}Model) TableName() string {
	return "{{table_name}}"
}

// toModel converts domain entity to database model
func (r *Gorm{{EntityName}}Repository) toModel(entity *entities.{{EntityName}}) *{{EntityName}}Model {
	return &{{EntityName}}Model{
		ID: entity.ID().Value(),
		// Add other fields here
		CreatedAt: entity.CreatedAt(),
		UpdatedAt: entity.UpdatedAt(),
	}
}

// toEntity converts database model to domain entity
func (r *Gorm{{EntityName}}Repository) toEntity(model *{{EntityName}}Model) (*entities.{{EntityName}}, error) {
	id, err := valueobjects.New{{IdType}}(model.ID)
	if err != nil {
		return nil, fmt.Errorf("failed to create {{id_type}}: %w", err)
	}
	
	// Add other field conversions here
	
	return entities.New{{EntityName}}(
		id,
		// Add other fields here
		model.CreatedAt,
		model.UpdatedAt,
	)
}

// Repository errors
var (
	ErrNotFound = errors.New("entity not found")
)
