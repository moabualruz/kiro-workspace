"""Data Transfer Objects for Task."""
from dataclasses import dataclass
from datetime import datetime
from typing import Optional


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
class TaskResponseDTO:
    """DTO for task response."""
    
    id: int
    title: str
    description: str
    completed: bool
    created_at: datetime
    updated_at: datetime
    
    def to_dict(self) -> dict:
        """Convert to dictionary for JSON serialization."""
        return {
            "id": self.id,
            "title": self.title,
            "description": self.description,
            "completed": self.completed,
            "created_at": self.created_at.isoformat(),
            "updated_at": self.updated_at.isoformat(),
        }
