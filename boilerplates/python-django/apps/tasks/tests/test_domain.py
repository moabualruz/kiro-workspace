"""Tests for Task domain entity."""
import pytest
from datetime import datetime

from apps.tasks.domain.entities.task import Task
from apps.tasks.domain.value_objects.task_id import TaskId
from apps.tasks.domain.value_objects.task_status import TaskStatus


class TestTask:
    """Test cases for Task entity."""
    
    def test_create_valid_task(self):
        """Test creating a valid task."""
        task = Task(
            id=TaskId(value=1),
            title="Test Task",
            description="Test Description",
            status=TaskStatus.PENDING,
            created_at=datetime.now(),
            updated_at=datetime.now()
        )
        
        assert task.title == "Test Task"
        assert task.description == "Test Description"
        assert task.status == TaskStatus.PENDING
        assert not task.is_completed()
    
    def test_task_title_cannot_be_empty(self):
        """Test that task title cannot be empty."""
        with pytest.raises(ValueError, match="Task title cannot be empty"):
            Task(
                id=TaskId(value=1),
                title="",
                description="Test",
                status=TaskStatus.PENDING,
                created_at=datetime.now(),
                updated_at=datetime.now()
            )
    
    def test_task_title_max_length(self):
        """Test that task title cannot exceed 200 characters."""
        with pytest.raises(ValueError, match="Task title cannot exceed 200 characters"):
            Task(
                id=TaskId(value=1),
                title="a" * 201,
                description="Test",
                status=TaskStatus.PENDING,
                created_at=datetime.now(),
                updated_at=datetime.now()
            )
    
    def test_mark_as_completed(self):
        """Test marking task as completed."""
        task = Task(
            id=TaskId(value=1),
            title="Test Task",
            description="Test",
            status=TaskStatus.PENDING,
            created_at=datetime.now(),
            updated_at=datetime.now()
        )
        
        task.mark_as_completed()
        
        assert task.status == TaskStatus.COMPLETED
        assert task.is_completed()
    
    def test_mark_as_pending(self):
        """Test marking task as pending."""
        task = Task(
            id=TaskId(value=1),
            title="Test Task",
            description="Test",
            status=TaskStatus.COMPLETED,
            created_at=datetime.now(),
            updated_at=datetime.now()
        )
        
        task.mark_as_pending()
        
        assert task.status == TaskStatus.PENDING
        assert not task.is_completed()
    
    def test_update_details(self):
        """Test updating task details."""
        task = Task(
            id=TaskId(value=1),
            title="Original Title",
            description="Original Description",
            status=TaskStatus.PENDING,
            created_at=datetime.now(),
            updated_at=datetime.now()
        )
        
        task.update_details(title="New Title", description="New Description")
        
        assert task.title == "New Title"
        assert task.description == "New Description"


class TestTaskId:
    """Test cases for TaskId value object."""
    
    def test_create_valid_task_id(self):
        """Test creating a valid task ID."""
        task_id = TaskId(value=1)
        assert task_id.value == 1
        assert int(task_id) == 1
        assert str(task_id) == "1"
    
    def test_task_id_must_be_positive(self):
        """Test that task ID must be positive."""
        with pytest.raises(ValueError, match="Task ID must be positive"):
            TaskId(value=0)
        
        with pytest.raises(ValueError, match="Task ID must be positive"):
            TaskId(value=-1)
    
    def test_task_id_immutability(self):
        """Test that TaskId is immutable."""
        task_id = TaskId(value=1)
        
        with pytest.raises(AttributeError):
            task_id.value = 2


class TestTaskStatus:
    """Test cases for TaskStatus value object."""
    
    def test_task_status_values(self):
        """Test TaskStatus enum values."""
        assert TaskStatus.PENDING.value == "pending"
        assert TaskStatus.COMPLETED.value == "completed"
    
    def test_from_string(self):
        """Test creating TaskStatus from string."""
        assert TaskStatus.from_string("pending") == TaskStatus.PENDING
        assert TaskStatus.from_string("completed") == TaskStatus.COMPLETED
        assert TaskStatus.from_string("PENDING") == TaskStatus.PENDING
    
    def test_from_string_invalid(self):
        """Test creating TaskStatus from invalid string."""
        with pytest.raises(ValueError, match="Invalid task status"):
            TaskStatus.from_string("invalid")
