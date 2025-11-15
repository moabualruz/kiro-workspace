"""Task entity with business logic."""
from dataclasses import dataclass, field
from datetime import datetime
from typing import Optional

from ..value_objects.task_id import TaskId


@dataclass
class Task:
    """
    Task entity representing a task in the domain.
    
    Contains business logic and validation rules.
    """
    
    title: str
    description: str
    completed: bool = False
    id: Optional[TaskId] = None
    created_at: datetime = field(default_factory=datetime.utcnow)
    updated_at: datetime = field(default_factory=datetime.utcnow)
    
    def __post_init__(self) -> None:
        """Validate the task after initialization."""
        self.validate()
    
    def validate(self) -> None:
        """
        Validate task business rules.
        
        Raises:
            ValueError: If validation fails
        """
        if not self.title or not self.title.strip():
            raise ValueError("Task title cannot be empty")
        
        if len(self.title) > 200:
            raise ValueError("Task title cannot exceed 200 characters")
        
        if self.description and len(self.description) > 1000:
            raise ValueError("Task description cannot exceed 1000 characters")
    
    def mark_as_completed(self) -> None:
        """Mark the task as completed."""
        if self.completed:
            raise ValueError("Task is already completed")
        
        self.completed = True
        self.updated_at = datetime.utcnow()
    
    def mark_as_incomplete(self) -> None:
        """Mark the task as incomplete."""
        if not self.completed:
            raise ValueError("Task is already incomplete")
        
        self.completed = False
        self.updated_at = datetime.utcnow()
    
    def update_title(self, new_title: str) -> None:
        """
        Update the task title.
        
        Args:
            new_title: The new title for the task
            
        Raises:
            ValueError: If the new title is invalid
        """
        if not new_title or not new_title.strip():
            raise ValueError("Task title cannot be empty")
        
        if len(new_title) > 200:
            raise ValueError("Task title cannot exceed 200 characters")
        
        self.title = new_title.strip()
        self.updated_at = datetime.utcnow()
    
    def update_description(self, new_description: str) -> None:
        """
        Update the task description.
        
        Args:
            new_description: The new description for the task
            
        Raises:
            ValueError: If the new description is invalid
        """
        if new_description and len(new_description) > 1000:
            raise ValueError("Task description cannot exceed 1000 characters")
        
        self.description = new_description
        self.updated_at = datetime.utcnow()
    
    def __eq__(self, other: object) -> bool:
        """Check equality based on ID."""
        if not isinstance(other, Task):
            return False
        
        if self.id is None or other.id is None:
            return False
        
        return self.id == other.id
    
    def __hash__(self) -> int:
        """Hash based on ID."""
        if self.id is None:
            return hash(id(self))
        return hash(self.id)
