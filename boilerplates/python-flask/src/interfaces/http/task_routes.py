"""Task HTTP routes."""
from flask import Blueprint, jsonify, request

from ...application.dto.task_dto import CreateTaskDTO, UpdateTaskDTO
from ...application.use_cases import (
    CreateTaskUseCase,
    DeleteTaskUseCase,
    GetTaskUseCase,
    ListTasksUseCase,
    UpdateTaskUseCase,
)
from ...domain.repositories.task_repository import TaskRepository


def create_task_blueprint(task_repository: TaskRepository) -> Blueprint:
    """
    Create and configure the task blueprint with dependency injection.
    
    Args:
        task_repository: Repository instance to inject into use cases
        
    Returns:
        Configured Flask blueprint
    """
    bp = Blueprint("tasks", __name__, url_prefix="/api/tasks")
    
    # Initialize use cases with repository
    create_task_use_case = CreateTaskUseCase(task_repository)
    get_task_use_case = GetTaskUseCase(task_repository)
    list_tasks_use_case = ListTasksUseCase(task_repository)
    update_task_use_case = UpdateTaskUseCase(task_repository)
    delete_task_use_case = DeleteTaskUseCase(task_repository)
    
    @bp.route("", methods=["POST"])
    def create_task():
        """Create a new task."""
        try:
            data = request.get_json()
            
            if not data:
                return jsonify({"error": "Request body is required"}), 400
            
            if "title" not in data:
                return jsonify({"error": "Title is required"}), 400
            
            if "description" not in data:
                return jsonify({"error": "Description is required"}), 400
            
            dto = CreateTaskDTO(
                title=data["title"],
                description=data["description"],
            )
            
            result = create_task_use_case.execute(dto)
            return jsonify(result.to_dict()), 201
            
        except ValueError as e:
            return jsonify({"error": str(e)}), 400
        except Exception as e:
            return jsonify({"error": "Internal server error"}), 500
    
    @bp.route("", methods=["GET"])
    def list_tasks():
        """List all tasks."""
        try:
            results = list_tasks_use_case.execute()
            return jsonify([task.to_dict() for task in results]), 200
            
        except Exception as e:
            return jsonify({"error": "Internal server error"}), 500
    
    @bp.route("/<int:task_id>", methods=["GET"])
    def get_task(task_id: int):
        """Get a specific task."""
        try:
            result = get_task_use_case.execute(task_id)
            
            if result is None:
                return jsonify({"error": "Task not found"}), 404
            
            return jsonify(result.to_dict()), 200
            
        except ValueError as e:
            return jsonify({"error": str(e)}), 400
        except Exception as e:
            return jsonify({"error": "Internal server error"}), 500
    
    @bp.route("/<int:task_id>", methods=["PUT"])
    def update_task(task_id: int):
        """Update a task."""
        try:
            data = request.get_json()
            
            if not data:
                return jsonify({"error": "Request body is required"}), 400
            
            dto = UpdateTaskDTO(
                title=data.get("title"),
                description=data.get("description"),
                completed=data.get("completed"),
            )
            
            result = update_task_use_case.execute(task_id, dto)
            
            if result is None:
                return jsonify({"error": "Task not found"}), 404
            
            return jsonify(result.to_dict()), 200
            
        except ValueError as e:
            return jsonify({"error": str(e)}), 400
        except Exception as e:
            return jsonify({"error": "Internal server error"}), 500
    
    @bp.route("/<int:task_id>", methods=["DELETE"])
    def delete_task(task_id: int):
        """Delete a task."""
        try:
            success = delete_task_use_case.execute(task_id)
            
            if not success:
                return jsonify({"error": "Task not found"}), 404
            
            return "", 204
            
        except ValueError as e:
            return jsonify({"error": str(e)}), 400
        except Exception as e:
            return jsonify({"error": "Internal server error"}), 500
    
    return bp
