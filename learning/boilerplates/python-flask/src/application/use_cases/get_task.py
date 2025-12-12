"""Get task use case."""
from typing import Optional

from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId
from ..dto.task_dto import TaskResponseDTO


class GetTaskUseCase:
    """Use case for retrieving a task by ID."""
    
    def __init__(self, task_repository: TaskRepository):
        """
        Initialize the use case.
        
        Args:
            task_repository: Repository for task persistence
        """
        self.task_repository = task_repository
    
    def execute(self, task_id: int) -> Optional[TaskResponseDTO]:
        """
        Execute the get task use case.
        
        Args:
            task_id: The ID of the task to retrieve
            
        Returns:
            TaskResponseDTO if found, None otherwise
        """
        # Find task
        task = self.task_repository.find_by_id(TaskId(task_id))
        
        if task is None:
            return None
        
        # Convert to response DTO
        return TaskResponseDTO(
            id=int(task.id.value),
            title=task.title,
            description=task.description,
            completed=task.completed,
            created_at=task.created_at,
            updated_at=task.updated_at,
        )
