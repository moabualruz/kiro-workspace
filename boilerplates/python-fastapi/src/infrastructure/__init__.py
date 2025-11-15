"""Infrastructure layer - External concerns and adapters."""

from .config import settings
from .dependencies import (
    get_create_task_use_case,
    get_delete_task_use_case,
    get_get_task_use_case,
    get_list_tasks_use_case,
    get_task_repository,
    get_update_task_use_case,
)
from .persistence import (
    AsyncSessionLocal,
    SQLAlchemyTaskRepository,
    close_db,
    get_db_session,
    init_db,
)

__all__ = [
    "settings",
    "get_task_repository",
    "get_create_task_use_case",
    "get_get_task_use_case",
    "get_list_tasks_use_case",
    "get_update_task_use_case",
    "get_delete_task_use_case",
    "SQLAlchemyTaskRepository",
    "AsyncSessionLocal",
    "get_db_session",
    "init_db",
    "close_db",
]
