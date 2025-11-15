package usecases

import (
	"errors"

	"github.com/example/go-echo/internal/application/dto"
	"github.com/example/go-echo/internal/domain/repositories"
	"github.com/example/go-echo/internal/domain/valueobjects"
)

// CompleteTaskUseCase handles marking a task as completed
type CompleteTaskUseCase struct {
	repo repositories.TaskRepository
}

// NewCompleteTaskUseCase creates a new use case
func NewCompleteTaskUseCase(repo repositories.TaskRepository) *CompleteTaskUseCase {
	return &CompleteTaskUseCase{repo: repo}
}

// Execute marks a task as completed
func (uc *CompleteTaskUseCase) Execute(id valueobjects.TaskID) (*dto.TaskResponse, error) {
	task, err := uc.repo.FindByID(id)
	if err != nil {
		return nil, errors.New("task not found")
	}

	if err := task.Complete(); err != nil {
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
