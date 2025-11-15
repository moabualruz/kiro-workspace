package usecases

import (
	"github.com/example/go-echo/internal/application/dto"
	"github.com/example/go-echo/internal/domain/repositories"
)

// ListTasksUseCase handles listing all tasks
type ListTasksUseCase struct {
	repo repositories.TaskRepository
}

// NewListTasksUseCase creates a new use case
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
		responses[i] = dto.TaskResponse{
			ID:          task.ID().String(),
			Title:       task.Title(),
			Description: task.Description(),
			Status:      task.Status().String(),
			CreatedAt:   dto.FormatTime(task.CreatedAt()),
			UpdatedAt:   dto.FormatTime(task.UpdatedAt()),
		}
	}

	return responses, nil
}
