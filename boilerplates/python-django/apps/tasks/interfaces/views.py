"""Django views for task management."""
import json
from django.http import JsonResponse, HttpRequest
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_http_methods

from apps.tasks.application.use_cases.create_task import CreateTaskUseCase
from apps.tasks.application.use_cases.get_task import GetTaskUseCase
from apps.tasks.application.use_cases.list_tasks import ListTasksUseCase
from apps.tasks.application.use_cases.update_task import UpdateTaskUseCase
from apps.tasks.application.use_cases.delete_task import DeleteTaskUseCase
from apps.tasks.application.dtos.task_dto import CreateTaskDTO, UpdateTaskDTO
from apps.tasks.infrastructure.persistence.django_task_repository import DjangoTaskRepository


def _get_repository():
    """Get repository instance."""
    return DjangoTaskRepository()


def _task_dto_to_dict(dto):
    """Convert TaskDTO to dictionary for JSON response."""
    return {
        'id': dto.id,
        'title': dto.title,
        'description': dto.description,
        'status': dto.status,
        'created_at': dto.created_at.isoformat(),
        'updated_at': dto.updated_at.isoformat(),
    }


@csrf_exempt
@require_http_methods(["GET", "POST"])
def task_list(request: HttpRequest) -> JsonResponse:
    """
    Handle task list operations.
    
    GET: List all tasks
    POST: Create a new task
    """
    repository = _get_repository()
    
    if request.method == 'GET':
        # List all tasks
        use_case = ListTasksUseCase(repository)
        tasks = use_case.execute()
        
        return JsonResponse({
            'tasks': [_task_dto_to_dict(task) for task in tasks]
        })
    
    elif request.method == 'POST':
        # Create new task
        try:
            data = json.loads(request.body)
            dto = CreateTaskDTO(
                title=data.get('title', ''),
                description=data.get('description', '')
            )
            
            use_case = CreateTaskUseCase(repository)
            task = use_case.execute(dto)
            
            return JsonResponse(_task_dto_to_dict(task), status=201)
        
        except json.JSONDecodeError:
            return JsonResponse({'error': 'Invalid JSON'}, status=400)
        except ValueError as e:
            return JsonResponse({'error': str(e)}, status=400)
        except Exception as e:
            return JsonResponse({'error': 'Internal server error'}, status=500)


@csrf_exempt
@require_http_methods(["GET", "PUT", "DELETE"])
def task_detail(request: HttpRequest, task_id: int) -> JsonResponse:
    """
    Handle individual task operations.
    
    GET: Retrieve a task
    PUT: Update a task
    DELETE: Delete a task
    """
    repository = _get_repository()
    
    if request.method == 'GET':
        # Get task by ID
        use_case = GetTaskUseCase(repository)
        task = use_case.execute(task_id)
        
        if task is None:
            return JsonResponse({'error': 'Task not found'}, status=404)
        
        return JsonResponse(_task_dto_to_dict(task))
    
    elif request.method == 'PUT':
        # Update task
        try:
            data = json.loads(request.body)
            dto = UpdateTaskDTO(
                title=data.get('title'),
                description=data.get('description'),
                completed=data.get('completed')
            )
            
            use_case = UpdateTaskUseCase(repository)
            task = use_case.execute(task_id, dto)
            
            if task is None:
                return JsonResponse({'error': 'Task not found'}, status=404)
            
            return JsonResponse(_task_dto_to_dict(task))
        
        except json.JSONDecodeError:
            return JsonResponse({'error': 'Invalid JSON'}, status=400)
        except ValueError as e:
            return JsonResponse({'error': str(e)}, status=400)
        except Exception as e:
            return JsonResponse({'error': 'Internal server error'}, status=500)
    
    elif request.method == 'DELETE':
        # Delete task
        use_case = DeleteTaskUseCase(repository)
        deleted = use_case.execute(task_id)
        
        if not deleted:
            return JsonResponse({'error': 'Task not found'}, status=404)
        
        return JsonResponse({'message': 'Task deleted successfully'}, status=204)
