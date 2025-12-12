package persistence

import (
	"errors"

	"github.com/example/go-echo/internal/domain/entities"
	"github.com/example/go-echo/internal/domain/repositories"
	"github.com/example/go-echo/internal/domain/valueobjects"
	"gorm.io/gorm"
)

// GormTaskRepository implements TaskRepository using GORM
type GormTaskRepository struct {
	db *gorm.DB
}

// NewGormTaskRepository creates a new GORM repository
func NewGormTaskRepository(db *gorm.DB) repositories.TaskRepository {
	return &GormTaskRepository{db: db}
}

// Save persists a task
func (r *GormTaskRepository) Save(task *entities.Task) error {
	model := FromEntity(task)
	return r.db.Save(model).Error
}

// FindByID retrieves a task by ID
func (r *GormTaskRepository) FindByID(id valueobjects.TaskID) (*entities.Task, error) {
	var model TaskModel
	err := r.db.Where("id = ?", id.Value()).First(&model).Error
	if err != nil {
		if errors.Is(err, gorm.ErrRecordNotFound) {
			return nil, errors.New("task not found")
		}
		return nil, err
	}
	return model.ToEntity(), nil
}

// FindAll retrieves all tasks
func (r *GormTaskRepository) FindAll() ([]*entities.Task, error) {
	var models []TaskModel
	if err := r.db.Order("created_at DESC").Find(&models).Error; err != nil {
		return nil, err
	}

	tasks := make([]*entities.Task, len(models))
	for i, model := range models {
		tasks[i] = model.ToEntity()
	}
	return tasks, nil
}

// Delete removes a task
func (r *GormTaskRepository) Delete(id valueobjects.TaskID) error {
	result := r.db.Where("id = ?", id.Value()).Delete(&TaskModel{})
	if result.Error != nil {
		return result.Error
	}
	if result.RowsAffected == 0 {
		return errors.New("task not found")
	}
	return nil
}
