package usecases

import (
	"github.com/example/go-fiber/internal/domain/repositories"
	"github.com/example/go-fiber/internal/domain/valueobjects"
)

// DeleteTaskUseCase handles task deletion
type DeleteTaskUseCase struct {
	repo repositories.TaskRepository
}

// NewDeleteTaskUseCase creates a new use case
func NewDeleteTaskUseCase(repo repositories.TaskRepository) *DeleteTaskUseCase {
	return &DeleteTaskUseCase{repo: repo}
}

// Execute deletes a task
func (uc *DeleteTaskUseCase) Execute(id valueobjects.TaskID) error {
	// Check if task exists
	_, err := uc.repo.FindByID(id)
	if err != nil {
		return err
	}

	return uc.repo.Delete(id)
}
