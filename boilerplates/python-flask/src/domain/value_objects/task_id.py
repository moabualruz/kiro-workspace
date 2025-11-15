"""Task ID value object."""
from dataclasses import dataclass


@dataclass(frozen=True)
class TaskId:
    """
    Value object representing a Task identifier.
    
    Immutable and validated on creation.
    """
    
    value: int
    
    def __post_init__(self) -> None:
        """Validate the task ID after initialization."""
        if not isinstance(self.value, int):
            raise ValueError("Task ID must be an integer")
        if self.value <= 0:
            raise ValueError("Task ID must be positive")
    
    def __str__(self) -> str:
        """String representation of the task ID."""
        return str(self.value)
    
    def __int__(self) -> int:
        """Integer representation of the task ID."""
        return self.value
