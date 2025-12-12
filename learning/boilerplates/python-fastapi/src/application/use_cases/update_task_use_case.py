"""Update task use case."""

from typing import Optional

from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId
from ..dtos.task_dto import TaskResponseDTO, TaskUpdateDTO


class UpdateTaskUseCase:
    """
    Use case for updating an existing task.
    """

    def __init__(self, task_repository: TaskRepository):
        """
        Initialize use case with dependencies.
        
        Args:
            task_repository: Repository for task persistence
        """
        self._repository = task_repository

    async def execute(self, task_id: str, dto: TaskUpdateDTO) -> Optional[TaskResponseDTO]:
        """
        Execute the update task use case.
        
        Args:
            task_id: Task identifier as string
            dto: Task update data
            
        Returns:
            Updated task response DTO if found, None otherwise
            
        Raises:
            ValueError: If task_id or update data is invalid
            RepositoryError: If persistence fails
        """
        # Convert string to TaskId value object
        task_id_vo = TaskId.from_string(task_id)

        # Retrieve entity
        task = await self._repository.find_by_id(task_id_vo)

        if task is None:
            return None

        # Update entity using domain methods
        if dto.title is not None:
            task.update_title(dto.title)

        if dto.description is not None:
            task.update_description(dto.description)

        if dto.completed is not None:
            if dto.completed:
                task.mark_as_completed()
            else:
                task.mark_as_pending()

        # Persist updated entity
        updated_task = await self._repository.save(task)

        # Convert to DTO
        return TaskResponseDTO(
            id=updated_task.id.value,
            title=updated_task.title,
            description=updated_task.description,
            status=updated_task.status.value,
            completed=updated_task.is_completed,
            created_at=updated_task.created_at,
            updated_at=updated_task.updated_at,
        )
