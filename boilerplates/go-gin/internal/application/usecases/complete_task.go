package usecases

import (
	"github.com/example/go-gin/internal/application/dto"
	"github.com/example/go-gin/internal/domain/repositories"
	"github.com/example/go-gin/internal/domain/valueobjects"
)

// CompleteTaskUseCase handles marking a task as completed
type CompleteTaskUseCase struct {
	repo repositories.TaskRepository
}

// NewCompleteTaskUseCase creates a new use case instance
func NewCompleteTaskUseCase(repo repositories.TaskRepository) *CompleteTaskUseCase {
	return &CompleteTaskUseCase{repo: repo}
}

// Execute marks a task as completed
func (uc *CompleteTaskUseCase) Execute(id valueobjects.TaskID) (dto.TaskResponse, error) {
	task, err := uc.repo.FindByID(id)
	if err != nil {
		return dto.TaskResponse{}, err
	}

	if err := task.Complete(); err != nil {
		return dto.TaskResponse{}, err
	}

	if err := uc.repo.Save(task); err != nil {
		return dto.TaskResponse{}, err
	}

	return dto.ToTaskResponse(task), nil
}
