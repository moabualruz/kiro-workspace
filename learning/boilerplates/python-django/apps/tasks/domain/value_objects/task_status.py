"""TaskStatus value object."""
from enum import Enum


class TaskStatus(str, Enum):
    """
    Task status enumeration.
    
    Represents the possible states of a task.
    """
    
    PENDING = "pending"
    COMPLETED = "completed"
    
    def __str__(self) -> str:
        """String representation."""
        return self.value
    
    @classmethod
    def from_string(cls, value: str) -> 'TaskStatus':
        """
        Create TaskStatus from string.
        
        Args:
            value: String representation of status
            
        Returns:
            TaskStatus instance
            
        Raises:
            ValueError: If value is not a valid status
        """
        try:
            return cls(value.lower())
        except ValueError:
            raise ValueError(f"Invalid task status: {value}. Must be 'pending' or 'completed'")
