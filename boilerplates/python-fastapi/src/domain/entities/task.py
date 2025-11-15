"""Task entity - Core business object with identity and lifecycle."""

from datetime import datetime
from typing import Optional
from uuid import UUID

from ..value_objects.task_id import TaskId
from ..value_objects.task_status import TaskStatus


class Task:
    """
    Task entity representing a business task with identity and lifecycle.
    
    This is a rich domain entity that encapsulates business rules and invariants.
    """

    def __init__(
        self,
        task_id: TaskId,
        title: str,
        description: Optional[str] = None,
        status: TaskStatus = TaskStatus.PENDING,
        created_at: Optional[datetime] = None,
        updated_at: Optional[datetime] = None,
    ):
        """
        Initialize a Task entity.
        
        Args:
            task_id: Unique identifier for the task
            title: Task title (required, non-empty)
            description: Optional task description
            status: Current status of the task
            created_at: Timestamp when task was created
            updated_at: Timestamp when task was last updated
            
        Raises:
            ValueError: If title is empty or invalid
        """
        self._validate_title(title)
        
        self._id = task_id
        self._title = title
        self._description = description
        self._status = status
        self._created_at = created_at or datetime.utcnow()
        self._updated_at = updated_at or datetime.utcnow()

    @property
    def id(self) -> TaskId:
        """Get task ID."""
        return self._id

    @property
    def title(self) -> str:
        """Get task title."""
        return self._title

    @property
    def description(self) -> Optional[str]:
        """Get task description."""
        return self._description

    @property
    def status(self) -> TaskStatus:
        """Get task status."""
        return self._status

    @property
    def created_at(self) -> datetime:
        """Get creation timestamp."""
        return self._created_at

    @property
    def updated_at(self) -> datetime:
        """Get last update timestamp."""
        return self._updated_at

    @property
    def is_completed(self) -> bool:
        """Check if task is completed."""
        return self._status == TaskStatus.COMPLETED

    def update_title(self, title: str) -> None:
        """
        Update task title.
        
        Args:
            title: New title
            
        Raises:
            ValueError: If title is empty or invalid
        """
        self._validate_title(title)
        self._title = title
        self._mark_updated()

    def update_description(self, description: Optional[str]) -> None:
        """
        Update task description.
        
        Args:
            description: New description
        """
        self._description = description
        self._mark_updated()

    def mark_as_completed(self) -> None:
        """Mark task as completed."""
        if self._status == TaskStatus.COMPLETED:
            return  # Already completed
        
        self._status = TaskStatus.COMPLETED
        self._mark_updated()

    def mark_as_pending(self) -> None:
        """Mark task as pending."""
        if self._status == TaskStatus.PENDING:
            return  # Already pending
        
        self._status = TaskStatus.PENDING
        self._mark_updated()

    def mark_as_in_progress(self) -> None:
        """Mark task as in progress."""
        if self._status == TaskStatus.IN_PROGRESS:
            return  # Already in progress
        
        self._status = TaskStatus.IN_PROGRESS
        self._mark_updated()

    def _mark_updated(self) -> None:
        """Update the updated_at timestamp."""
        self._updated_at = datetime.utcnow()

    @staticmethod
    def _validate_title(title: str) -> None:
        """
        Validate task title.
        
        Args:
            title: Title to validate
            
        Raises:
            ValueError: If title is invalid
        """
        if not title or not title.strip():
            raise ValueError("Task title cannot be empty")
        
        if len(title) > 200:
            raise ValueError("Task title cannot exceed 200 characters")

    def __eq__(self, other: object) -> bool:
        """
        Compare tasks by identity (ID).
        
        Args:
            other: Object to compare with
            
        Returns:
            True if tasks have the same ID
        """
        if not isinstance(other, Task):
            return False
        return self._id == other._id

    def __hash__(self) -> int:
        """
        Hash task by ID.
        
        Returns:
            Hash of task ID
        """
        return hash(self._id)

    def __repr__(self) -> str:
        """String representation of task."""
        return (
            f"Task(id={self._id.value}, title='{self._title}', "
            f"status={self._status.value})"
        )
