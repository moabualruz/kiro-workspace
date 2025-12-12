"""SQLAlchemy implementation of TaskRepository."""

from typing import List, Optional

from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from ...domain.entities.task import Task
from ...domain.repositories.task_repository import TaskRepository
from ...domain.value_objects.task_id import TaskId
from ...domain.value_objects.task_status import TaskStatus
from .models import TaskModel


class SQLAlchemyTaskRepository(TaskRepository):
    """
    SQLAlchemy implementation of TaskRepository.
    
    This is an adapter that implements the repository port using SQLAlchemy.
    """

    def __init__(self, session: AsyncSession):
        """
        Initialize repository with database session.
        
        Args:
            session: SQLAlchemy async session
        """
        self._session = session

    async def save(self, task: Task) -> Task:
        """
        Save a task (create or update).
        
        Args:
            task: Task entity to save
            
        Returns:
            Saved task entity
        """
        # Check if task exists
        stmt = select(TaskModel).where(TaskModel.id == task.id.value)
        result = await self._session.execute(stmt)
        existing_model = result.scalar_one_or_none()

        if existing_model:
            # Update existing
            existing_model.title = task.title
            existing_model.description = task.description
            existing_model.status = task.status.value
            existing_model.updated_at = task.updated_at
            model = existing_model
        else:
            # Create new
            model = self._to_model(task)
            self._session.add(model)

        await self._session.commit()
        await self._session.refresh(model)

        return self._to_entity(model)

    async def find_by_id(self, task_id: TaskId) -> Optional[Task]:
        """
        Find a task by its ID.
        
        Args:
            task_id: Task identifier
            
        Returns:
            Task entity if found, None otherwise
        """
        stmt = select(TaskModel).where(TaskModel.id == task_id.value)
        result = await self._session.execute(stmt)
        model = result.scalar_one_or_none()

        if model is None:
            return None

        return self._to_entity(model)

    async def find_all(self) -> List[Task]:
        """
        Retrieve all tasks.
        
        Returns:
            List of all task entities
        """
        stmt = select(TaskModel).order_by(TaskModel.created_at.desc())
        result = await self._session.execute(stmt)
        models = result.scalars().all()

        return [self._to_entity(model) for model in models]

    async def delete(self, task_id: TaskId) -> bool:
        """
        Delete a task by its ID.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if task was deleted, False if not found
        """
        stmt = select(TaskModel).where(TaskModel.id == task_id.value)
        result = await self._session.execute(stmt)
        model = result.scalar_one_or_none()

        if model is None:
            return False

        await self._session.delete(model)
        await self._session.commit()

        return True

    async def exists(self, task_id: TaskId) -> bool:
        """
        Check if a task exists.
        
        Args:
            task_id: Task identifier
            
        Returns:
            True if task exists, False otherwise
        """
        stmt = select(TaskModel.id).where(TaskModel.id == task_id.value)
        result = await self._session.execute(stmt)
        return result.scalar_one_or_none() is not None

    @staticmethod
    def _to_model(task: Task) -> TaskModel:
        """
        Convert domain entity to database model.
        
        Args:
            task: Task entity
            
        Returns:
            TaskModel instance
        """
        return TaskModel(
            id=task.id.value,
            title=task.title,
            description=task.description,
            status=task.status.value,
            created_at=task.created_at,
            updated_at=task.updated_at,
        )

    @staticmethod
    def _to_entity(model: TaskModel) -> Task:
        """
        Convert database model to domain entity.
        
        Args:
            model: TaskModel instance
            
        Returns:
            Task entity
        """
        return Task(
            task_id=TaskId(model.id),
            title=model.title,
            description=model.description,
            status=TaskStatus(model.status),
            created_at=model.created_at,
            updated_at=model.updated_at,
        )
