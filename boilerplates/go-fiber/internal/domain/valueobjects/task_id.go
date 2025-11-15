package valueobjects

import (
	"errors"

	"github.com/google/uuid"
)

// TaskID represents a unique identifier for a task
type TaskID struct {
	value uuid.UUID
}

// NewTaskID creates a new TaskID
func NewTaskID() TaskID {
	return TaskID{value: uuid.New()}
}

// TaskIDFromString creates a TaskID from a string
func TaskIDFromString(s string) (TaskID, error) {
	id, err := uuid.Parse(s)
	if err != nil {
		return TaskID{}, errors.New("invalid task ID format")
	}
	return TaskID{value: id}, nil
}

// String returns the string representation
func (t TaskID) String() string {
	return t.value.String()
}

// Equals checks if two TaskIDs are equal
func (t TaskID) Equals(other TaskID) bool {
	return t.value == other.value
}

// IsZero checks if the TaskID is zero value
func (t TaskID) IsZero() bool {
	return t.value == uuid.Nil
}
