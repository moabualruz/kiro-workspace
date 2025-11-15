package valueobjects

import "github.com/google/uuid"

// TaskID represents a unique task identifier
type TaskID struct {
	value uuid.UUID
}

// NewTaskID generates a new task ID
func NewTaskID() TaskID {
	return TaskID{value: uuid.New()}
}

// TaskIDFromString creates a TaskID from a string
func TaskIDFromString(s string) (TaskID, error) {
	id, err := uuid.Parse(s)
	if err != nil {
		return TaskID{}, err
	}
	return TaskID{value: id}, nil
}

// TaskIDFromUUID creates a TaskID from a UUID
func TaskIDFromUUID(id uuid.UUID) TaskID {
	return TaskID{value: id}
}

// String returns the string representation
func (t TaskID) String() string {
	return t.value.String()
}

// UUID returns the underlying UUID
func (t TaskID) UUID() uuid.UUID {
	return t.value
}
