package usecases

import (
	"github.com/example/go-gin/internal/application/dto"
	"github.com/example/go-gin/internal/domain/entities"
	"github.com/example/go-gin/internal/domain/repositories"
)

// CreateTaskUseCase handles task creation
type CreateTaskUseCase struct {
	repo repositories.TaskRepository
}

// NewCreateTaskUseCase creates a new use case instance
func NewCreateTaskUseCase(repo repositories.TaskRepository) *CreateTaskUseCase {
	return &CreateTaskUseCase{repo: repo}
}

// Execute creates a new task
func (uc *CreateTaskUseCase) Execute(req dto.CreateTaskRequest) (dto.TaskResponse, error) {
	task, err := entities.NewTask(req.Title, req.Description)
	if err != nil {
		return dto.TaskResponse{}, err
	}

	if err := uc.repo.Save(task); err != nil {
		return dto.TaskResponse{}, err
	}

	return dto.ToTaskResponse(task), nil
}
