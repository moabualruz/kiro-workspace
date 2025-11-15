"""Create task use case."""
from datetime import datetime

from apps.tasks.domain.entities.task import Task
from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.value_objects.task_status import TaskStatus
from apps.tasks.domain.repositories.task_repository import TaskRepository
from apps.tasks.application.dtos.task_dto import CreateTaskDTO, TaskDTO


class CreateTaskUseCase:
    """
    Use case for creating a new task.
    
    Orchestrates the creation of a task entity and persists it.
    """
    
    def __init__(self, repository: TaskRepository):
        """
        Initialize use case.
        
        Args:
            repository: Task repository implementation
        """
        self.repository = repository
    
    def execute(self, dto: CreateTaskDTO) -> TaskDTO:
        """
        Execute the use case.
        
        Args:
            dto: Data transfer object with task creation data
            
        Returns:
            Created task as DTO
            
        Raises:
            ValueError: If validation fails
        """
        # Create domain entity
        # Note: ID will be assigned by repository after save
        task = Task(
            id=TaskId(value=0),  # Temporary ID, will be replaced
            title=dto.title,
            description=dto.description,
            status=TaskStatus.PENDING,
            created_at=datetime.now(),
            updated_at=datetime.now()
        )
        
        # Persist through repository
        saved_task = self.repository.save(task)
        
        # Convert to DTO for response
        return TaskDTO.from_entity(saved_task)
