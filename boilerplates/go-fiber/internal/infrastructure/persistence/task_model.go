package persistence

import (
	"time"

	"github.com/example/go-fiber/internal/domain/entities"
	"github.com/example/go-fiber/internal/domain/valueobjects"
	"github.com/google/uuid"
)

// TaskModel represents the database model for tasks
type TaskModel struct {
	ID          uuid.UUID `gorm:"type:uuid;primary_key"`
	Title       string    `gorm:"not null"`
	Description string
	Status      string    `gorm:"not null"`
	CreatedAt   time.Time
	UpdatedAt   time.Time
}

// TableName specifies the table name
func (TaskModel) TableName() string {
	return "tasks"
}

// ToEntity converts the model to a domain entity
func (m *TaskModel) ToEntity() (*entities.Task, error) {
	id, err := valueobjects.TaskIDFromString(m.ID.String())
	if err != nil {
		return nil, err
	}

	status, err := valueobjects.NewTaskStatus(m.Status)
	if err != nil {
		return nil, err
	}

	return entities.ReconstructTask(
		id,
		m.Title,
		m.Description,
		status,
		m.CreatedAt,
		m.UpdatedAt,
	), nil
}

// FromEntity converts a domain entity to a model
func FromEntity(task *entities.Task) (*TaskModel, error) {
	id, err := uuid.Parse(task.ID().String())
	if err != nil {
		return nil, err
	}

	return &TaskModel{
		ID:          id,
		Title:       task.Title(),
		Description: task.Description(),
		Status:      task.Status().String(),
		CreatedAt:   task.CreatedAt(),
		UpdatedAt:   task.UpdatedAt(),
	}, nil
}
