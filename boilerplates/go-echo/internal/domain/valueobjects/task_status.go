package valueobjects

// TaskStatus represents the status of a task
type TaskStatus string

const (
	StatusPending   TaskStatus = "pending"
	StatusCompleted TaskStatus = "completed"
)

// CanTransitionTo checks if a status transition is valid
func (s TaskStatus) CanTransitionTo(target TaskStatus) bool {
	switch s {
	case StatusPending:
		return target == StatusCompleted
	case StatusCompleted:
		return false // Completed tasks cannot transition
	default:
		return false
	}
}

// String returns the string representation
func (s TaskStatus) String() string {
	return string(s)
}
