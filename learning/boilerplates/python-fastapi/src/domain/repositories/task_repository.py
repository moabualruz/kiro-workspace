"""Task repository interface - Port for task persistence."""

from abc import ABC, abstractmethod
from typing import List, Optional

from ..entities.task import Task
from ..value_objects.task_id import TaskId


class TaskRepository(ABC):
    """
    Abstract repository interface for Task persistence.
    
    This is a port in hexagonal architecture - it defines what operations
    are needed without specifying how they're implemented.
    """

    @abstractmethod
    async def save(self, task: Task) -> Task:
        """
        Save a task (create or update).
        
        Args:
            task: Task entity to save
            
        Returns:
            Saved task entity
            
        Raises:
            RepositoryError: If save operation fails
        """
        pass

    @abstractmethod
    async def find_by_id(self, task_id: TaskId) -> Optional[Task]:
        """
        Find a task by its ID.
        
        Args:
            task_id: Task identifier
            
        Returns:
            Task entity if found, None otherwise
            
        Raises:
            RepositoryError: If query fails
        """
        pass

    @abstractmethod
    async def find_all(self) -> List[Task]:
        """
        Retrieve all tasks.
        
        Returns:
            List of all task entities
            
        Raises:
            RepositoryError: If query fails
        """
        pass

    @abstractmethod
    async def delete(self, task_id: TaskId) -> bool:
        """
        Delete a task by its ID.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if task was deleted, False if not found
            
        Raises:
            RepositoryError: If delete operation fails
        """
        pass

    @abstractmethod
    async def exists(self, task_id: TaskId) -> bool:
        """
        Check if a task exists.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if task exists, False otherwise
            
        Raises:
            RepositoryError: If query fails
        """
        pass
