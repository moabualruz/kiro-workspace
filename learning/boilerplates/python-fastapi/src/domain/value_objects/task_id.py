"""TaskId value object - Unique identifier for tasks."""

from uuid import UUID, uuid4


class TaskId:
    """
    Value object representing a unique task identifier.
    
    Immutable and compared by value.
    """

    def __init__(self, value: UUID):
        """
        Initialize TaskId.
        
        Args:
            value: UUID value
            
        Raises:
            ValueError: If value is not a valid UUID
        """
        if not isinstance(value, UUID):
            raise ValueError("TaskId must be a UUID")
        
        self._value = value

    @classmethod
    def generate(cls) -> "TaskId":
        """
        Generate a new unique TaskId.
        
        Returns:
            New TaskId instance
        """
        return cls(uuid4())

    @classmethod
    def from_string(cls, value: str) -> "TaskId":
        """
        Create TaskId from string representation.
        
        Args:
            value: String representation of UUID
            
        Returns:
            TaskId instance
            
        Raises:
            ValueError: If string is not a valid UUID
        """
        try:
            return cls(UUID(value))
        except (ValueError, AttributeError) as e:
            raise ValueError(f"Invalid UUID string: {value}") from e

    @property
    def value(self) -> UUID:
        """Get the UUID value."""
        return self._value

    def __eq__(self, other: object) -> bool:
        """
        Compare TaskIds by value.
        
        Args:
            other: Object to compare with
            
        Returns:
            True if values are equal
        """
        if not isinstance(other, TaskId):
            return False
        return self._value == other._value

    def __hash__(self) -> int:
        """
        Hash TaskId by value.
        
        Returns:
            Hash of UUID value
        """
        return hash(self._value)

    def __str__(self) -> str:
        """String representation of TaskId."""
        return str(self._value)

    def __repr__(self) -> str:
        """Detailed string representation."""
        return f"TaskId({self._value})"
