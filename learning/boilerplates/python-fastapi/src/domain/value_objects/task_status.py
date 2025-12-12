"""TaskStatus value object - Represents the status of a task."""

from enum import Enum


class TaskStatus(str, Enum):
    """
    Value object representing task status.
    
    Inherits from str to make it JSON serializable.
    """

    PENDING = "pending"
    IN_PROGRESS = "in_progress"
    COMPLETED = "completed"

    def __str__(self) -> str:
        """String representation of status."""
        return self.value

    def __repr__(self) -> str:
        """Detailed string representation."""
        return f"TaskStatus.{self.name}"
