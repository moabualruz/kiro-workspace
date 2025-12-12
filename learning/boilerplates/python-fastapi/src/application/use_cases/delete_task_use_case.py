"""Delete task use case."""

from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId


class DeleteTaskUseCase:
    """
    Use case for deleting a task.
    """

    def __init__(self, task_repository: TaskRepository):
        """
        Initialize use case with dependencies.
        
        Args:
            task_repository: Repository for task persistence
        """
        self._repository = task_repository

    async def execute(self, task_id: str) -> bool:
        """
        Execute the delete task use case.
        
        Args:
            task_id: Task identifier as string
            
        Returns:
            True if task was deleted, False if not found
            
        Raises:
            ValueError: If task_id is invalid
            RepositoryError: If delete operation fails
        """
        # Convert string to TaskId value object
        task_id_vo = TaskId.from_string(task_id)

        # Delete entity
        return await self._repository.delete(task_id_vo)
