"""Task repository interface (port)."""
from abc import ABC, abstractmethod
from typing import List, Optional

from apps.tasks.domain.entities.task import Task
from apps.tasks.domain.value_objects.task_id import TaskId


class TaskRepository(ABC):
    """
    Task repository interface.
    
    Defines the contract for task data access without implementation details.
    This is a port in hexagonal architecture.
    """
    
    @abstractmethod
    def save(self, task: Task) -> Task:
        """
        Save a task.
        
        Args:
            task: Task entity to save
            
        Returns:
            Saved task with updated ID if new
        """
        pass
    
    @abstractmethod
    def find_by_id(self, task_id: TaskId) -> Optional[Task]:
        """
        Find a task by ID.
        
        Args:
            task_id: Task identifier
            
        Returns:
            Task if found, None otherwise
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
        Delete a task.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if deleted, False if not found
        """
        pass
    
    @abstractmethod
    def exists(self, task_id: TaskId) -> bool:
        """
        Check if a task exists.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if exists, False otherwise
        """
        pass
