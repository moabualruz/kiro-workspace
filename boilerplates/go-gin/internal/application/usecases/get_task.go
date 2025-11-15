package usecases

import (
	"github.com/example/go-gin/internal/application/dto"
	"github.com/example/go-gin/internal/domain/repositories"
	"github.com/example/go-gin/internal/domain/valueobjects"
)

// GetTaskUseCase handles retrieving a single task
type GetTaskUseCase struct {
	repo repositories.TaskRepository
}

// NewGetTaskUseCase creates a new use case instance
func NewGetTaskUseCase(repo repositories.TaskRepository) *GetTaskUseCase {
	return &GetTaskUseCase{repo: repo}
}

// Execute retrieves a task by ID
func (uc *GetTaskUseCase) Execute(id valueobjects.TaskID) (dto.TaskResponse, error) {
	task, err := uc.repo.FindByID(id)
	if err != nil {
		return dto.TaskResponse{}, err
	}

	return dto.ToTaskResponse(task), nil
}
