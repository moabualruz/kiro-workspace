package persistence

import (
	"errors"

	"github.com/example/go-fiber/internal/domain/entities"
	"github.com/example/go-fiber/internal/domain/repositories"
	"github.com/example/go-fiber/internal/domain/valueobjects"
	"github.com/google/uuid"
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
	model, err := FromEntity(task)
	if err != nil {
		return err
	}

	// Use Save which handles both insert and update
	return r.db.Save(model).Error
}

// FindByID retrieves a task by ID
func (r *GormTaskRepository) FindByID(id valueobjects.TaskID) (*entities.Task, error) {
	taskID, err := uuid.Parse(id.String())
	if err != nil {
		return nil, err
	}

	var model TaskModel
	if err := r.db.First(&model, "id = ?", taskID).Error; err != nil {
		if errors.Is(err, gorm.ErrRecordNotFound) {
			return nil, errors.New("task not found")
		}
		return nil, err
	}

	return model.ToEntity()
}

// FindAll retrieves all tasks
func (r *GormTaskRepository) FindAll() ([]*entities.Task, error) {
	var models []TaskModel
	if err := r.db.Find(&models).Error; err != nil {
		return nil, err
	}

	tasks := make([]*entities.Task, len(models))
	for i, model := range models {
		task, err := model.ToEntity()
		if err != nil {
			return nil, err
		}
		tasks[i] = task
	}

	return tasks, nil
}

// Delete removes a task
func (r *GormTaskRepository) Delete(id valueobjects.TaskID) error {
	taskID, err := uuid.Parse(id.String())
	if err != nil {
		return err
	}

	result := r.db.Delete(&TaskModel{}, "id = ?", taskID)
	if result.Error != nil {
		return result.Error
	}

	if result.RowsAffected == 0 {
		return errors.New("task not found")
	}

	return nil
}
