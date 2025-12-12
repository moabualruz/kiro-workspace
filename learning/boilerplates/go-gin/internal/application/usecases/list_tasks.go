package usecases

import (
	"github.com/example/go-gin/internal/application/dto"
	"github.com/example/go-gin/internal/domain/repositories"
)

// ListTasksUseCase handles listing all tasks
type ListTasksUseCase struct {
	repo repositories.TaskRepository
}

// NewListTasksUseCase creates a new use case instance
func NewListTasksUseCase(repo repositories.TaskRepository) *ListTasksUseCase {
	return &ListTasksUseCase{repo: repo}
}

// Execute retrieves all tasks
func (uc *ListTasksUseCase) Execute() ([]dto.TaskResponse, error) {
	tasks, err := uc.repo.FindAll()
	if err != nil {
		return nil, err
	}

	responses := make([]dto.TaskResponse, len(tasks))
	for i, task := range tasks {
		responses[i] = dto.ToTaskResponse(task)
	}

	return responses, nil
}
