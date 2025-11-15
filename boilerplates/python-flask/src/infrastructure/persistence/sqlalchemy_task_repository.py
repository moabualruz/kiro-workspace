"""SQLAlchemy implementation of TaskRepository."""
from typing import List, Optional

from sqlalchemy.orm import Session

from ...domain.entities.task import Task
from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId
from .models import TaskModel


class SQLAlchemyTaskRepository(TaskRepository):
    """
    SQLAlchemy implementation of the TaskRepository interface.
    
    This is an adapter in hexagonal architecture - it implements the port
    defined by TaskRepository using SQLAlchemy.
    """
    
    def __init__(self, session: Session):
        """
        Initialize the repository.
        
        Args:
            session: SQLAlchemy session for database operations
        """
        self.session = session
    
    def save(self, task: Task) -> Task:
        """
        Save a task (create or update).
        
        Args:
            task: The task to save
            
        Returns:
            The saved task with ID assigned
        """
        if task.id is None:
            # Create new task
            model = TaskModel(
                title=task.title,
                description=task.description,
                completed=task.completed,
                created_at=task.created_at,
                updated_at=task.updated_at,
            )
            self.session.add(model)
        else:
            # Update existing task
            model = self.session.get(TaskModel, int(task.id))
            if model is None:
                raise ValueError(f"Task with ID {task.id} not found")
            
            model.title = task.title
            model.description = task.description
            model.completed = task.completed
            model.updated_at = task.updated_at
        
        self.session.commit()
        self.session.refresh(model)
        
        return self._to_entity(model)
    
    def find_by_id(self, task_id: TaskId) -> Optional[Task]:
        """
        Find a task by its ID.
        
        Args:
            task_id: The ID of the task to find
            
        Returns:
            The task if found, None otherwise
        """
        model = self.session.get(TaskModel, int(task_id))
        
        if model is None:
            return None
        
        return self._to_entity(model)
    
    def find_all(self) -> List[Task]:
        """
        Find all tasks.
        
        Returns:
            List of all tasks
        """
        models = self.session.query(TaskModel).all()
        return [self._to_entity(model) for model in models]
    
    def delete(self, task_id: TaskId) -> bool:
        """
        Delete a task by its ID.
        
        Args:
            task_id: The ID of the task to delete
            
        Returns:
            True if deleted, False if not found
        """
        model = self.session.get(TaskModel, int(task_id))
        
        if model is None:
            return False
        
        self.session.delete(model)
        self.session.commit()
        return True
    
    def exists(self, task_id: TaskId) -> bool:
        """
        Check if a task exists.
        
        Args:
            task_id: The ID of the task to check
            
        Returns:
            True if exists, False otherwise
        """
        return self.session.get(TaskModel, int(task_id)) is not None
    
    def _to_entity(self, model: TaskModel) -> Task:
        """
        Convert SQLAlchemy model to domain entity.
        
        Args:
            model: The SQLAlchemy model
            
        Returns:
            The domain entity
        """
        task = Task(
            title=model.title,
            description=model.description,
            completed=model.completed,
            id=TaskId(model.id),
            created_at=model.created_at,
            updated_at=model.updated_at,
        )
        # Skip validation since data is from database
        object.__setattr__(task, "_Task__post_init_called", True)
        return task
