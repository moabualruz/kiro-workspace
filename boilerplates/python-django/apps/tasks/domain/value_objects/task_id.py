"""TaskId value object."""
from dataclasses import dataclass


@dataclass(frozen=True)
class TaskId:
    """
    Task identifier value object.
    
    Immutable value object representing a task's unique identifier.
    """
    
    value: int
    
    def __post_init__(self):
        """Validate task ID."""
        if not isinstance(self.value, int):
            raise TypeError("Task ID must be an integer")
        
        if self.value <= 0:
            raise ValueError("Task ID must be positive")
    
    def __str__(self) -> str:
        """String representation."""
        return str(self.value)
    
    def __int__(self) -> int:
        """Integer representation."""
        return self.value
