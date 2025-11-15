"""Unit tests for Task entity."""
import pytest

from src.domain.entities.task import Task
from src.domain.value_objects.task_id import TaskId


class TestTask:
    """Test cases for Task entity."""
    
    def test_create_task_with_valid_data(self):
        """Test creating a task with valid data."""
        task = Task(
            title="Test Task",
            description="Test Description",
        )
        
        assert task.title == "Test Task"
        assert task.description == "Test Description"
        assert task.completed is False
        assert task.id is None
    
    def test_create_task_with_empty_title_raises_error(self):
        """Test that creating a task with empty title raises ValueError."""
        with pytest.raises(ValueError, match="Task title cannot be empty"):
            Task(title="", description="Test Description")
    
    def test_create_task_with_long_title_raises_error(self):
        """Test that creating a task with too long title raises ValueError."""
        long_title = "x" * 201
        with pytest.raises(ValueError, match="Task title cannot exceed 200 characters"):
            Task(title=long_title, description="Test Description")
    
    def test_create_task_with_long_description_raises_error(self):
        """Test that creating a task with too long description raises ValueError."""
        long_description = "x" * 1001
        with pytest.raises(ValueError, match="Task description cannot exceed 1000 characters"):
            Task(title="Test Task", description=long_description)
    
    def test_mark_as_completed(self):
        """Test marking a task as completed."""
        task = Task(title="Test Task", description="Test Description")
        
        task.mark_as_completed()
        
        assert task.completed is True
    
    def test_mark_as_completed_when_already_completed_raises_error(self):
        """Test that marking an already completed task raises ValueError."""
        task = Task(title="Test Task", description="Test Description", completed=True)
        
        with pytest.raises(ValueError, match="Task is already completed"):
            task.mark_as_completed()
    
    def test_mark_as_incomplete(self):
        """Test marking a task as incomplete."""
        task = Task(title="Test Task", description="Test Description", completed=True)
        
        task.mark_as_incomplete()
        
        assert task.completed is False
    
    def test_mark_as_incomplete_when_already_incomplete_raises_error(self):
        """Test that marking an already incomplete task raises ValueError."""
        task = Task(title="Test Task", description="Test Description")
        
        with pytest.raises(ValueError, match="Task is already incomplete"):
            task.mark_as_incomplete()
    
    def test_update_title(self):
        """Test updating task title."""
        task = Task(title="Old Title", description="Test Description")
        
        task.update_title("New Title")
        
        assert task.title == "New Title"
    
    def test_update_title_with_empty_string_raises_error(self):
        """Test that updating title with empty string raises ValueError."""
        task = Task(title="Test Task", description="Test Description")
        
        with pytest.raises(ValueError, match="Task title cannot be empty"):
            task.update_title("")
    
    def test_update_description(self):
        """Test updating task description."""
        task = Task(title="Test Task", description="Old Description")
        
        task.update_description("New Description")
        
        assert task.description == "New Description"
    
    def test_task_equality_with_same_id(self):
        """Test that tasks with same ID are equal."""
        task1 = Task(title="Task 1", description="Description 1", id=TaskId(1))
        task2 = Task(title="Task 2", description="Description 2", id=TaskId(1))
        
        assert task1 == task2
    
    def test_task_equality_with_different_id(self):
        """Test that tasks with different IDs are not equal."""
        task1 = Task(title="Task 1", description="Description 1", id=TaskId(1))
        task2 = Task(title="Task 2", description="Description 2", id=TaskId(2))
        
        assert task1 != task2
    
    def test_task_equality_with_no_id(self):
        """Test that tasks without IDs are not equal."""
        task1 = Task(title="Task 1", description="Description 1")
        task2 = Task(title="Task 2", description="Description 2")
        
        assert task1 != task2
