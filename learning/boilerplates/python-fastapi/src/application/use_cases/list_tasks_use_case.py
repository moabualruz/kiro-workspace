"""List tasks use case."""

from typing import List

from ...domain.repositories.task_repository import TaskRepository
from ..dtos.task_dto import TaskResponseDTO


class ListTasksUseCase:
    """
    Use case for retrieving all tasks.
    """

    def __init__(self, task_repository: TaskRepository):
        """
        Initialize use case with dependencies.
        
        Args:
            task_repository: Repository for task persistence
        """
        self._repository = task_repository

    async def execute(self) -> List[TaskResponseDTO]:
        """
        Execute the list tasks use case.
        
        Returns:
            List of task response DTOs
            
        Raises:
            RepositoryError: If query fails
        """
        # Retrieve all entities
        tasks = await self._repository.find_all()

        # Convert to DTOs
        return [
            TaskResponseDTO(
                id=task.id.value,
                title=task.title,
                description=task.description,
                status=task.status.value,
                completed=task.is_completed,
                created_at=task.created_at,
                updated_at=task.updated_at,
            )
            for task in tasks
        ]
