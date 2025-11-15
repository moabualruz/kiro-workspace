"""Get task use case."""
from typing import Optional

from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.repositories.task_repository import TaskRepository
from apps.tasks.application.dtos.task_dto import TaskDTO


class GetTaskUseCase:
    """
    Use case for retrieving a task by ID.
    """
    
    def __init__(self, repository: TaskRepository):
        """
        Initialize use case.
        
        Args:
            repository: Task repository implementation
        """
        self.repository = repository
    
    def execute(self, task_id: int) -> Optional[TaskDTO]:
        """
        Execute the use case.
        
        Args:
            task_id: Task identifier
            
        Returns:
            Task DTO if found, None otherwise
        """
        task = self.repository.find_by_id(TaskId(value=task_id))
        
        if task is None:
            return None
        
        return TaskDTO.from_entity(task)
