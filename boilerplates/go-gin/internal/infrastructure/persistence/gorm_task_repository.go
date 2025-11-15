package persistence

import (
	"errors"
	"time"

	"github.com/example/go-gin/internal/domain/entities"
	"github.com/example/go-gin/internal/domain/valueobjects"
	"github.com/google/uuid"
	"gorm.io/gorm"
)

// TaskModel represents the database model
type TaskModel struct {
	ID          uuid.UUID `gorm:"type:uuid;primaryKey"`
	Title       string    `gorm:"type:varchar(200);not null"`
	Description *string   `gorm:"type:text"`
	Status      string    `gorm:"type:varchar(20);not null"`
	CreatedAt   time.Time
	UpdatedAt   time.Time
}

// TableName specifies the table name
func (TaskModel) TableName() string {
	return "tasks"
}

// GormTaskRepository implements TaskRepository using GORM
type GormTaskRepository struct {
	db *gorm.DB
}

// NewGormTaskRepository creates a new repository instance
func NewGormTaskRepository(db *gorm.DB) *GormTaskRepository {
	return &GormTaskRepository{db: db}
}

// Save persists a task
func (r *GormTaskRepository) Save(task *entities.Task) error {
	model := TaskModel{
		ID:          task.ID().UUID(),
		Title:       task.Title(),
		Description: task.Description(),
		Status:      task.Status().String(),
		CreatedAt:   task.CreatedAt(),
		UpdatedAt:   task.UpdatedAt(),
	}

	return r.db.Save(&model).Error
}

// FindByID retrieves a task by ID
func (r *GormTaskRepository) FindByID(id valueobjects.TaskID) (*entities.Task, error) {
	var model TaskModel
	if err := r.db.First(&model, "id = ?", id.UUID()).Error; err != nil {
		if errors.Is(err, gorm.ErrRecordNotFound) {
			return nil, errors.New("task not found")
		}
		return nil, err
	}

	return entities.Reconstruct(
		valueobjects.TaskIDFromUUID(model.ID),
		model.Title,
		model.Description,
		valueobjects.TaskStatus(model.Status),
		model.CreatedAt,
		model.UpdatedAt,
	), nil
}

// FindAll retrieves all tasks
func (r *GormTaskRepository) FindAll() ([]*entities.Task, error) {
	var models []TaskModel
	if err := r.db.Order("created_at DESC").Find(&models).Error; err != nil {
		return nil, err
	}

	tasks := make([]*entities.Task, len(models))
	for i, model := range models {
		tasks[i] = entities.Reconstruct(
			valueobjects.TaskIDFromUUID(model.ID),
			model.Title,
			model.Description,
			valueobjects.TaskStatus(model.Status),
			model.CreatedAt,
			model.UpdatedAt,
		)
	}

	return tasks, nil
}

// DeleteByID deletes a task
func (r *GormTaskRepository) DeleteByID(id valueobjects.TaskID) error {
	result := r.db.Delete(&TaskModel{}, "id = ?", id.UUID())
	if result.Error != nil {
		return result.Error
	}
	if result.RowsAffected == 0 {
		return errors.New("task not found")
	}
	return nil
}
