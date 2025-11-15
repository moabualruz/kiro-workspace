"""Update task use case."""
from typing import Optional

from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.value_objects.task_status import TaskStatus
from apps.tasks.domain.repositories.task_repository import TaskRepository
from apps.tasks.application.dtos.task_dto import UpdateTaskDTO, TaskDTO


class UpdateTaskUseCase:
    """
    Use case for updating an existing task.
    """
    
    def __init__(self, repository: TaskRepository):
        """
        Initialize use case.
        
        Args:
            repository: Task repository implementation
        """
        self.repository = repository
    
    def execute(self, task_id: int, dto: UpdateTaskDTO) -> Optional[TaskDTO]:
        """
        Execute the use case.
        
        Args:
            task_id: Task identifier
            dto: Data transfer object with update data
            
        Returns:
            Updated task DTO if found, None otherwise
            
        Raises:
            ValueError: If validation fails
        """
        # Find existing task
        task = self.repository.find_by_id(TaskId(value=task_id))
        
        if task is None:
            return None
        
        # Update task details
        if dto.title is not None or dto.description is not None:
            task.update_details(title=dto.title, description=dto.description)
        
        # Update status if provided
        if dto.completed is not None:
            if dto.completed:
                task.mark_as_completed()
            else:
                task.mark_as_pending()
        
        # Persist changes
        updated_task = self.repository.save(task)
        
        return TaskDTO.from_entity(updated_task)
