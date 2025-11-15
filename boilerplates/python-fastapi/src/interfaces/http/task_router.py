"""Task HTTP router - REST API endpoints."""

from typing import List

from fastapi import APIRouter, Depends, HTTPException, status

from ...application.dtos import TaskCreateDTO, TaskResponseDTO, TaskUpdateDTO
from ...application.use_cases import (
    CreateTaskUseCase,
    DeleteTaskUseCase,
    GetTaskUseCase,
    ListTasksUseCase,
    UpdateTaskUseCase,
)
from ...infrastructure.dependencies import (
    get_create_task_use_case,
    get_delete_task_use_case,
    get_get_task_use_case,
    get_list_tasks_use_case,
    get_update_task_use_case,
)

router = APIRouter(prefix="/tasks", tags=["tasks"])


@router.post(
    "",
    response_model=TaskResponseDTO,
    status_code=status.HTTP_201_CREATED,
    summary="Create a new task",
    description="Create a new task with the provided title and optional description.",
)
async def create_task(
    dto: TaskCreateDTO,
    use_case: CreateTaskUseCase = Depends(get_create_task_use_case),
) -> TaskResponseDTO:
    """
    Create a new task.
    
    Args:
        dto: Task creation data
        use_case: Injected use case
        
    Returns:
        Created task
        
    Raises:
        HTTPException: If task creation fails
    """
    try:
        return await use_case.execute(dto)
    except ValueError as e:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e),
        )
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to create task: {str(e)}",
        )


@router.get(
    "",
    response_model=List[TaskResponseDTO],
    summary="Get all tasks",
    description="Retrieve a list of all tasks.",
)
async def list_tasks(
    use_case: ListTasksUseCase = Depends(get_list_tasks_use_case),
) -> List[TaskResponseDTO]:
    """
    Get all tasks.
    
    Args:
        use_case: Injected use case
        
    Returns:
        List of tasks
        
    Raises:
        HTTPException: If query fails
    """
    try:
        return await use_case.execute()
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to retrieve tasks: {str(e)}",
        )


@router.get(
    "/{task_id}",
    response_model=TaskResponseDTO,
    summary="Get task by ID",
    description="Retrieve a specific task by its unique identifier.",
)
async def get_task(
    task_id: str,
    use_case: GetTaskUseCase = Depends(get_get_task_use_case),
) -> TaskResponseDTO:
    """
    Get a task by ID.
    
    Args:
        task_id: Task identifier
        use_case: Injected use case
        
    Returns:
        Task details
        
    Raises:
        HTTPException: If task not found or query fails
    """
    try:
        task = await use_case.execute(task_id)
        if task is None:
            raise HTTPException(
                status_code=status.HTTP_404_NOT_FOUND,
                detail=f"Task with ID {task_id} not found",
            )
        return task
    except ValueError as e:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e),
        )
    except HTTPException:
        raise
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to retrieve task: {str(e)}",
        )


@router.put(
    "/{task_id}",
    response_model=TaskResponseDTO,
    summary="Update task",
    description="Update an existing task's title, description, or completion status.",
)
async def update_task(
    task_id: str,
    dto: TaskUpdateDTO,
    use_case: UpdateTaskUseCase = Depends(get_update_task_use_case),
) -> TaskResponseDTO:
    """
    Update a task.
    
    Args:
        task_id: Task identifier
        dto: Task update data
        use_case: Injected use case
        
    Returns:
        Updated task
        
    Raises:
        HTTPException: If task not found or update fails
    """
    try:
        task = await use_case.execute(task_id, dto)
        if task is None:
            raise HTTPException(
                status_code=status.HTTP_404_NOT_FOUND,
                detail=f"Task with ID {task_id} not found",
            )
        return task
    except ValueError as e:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e),
        )
    except HTTPException:
        raise
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to update task: {str(e)}",
        )


@router.delete(
    "/{task_id}",
    status_code=status.HTTP_204_NO_CONTENT,
    summary="Delete task",
    description="Delete a task by its unique identifier.",
)
async def delete_task(
    task_id: str,
    use_case: DeleteTaskUseCase = Depends(get_delete_task_use_case),
) -> None:
    """
    Delete a task.
    
    Args:
        task_id: Task identifier
        use_case: Injected use case
        
    Raises:
        HTTPException: If task not found or delete fails
    """
    try:
        deleted = await use_case.execute(task_id)
        if not deleted:
            raise HTTPException(
                status_code=status.HTTP_404_NOT_FOUND,
                detail=f"Task with ID {task_id} not found",
            )
    except ValueError as e:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e),
        )
    except HTTPException:
        raise
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to delete task: {str(e)}",
        )
