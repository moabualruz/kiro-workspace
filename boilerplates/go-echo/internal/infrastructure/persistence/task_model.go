package persistence

import (
	"time"

	"github.com/example/go-echo/internal/domain/entities"
	"github.com/example/go-echo/internal/domain/valueobjects"
	"github.com/google/uuid"
)

// TaskModel represents the database model for tasks
type TaskModel struct {
	ID          uuid.UUID `gorm:"type:uuid;primaryKey"`
	Title       string    `gorm:"type:varchar(200);not null"`
	Description *string   `gorm:"type:varchar(1000)"`
	Status      string    `gorm:"type:varchar(20);not null"`
	CreatedAt   time.Time `gorm:"not null"`
	UpdatedAt   time.Time `gorm:"not null"`
}

// TableName specifies the table name
func (TaskModel) TableName() string {
	return "tasks"
}

// ToEntity converts a TaskModel to a domain entity
func (m *TaskModel) ToEntity() *entities.Task {
	taskID := valueobjects.TaskID{}
	taskID, _ = valueobjects.TaskIDFromString(m.ID.String())

	return entities.Reconstruct(
		taskID,
		m.Title,
		m.Description,
		valueobjects.TaskStatus(m.Status),
		m.CreatedAt,
		m.UpdatedAt,
	)
}

// FromEntity converts a domain entity to a TaskModel
func FromEntity(task *entities.Task) *TaskModel {
	return &TaskModel{
		ID:          task.ID().Value(),
		Title:       task.Title(),
		Description: task.Description(),
		Status:      task.Status().String(),
		CreatedAt:   task.CreatedAt(),
		UpdatedAt:   task.UpdatedAt(),
	}
}
