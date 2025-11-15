"""Create task use case."""

from ...domain.entities.task import Task
from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId
from ...domain.value_objects.task_status import TaskStatus
from ..dtos.task_dto import TaskCreateDTO, TaskResponseDTO


class CreateTaskUseCase:
    """
    Use case for creating a new task.
    
    Orchestrates the creation of a task entity and its persistence.
    """

    def __init__(self, task_repository: TaskRepository):
        """
        Initialize use case with dependencies.
        
        Args:
            task_repository: Repository for task persistence
        """
        self._repository = task_repository

    async def execute(self, dto: TaskCreateDTO) -> TaskResponseDTO:
        """
        Execute the create task use case.
        
        Args:
            dto: Task creation data
            
        Returns:
            Created task as response DTO
            
        Raises:
            ValueError: If task data is invalid
            RepositoryError: If persistence fails
        """
        # Create domain entity
        task = Task(
            task_id=TaskId.generate(),
            title=dto.title,
            description=dto.description,
            status=TaskStatus.PENDING,
        )

        # Persist entity
        saved_task = await self._repository.save(task)

        # Convert to DTO
        return self._to_response_dto(saved_task)

    @staticmethod
    def _to_response_dto(task: Task) -> TaskResponseDTO:
        """
        Convert domain entity to response DTO.
        
        Args:
            task: Task entity
            
        Returns:
            Task response DTO
        """
        return TaskResponseDTO(
            id=task.id.value,
            title=task.title,
            description=task.description,
            status=task.status.value,
            completed=task.is_completed,
            created_at=task.created_at,
            updated_at=task.updated_at,
        )
