"""Update task use case."""
from typing import Optional

from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId
from ..dto.task_dto import TaskResponseDTO, UpdateTaskDTO


class UpdateTaskUseCase:
    """Use case for updating a task."""
    
    def __init__(self, task_repository: TaskRepository):
        """
        Initialize the use case.
        
        Args:
            task_repository: Repository for task persistence
        """
        self.task_repository = task_repository
    
    def execute(self, task_id: int, dto: UpdateTaskDTO) -> Optional[TaskResponseDTO]:
        """
        Execute the update task use case.
        
        Args:
            task_id: The ID of the task to update
            dto: Data transfer object with update data
            
        Returns:
            TaskResponseDTO if updated, None if not found
            
        Raises:
            ValueError: If validation fails
        """
        # Find existing task
        task = self.task_repository.find_by_id(TaskId(task_id))
        
        if task is None:
            return None
        
        # Update fields if provided
        if dto.title is not None:
            task.update_title(dto.title)
        
        if dto.description is not None:
            task.update_description(dto.description)
        
        if dto.completed is not None:
            if dto.completed and not task.completed:
                task.mark_as_completed()
            elif not dto.completed and task.completed:
                task.mark_as_incomplete()
        
        # Save updated task
        updated_task = self.task_repository.save(task)
        
        # Convert to response DTO
        return TaskResponseDTO(
            id=int(updated_task.id.value),
            title=updated_task.title,
            description=updated_task.description,
            completed=updated_task.completed,
            created_at=updated_task.created_at,
            updated_at=updated_task.updated_at,
        )
