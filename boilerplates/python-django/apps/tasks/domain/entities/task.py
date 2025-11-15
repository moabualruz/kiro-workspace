"""Task entity - core business logic."""
from dataclasses import dataclass
from datetime import datetime
from typing import Optional

from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.value_objects.task_status import TaskStatus


@dataclass
class Task:
    """
    Task entity representing a task in the domain.
    
    This is a pure domain entity with no dependencies on Django or database.
    """
    
    id: TaskId
    title: str
    description: str
    status: TaskStatus
    created_at: datetime
    updated_at: datetime
    
    def __post_init__(self):
        """Validate task after initialization."""
        self.validate()
    
    def validate(self) -> None:
        """
        Validate task business rules.
        
        Raises:
            ValueError: If validation fails
        """
        if not self.title or len(self.title.strip()) == 0:
            raise ValueError("Task title cannot be empty")
        
        if len(self.title) > 200:
            raise ValueError("Task title cannot exceed 200 characters")
        
        if self.description and len(self.description) > 1000:
            raise ValueError("Task description cannot exceed 1000 characters")
    
    def mark_as_completed(self) -> None:
        """Mark the task as completed."""
        self.status = TaskStatus.COMPLETED
        self.updated_at = datetime.now()
    
    def mark_as_pending(self) -> None:
        """Mark the task as pending."""
        self.status = TaskStatus.PENDING
        self.updated_at = datetime.now()
    
    def update_details(self, title: Optional[str] = None, description: Optional[str] = None) -> None:
        """
        Update task details.
        
        Args:
            title: New title (optional)
            description: New description (optional)
        """
        if title is not None:
            self.title = title
        
        if description is not None:
            self.description = description
        
        self.updated_at = datetime.now()
        self.validate()
    
    def is_completed(self) -> bool:
        """Check if task is completed."""
        return self.status == TaskStatus.COMPLETED
