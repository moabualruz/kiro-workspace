package entities

import (
	"errors"
	"time"

	"github.com/example/go-fiber/internal/domain/valueobjects"
)

// Task represents a task entity in the domain
type Task struct {
	id          valueobjects.TaskID
	title       string
	description string
	status      valueobjects.TaskStatus
	createdAt   time.Time
	updatedAt   time.Time
}

// NewTask creates a new task
func NewTask(title, description string) (*Task, error) {
	if title == "" {
		return nil, errors.New("title cannot be empty")
	}

	return &Task{
		id:          valueobjects.NewTaskID(),
		title:       title,
		description: description,
		status:      valueobjects.TaskStatusPending,
		createdAt:   time.Now(),
		updatedAt:   time.Now(),
	}, nil
}

// ReconstructTask reconstructs a task from persistence
func ReconstructTask(
	id valueobjects.TaskID,
	title, description string,
	status valueobjects.TaskStatus,
	createdAt, updatedAt time.Time,
) *Task {
	return &Task{
		id:          id,
		title:       title,
		description: description,
		status:      status,
		createdAt:   createdAt,
		updatedAt:   updatedAt,
	}
}

// Complete marks the task as completed
func (t *Task) Complete() error {
	if t.status.IsCompleted() {
		return errors.New("task is already completed")
	}
	t.status = valueobjects.TaskStatusCompleted
	t.updatedAt = time.Now()
	return nil
}

// UpdateTitle updates the task title
func (t *Task) UpdateTitle(title string) error {
	if title == "" {
		return errors.New("title cannot be empty")
	}
	t.title = title
	t.updatedAt = time.Now()
	return nil
}

// UpdateDescription updates the task description
func (t *Task) UpdateDescription(description string) {
	t.description = description
	t.updatedAt = time.Now()
}

// Getters
func (t *Task) ID() valueobjects.TaskID       { return t.id }
func (t *Task) Title() string                 { return t.title }
func (t *Task) Description() string           { return t.description }
func (t *Task) Status() valueobjects.TaskStatus { return t.status }
func (t *Task) CreatedAt() time.Time          { return t.createdAt }
func (t *Task) UpdatedAt() time.Time          { return t.updatedAt }
