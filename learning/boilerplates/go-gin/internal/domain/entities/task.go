package entities

import (
	"errors"
	"time"

	"github.com/example/go-gin/internal/domain/valueobjects"
)

var (
	ErrBlankTitle          = errors.New("task title cannot be blank")
	ErrTitleTooLong        = errors.New("task title cannot exceed 200 characters")
	ErrDescriptionTooLong  = errors.New("task description cannot exceed 1000 characters")
	ErrInvalidTransition   = errors.New("invalid status transition")
	ErrCannotUpdate        = errors.New("cannot update task with current status")
)

// Task entity representing a unit of work
type Task struct {
	id          valueobjects.TaskID
	title       string
	description *string
	status      valueobjects.TaskStatus
	createdAt   time.Time
	updatedAt   time.Time
}

// NewTask creates a new task with validation
func NewTask(title string, description *string) (*Task, error) {
	if err := validateTitle(title); err != nil {
		return nil, err
	}
	if err := validateDescription(description); err != nil {
		return nil, err
	}

	now := time.Now()
	return &Task{
		id:          valueobjects.NewTaskID(),
		title:       title,
		description: description,
		status:      valueobjects.StatusPending,
		createdAt:   now,
		updatedAt:   now,
	}, nil
}

// Complete marks the task as completed
func (t *Task) Complete() error {
	if !t.status.CanTransitionTo(valueobjects.StatusCompleted) {
		return ErrInvalidTransition
	}
	t.status = valueobjects.StatusCompleted
	t.updatedAt = time.Now()
	return nil
}

func validateTitle(title string) error {
	if len(title) == 0 || len(title) > 200 {
		if len(title) == 0 {
			return ErrBlankTitle
		}
		return ErrTitleTooLong
	}
	return nil
}

func validateDescription(description *string) error {
	if description != nil && len(*description) > 1000 {
		return ErrDescriptionTooLong
	}
	return nil
}

// Getters
func (t *Task) ID() valueobjects.TaskID           { return t.id }
func (t *Task) Title() string                     { return t.title }
func (t *Task) Description() *string              { return t.description }
func (t *Task) Status() valueobjects.TaskStatus   { return t.status }
func (t *Task) CreatedAt() time.Time              { return t.createdAt }
func (t *Task) UpdatedAt() time.Time              { return t.updatedAt }

// Reconstruct creates a task from stored data
func Reconstruct(id valueobjects.TaskID, title string, description *string, status valueobjects.TaskStatus, createdAt, updatedAt time.Time) *Task {
	return &Task{
		id:          id,
		title:       title,
		description: description,
		status:      status,
		createdAt:   createdAt,
		updatedAt:   updatedAt,
	}
}
