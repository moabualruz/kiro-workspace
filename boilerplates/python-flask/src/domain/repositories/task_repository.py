"""Task repository interface (port)."""
from abc import ABC, abstractmethod
from typing import List, Optional

from ..entities.task import Task
from ..value_objects.task_id import TaskId


class TaskRepository(ABC):
    """
    Repository interface for Task entity.
    
    This is a port in hexagonal architecture - it defines what operations
    are needed without specifying how they're implemented.
    """
    
    @abstractmethod
    def save(self, task: Task) -> Task:
        """
        Save a task (create or update).
        
        Args:
            task: The task to save
            
        Returns:
            The saved task with ID assigned
        """
        pass
    
    @abstractmethod
    def find_by_id(self, task_id: TaskId) -> Optional[Task]:
        """
        Find a task by its ID.
        
        Args:
            task_id: The ID of the task to find
            
        Returns:
            The task if found, None otherwise
        """
        pass
    
    @abstractmethod
    def find_all(self) -> List[Task]:
        """
        Find all tasks.
        
        Returns:
            List of all tasks
        """
        pass
    
    @abstractmethod
    def delete(self, task_id: TaskId) -> bool:
        """
        Delete a task by its ID.
        
        Args:
            task_id: The ID of the task to delete
            
        Returns:
            True if deleted, False if not found
        """
        pass
    
    @abstractmethod
    def exists(self, task_id: TaskId) -> bool:
        """
        Check if a task exists.
        
        Args:
            task_id: The ID of the task to check
            
        Returns:
            True if exists, False otherwise
        """
        pass
