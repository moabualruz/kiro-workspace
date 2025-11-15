package usecases

import (
	"errors"

	"github.com/example/go-echo/internal/application/dto"
	"github.com/example/go-echo/internal/domain/repositories"
	"github.com/example/go-echo/internal/domain/valueobjects"
)

// GetTaskUseCase handles retrieving a single task
type GetTaskUseCase struct {
	repo repositories.TaskRepository
}

// NewGetTaskUseCase creates a new use case
func NewGetTaskUseCase(repo repositories.TaskRepository) *GetTaskUseCase {
	return &GetTaskUseCase{repo: repo}
}

// Execute retrieves a task by ID
func (uc *GetTaskUseCase) Execute(id valueobjects.TaskID) (*dto.TaskResponse, error) {
	task, err := uc.repo.FindByID(id)
	if err != nil {
		return nil, errors.New("task not found")
	}

	return &dto.TaskResponse{
		ID:          task.ID().String(),
		Title:       task.Title(),
		Description: task.Description(),
		Status:      task.Status().String(),
		CreatedAt:   dto.FormatTime(task.CreatedAt()),
		UpdatedAt:   dto.FormatTime(task.UpdatedAt()),
	}, nil
}
