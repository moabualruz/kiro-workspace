"""Integration tests for Django Task Repository."""
import pytest
from datetime import datetime

from apps.tasks.domain.entities.task import Task
from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.value_objects.task_status import TaskStatus
from apps.tasks.infrastructure.persistence.django_task_repository import DjangoTaskRepository
from apps.tasks.infrastructure.persistence.models import TaskModel


@pytest.mark.django_db
class TestDjangoTaskRepository:
    """Test cases for DjangoTaskRepository."""
    
    def test_save_new_task(self):
        """Test saving a new task."""
        repository = DjangoTaskRepository()
        
        task = Task(
            id=TaskId(value=0),  # New task
            title="Test Task",
            description="Test Description",
            status=TaskStatus.PENDING,
            created_at=datetime.now(),
            updated_at=datetime.now()
        )
        
        saved_task = repository.save(task)
        
        assert saved_task.id.value > 0
        assert saved_task.title == "Test Task"
        assert saved_task.description == "Test Description"
        assert saved_task.status == TaskStatus.PENDING
    
    def test_save_existing_task(self):
        """Test updating an existing task."""
        repository = DjangoTaskRepository()
        
        # Create initial task
        task_model = TaskModel.objects.create(
            title="Original Title",
            description="Original Description",
            status="pending"
        )
        
        # Update through repository
        task = Task(
            id=TaskId(value=task_model.pk),
            title="Updated Title",
            description="Updated Description",
            status=TaskStatus.COMPLETED,
            created_at=task_model.created_at,
            updated_at=datetime.now()
        )
        
        updated_task = repository.save(task)
        
        assert updated_task.id.value == task_model.pk
        assert updated_task.title == "Updated Title"
        assert updated_task.description == "Updated Description"
        assert updated_task.status == TaskStatus.COMPLETED
    
    def test_find_by_id(self):
        """Test finding a task by ID."""
        repository = DjangoTaskRepository()
        
        # Create task
        task_model = TaskModel.objects.create(
            title="Test Task",
            description="Test Description",
            status="pending"
        )
        
        # Find by ID
        found_task = repository.find_by_id(TaskId(value=task_model.pk))
        
        assert found_task is not None
        assert found_task.id.value == task_model.pk
        assert found_task.title == "Test Task"
    
    def test_find_by_id_not_found(self):
        """Test finding a non-existent task."""
        repository = DjangoTaskRepository()
        
        found_task = repository.find_by_id(TaskId(value=9999))
        
        assert found_task is None
    
    def test_find_all(self):
        """Test finding all tasks."""
        repository = DjangoTaskRepository()
        
        # Create multiple tasks
        TaskModel.objects.create(title="Task 1", description="Desc 1", status="pending")
        TaskModel.objects.create(title="Task 2", description="Desc 2", status="completed")
        
        # Find all
        tasks = repository.find_all()
        
        assert len(tasks) == 2
        assert all(isinstance(task, Task) for task in tasks)
    
    def test_delete(self):
        """Test deleting a task."""
        repository = DjangoTaskRepository()
        
        # Create task
        task_model = TaskModel.objects.create(
            title="Test Task",
            description="Test Description",
            status="pending"
        )
        
        # Delete
        deleted = repository.delete(TaskId(value=task_model.pk))
        
        assert deleted is True
        assert not TaskModel.objects.filter(pk=task_model.pk).exists()
    
    def test_delete_not_found(self):
        """Test deleting a non-existent task."""
        repository = DjangoTaskRepository()
        
        deleted = repository.delete(TaskId(value=9999))
        
        assert deleted is False
    
    def test_exists(self):
        """Test checking if a task exists."""
        repository = DjangoTaskRepository()
        
        # Create task
        task_model = TaskModel.objects.create(
            title="Test Task",
            description="Test Description",
            status="pending"
        )
        
        # Check existence
        assert repository.exists(TaskId(value=task_model.pk)) is True
        assert repository.exists(TaskId(value=9999)) is False
