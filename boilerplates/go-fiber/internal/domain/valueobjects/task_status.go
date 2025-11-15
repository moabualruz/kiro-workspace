package valueobjects

import "errors"

// TaskStatus represents the status of a task
type TaskStatus string

const (
	TaskStatusPending   TaskStatus = "pending"
	TaskStatusCompleted TaskStatus = "completed"
)

// NewTaskStatus creates a new TaskStatus with validation
func NewTaskStatus(status string) (TaskStatus, error) {
	ts := TaskStatus(status)
	if !ts.IsValid() {
		return "", errors.New("invalid task status")
	}
	return ts, nil
}

// IsValid checks if the status is valid
func (ts TaskStatus) IsValid() bool {
	return ts == TaskStatusPending || ts == TaskStatusCompleted
}

// String returns the string representation
func (ts TaskStatus) String() string {
	return string(ts)
}

// IsPending checks if the status is pending
func (ts TaskStatus) IsPending() bool {
	return ts == TaskStatusPending
}

// IsCompleted checks if the status is completed
func (ts TaskStatus) IsCompleted() bool {
	return ts == TaskStatusCompleted
}
