"""Delete task use case."""
from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId


class DeleteTaskUseCase:
    """Use case for deleting a task."""
    
    def __init__(self, task_repository: TaskRepository):
        """
        Initialize the use case.
        
        Args:
            task_repository: Repository for task persistence
        """
        self.task_repository = task_repository
    
    def execute(self, task_id: int) -> bool:
        """
        Execute the delete task use case.
        
        Args:
            task_id: The ID of the task to delete
            
        Returns:
            True if deleted, False if not found
        """
        return self.task_repository.delete(TaskId(task_id))
