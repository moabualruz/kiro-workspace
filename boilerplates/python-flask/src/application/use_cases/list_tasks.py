"""List tasks use case."""
from typing import List

from ...domain.repositories.task_repository import TaskRepository
from ..dto.task_dto import TaskResponseDTO


class ListTasksUseCase:
    """Use case for listing all tasks."""
    
    def __init__(self, task_repository: TaskRepository):
        """
        Initialize the use case.
        
        Args:
            task_repository: Repository for task persistence
        """
        self.task_repository = task_repository
    
    def execute(self) -> List[TaskResponseDTO]:
        """
        Execute the list tasks use case.
        
        Returns:
            List of TaskResponseDTO objects
        """
        # Get all tasks
        tasks = self.task_repository.find_all()
        
        # Convert to response DTOs
        return [
            TaskResponseDTO(
                id=int(task.id.value),
                title=task.title,
                description=task.description,
                completed=task.completed,
                created_at=task.created_at,
                updated_at=task.updated_at,
            )
            for task in tasks
        ]
