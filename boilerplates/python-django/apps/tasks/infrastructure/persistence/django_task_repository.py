"""Django ORM implementation of TaskRepository."""
from typing import List, Optional

from apps.tasks.domain.entities.task import Task
from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.value_objects.task_status import TaskStatus
from apps.tasks.domain.repositories.task_repository import TaskRepository
from apps.tasks.infrastructure.persistence.models import TaskModel


class DjangoTaskRepository(TaskRepository):
    """
    Django ORM implementation of TaskRepository.
    
    This adapter translates between domain entities and Django models.
    """
    
    def save(self, task: Task) -> Task:
        """
        Save a task using Django ORM.
        
        Args:
            task: Task entity to save
            
        Returns:
            Saved task with updated ID
        """
        # Check if this is an update or create
        if task.id.value > 0:
            # Update existing
            task_model = TaskModel.objects.get(pk=task.id.value)
            task_model.title = task.title
            task_model.description = task.description
            task_model.status = task.status.value
            task_model.save()
        else:
            # Create new
            task_model = TaskModel.objects.create(
                title=task.title,
                description=task.description,
                status=task.status.value
            )
        
        # Convert back to domain entity
        return self._to_entity(task_model)
    
    def find_by_id(self, task_id: TaskId) -> Optional[Task]:
        """
        Find a task by ID.
        
        Args:
            task_id: Task identifier
            
        Returns:
            Task entity if found, None otherwise
        """
        try:
            task_model = TaskModel.objects.get(pk=task_id.value)
            return self._to_entity(task_model)
        except TaskModel.DoesNotExist:
            return None
    
    def find_all(self) -> List[Task]:
        """
        Find all tasks.
        
        Returns:
            List of all task entities
        """
        task_models = TaskModel.objects.all()
        return [self._to_entity(model) for model in task_models]
    
    def delete(self, task_id: TaskId) -> bool:
        """
        Delete a task.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if deleted, False if not found
        """
        try:
            task_model = TaskModel.objects.get(pk=task_id.value)
            task_model.delete()
            return True
        except TaskModel.DoesNotExist:
            return False
    
    def exists(self, task_id: TaskId) -> bool:
        """
        Check if a task exists.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if exists, False otherwise
        """
        return TaskModel.objects.filter(pk=task_id.value).exists()
    
    @staticmethod
    def _to_entity(model: TaskModel) -> Task:
        """
        Convert Django model to domain entity.
        
        Args:
            model: Django TaskModel instance
            
        Returns:
            Task domain entity
        """
        return Task(
            id=TaskId(value=model.pk),
            title=model.title,
            description=model.description,
            status=TaskStatus.from_string(model.status),
            created_at=model.created_at,
            updated_at=model.updated_at
        )
