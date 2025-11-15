"""Dependency injection setup for FastAPI."""

from typing import AsyncGenerator

from fastapi import Depends
from sqlalchemy.ext.asyncio import AsyncSession

from ..application.use_cases import (
    CreateTaskUseCase,
    DeleteTaskUseCase,
    GetTaskUseCase,
    ListTasksUseCase,
    UpdateTaskUseCase,
)
from ..domain.repositories.task_repository import TaskRepository
from .persistence.database import get_db_session
from .persistence.sqlalchemy_task_repository import SQLAlchemyTaskRepository


# Repository dependencies
async def get_task_repository(
    session: AsyncSession = Depends(get_db_session),
) -> TaskRepository:
    """
    Dependency that provides TaskRepository implementation.
    
    Args:
        session: Database session
        
    Returns:
        TaskRepository instance
    """
    return SQLAlchemyTaskRepository(session)


# Use case dependencies
async def get_create_task_use_case(
    repository: TaskRepository = Depends(get_task_repository),
) -> CreateTaskUseCase:
    """Dependency that provides CreateTaskUseCase."""
    return CreateTaskUseCase(repository)


async def get_get_task_use_case(
    repository: TaskRepository = Depends(get_task_repository),
) -> GetTaskUseCase:
    """Dependency that provides GetTaskUseCase."""
    return GetTaskUseCase(repository)


async def get_list_tasks_use_case(
    repository: TaskRepository = Depends(get_task_repository),
) -> ListTasksUseCase:
    """Dependency that provides ListTasksUseCase."""
    return ListTasksUseCase(repository)


async def get_update_task_use_case(
    repository: TaskRepository = Depends(get_task_repository),
) -> UpdateTaskUseCase:
    """Dependency that provides UpdateTaskUseCase."""
    return UpdateTaskUseCase(repository)


async def get_delete_task_use_case(
    repository: TaskRepository = Depends(get_task_repository),
) -> DeleteTaskUseCase:
    """Dependency that provides DeleteTaskUseCase."""
    return DeleteTaskUseCase(repository)
