"""List tasks use case."""
from typing import List

from apps.tasks.domain.repositories.task_repository import TaskRepository
from apps.tasks.application.dtos.task_dto import TaskDTO


class ListTasksUseCase:
    """
    Use case for listing all tasks.
    """
    
    def __init__(self, repository: TaskRepository):
        """
        Initialize use case.
        
        Args:
            repository: Task repository implementation
        """
        self.repository = repository
    
    def execute(self) -> List[TaskDTO]:
        """
        Execute the use case.
        
        Returns:
            List of task DTOs
        """
        tasks = self.repository.find_all()
        return [TaskDTO.from_entity(task) for task in tasks]
