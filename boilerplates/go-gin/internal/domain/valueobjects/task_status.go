package valueobjects

// TaskStatus represents the status of a task
type TaskStatus string

const (
	StatusPending    TaskStatus = "PENDING"
	StatusInProgress TaskStatus = "IN_PROGRESS"
	StatusCompleted  TaskStatus = "COMPLETED"
	StatusCancelled  TaskStatus = "CANCELLED"
)

// CanTransitionTo checks if a status transition is valid
func (s TaskStatus) CanTransitionTo(newStatus TaskStatus) bool {
	switch s {
	case StatusPending:
		return newStatus == StatusInProgress || newStatus == StatusCancelled
	case StatusInProgress:
		return newStatus == StatusCompleted || newStatus == StatusCancelled
	case StatusCompleted, StatusCancelled:
		return false
	default:
		return false
	}
}

// String returns the string representation
func (s TaskStatus) String() string {
	return string(s)
}
