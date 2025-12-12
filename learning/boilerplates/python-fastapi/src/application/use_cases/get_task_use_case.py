"""Get task use case."""

from typing import Optional

from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId
from ..dtos.task_dto import TaskResponseDTO


class GetTaskUseCase:
    """
    Use case for retrieving a task by ID.
    """

    def __init__(self, task_repository: TaskRepository):
        """
        Initialize use case with dependencies.
        
        Args:
            task_repository: Repository for task persistence
        """
        self._repository = task_repository

    async def execute(self, task_id: str) -> Optional[TaskResponseDTO]:
        """
        Execute the get task use case.
        
        Args:
            task_id: Task identifier as string
            
        Returns:
            Task response DTO if found, None otherwise
            
        Raises:
            ValueError: If task_id is invalid
            RepositoryError: If query fails
        """
        # Convert string to TaskId value object
        task_id_vo = TaskId.from_string(task_id)

        # Retrieve entity
        task = await self._repository.find_by_id(task_id_vo)

        if task is None:
            return None

        # Convert to DTO
        return TaskResponseDTO(
            id=task.id.value,
            title=task.title,
            description=task.description,
            status=task.status.value,
            completed=task.is_completed,
            created_at=task.created_at,
            updated_at=task.updated_at,
        )
