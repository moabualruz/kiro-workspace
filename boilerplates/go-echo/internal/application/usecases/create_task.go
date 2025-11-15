package usecases

import (
	"github.com/example/go-echo/internal/application/dto"
	"github.com/example/go-echo/internal/domain/entities"
	"github.com/example/go-echo/internal/domain/repositories"
)

// CreateTaskUseCase handles task creation
type CreateTaskUseCase struct {
	repo repositories.TaskRepository
}

// NewCreateTaskUseCase creates a new use case
func NewCreateTaskUseCase(repo repositories.TaskRepository) *CreateTaskUseCase {
	return &CreateTaskUseCase{repo: repo}
}

// Execute creates a new task
func (uc *CreateTaskUseCase) Execute(req dto.CreateTaskRequest) (*dto.TaskResponse, error) {
	task, err := entities.NewTask(req.Title, req.Description)
	if err != nil {
		return nil, err
	}

	if err := uc.repo.Save(task); err != nil {
		return nil, err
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
