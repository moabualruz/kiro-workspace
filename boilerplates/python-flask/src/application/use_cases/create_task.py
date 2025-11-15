"""Create task use case."""
from ...domain.entities.task import Task
from ...domain.repositories.task_repository import TaskRepository
from ..dto.task_dto import CreateTaskDTO, TaskResponseDTO


class CreateTaskUseCase:
    """Use case for creating a new task."""
    
    def __init__(self, task_repository: TaskRepository):
        """
        Initialize the use case.
        
        Args:
            task_repository: Repository for task persistence
        """
        self.task_repository = task_repository
    
    def execute(self, dto: CreateTaskDTO) -> TaskResponseDTO:
        """
        Execute the create task use case.
        
        Args:
            dto: Data transfer object with task creation data
            
        Returns:
            TaskResponseDTO with the created task data
            
        Raises:
            ValueError: If validation fails
        """
        # Create domain entity
        task = Task(
            title=dto.title,
            description=dto.description,
        )
        
        # Save through repository
        saved_task = self.task_repository.save(task)
        
        # Convert to response DTO
        return TaskResponseDTO(
            id=int(saved_task.id.value),
            title=saved_task.title,
            description=saved_task.description,
            completed=saved_task.completed,
            created_at=saved_task.created_at,
            updated_at=saved_task.updated_at,
        )
