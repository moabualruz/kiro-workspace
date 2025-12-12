"""Delete task use case."""
from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.repositories.task_repository import TaskRepository


class DeleteTaskUseCase:
    """
    Use case for deleting a task.
    """
    
    def __init__(self, repository: TaskRepository):
        """
        Initialize use case.
        
        Args:
            repository: Task repository implementation
        """
        self.repository = repository
    
    def execute(self, task_id: int) -> bool:
        """
        Execute the use case.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if deleted, False if not found
        """
        return self.repository.delete(TaskId(value=task_id))
