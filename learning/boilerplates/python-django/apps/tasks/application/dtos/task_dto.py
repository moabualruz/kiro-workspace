"""Task Data Transfer Objects."""
from dataclasses import dataclass
from datetime import datetime
from typing import Optional

from apps.tasks.domain.entities.task import Task


@dataclass
class CreateTaskDTO:
    """DTO for creating a task."""
    
    title: str
    description: str


@dataclass
class UpdateTaskDTO:
    """DTO for updating a task."""
    
    title: Optional[str] = None
    description: Optional[str] = None
    completed: Optional[bool] = None


@dataclass
class TaskDTO:
    """DTO for task responses."""
    
    id: int
    title: str
    description: str
    status: str
    created_at: datetime
    updated_at: datetime
    
    @classmethod
    def from_entity(cls, task: Task) -> 'TaskDTO':
        """
        Create DTO from domain entity.
        
        Args:
            task: Task entity
            
        Returns:
            TaskDTO instance
        """
        return cls(
            id=task.id.value,
            title=task.title,
            description=task.description,
            status=task.status.value,
            created_at=task.created_at,
            updated_at=task.updated_at
        )
