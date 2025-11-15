package repositories

import (
	"github.com/example/go-echo/internal/domain/entities"
	"github.com/example/go-echo/internal/domain/valueobjects"
)

// TaskRepository defines the interface for task persistence
type TaskRepository interface {
	Save(task *entities.Task) error
	FindByID(id valueobjects.TaskID) (*entities.Task, error)
	FindAll() ([]*entities.Task, error)
	Delete(id valueobjects.TaskID) error
}
