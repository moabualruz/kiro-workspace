"""Unit tests for Task entity."""

import pytest
from datetime import datetime

from src.domain.entities.task import Task
from src.domain.value_objects.task_id import TaskId
from src.domain.value_objects.task_status import TaskStatus


class TestTask:
    """Test suite for Task entity."""

    def test_create_task_with_valid_data(self):
        """Test creating a task with valid data."""
        task_id = TaskId.generate()
        title = "Test Task"
        description = "Test Description"

        task = Task(
            task_id=task_id,
            title=title,
            description=description,
        )

        assert task.id == task_id
        assert task.title == title
        assert task.description == description
        assert task.status == TaskStatus.PENDING
        assert not task.is_completed
        assert isinstance(task.created_at, datetime)
        assert isinstance(task.updated_at, datetime)

    def test_create_task_with_empty_title_raises_error(self):
        """Test that creating a task with empty title raises ValueError."""
        task_id = TaskId.generate()

        with pytest.raises(ValueError, match="Task title cannot be empty"):
            Task(task_id=task_id, title="")

    def test_create_task_with_long_title_raises_error(self):
        """Test that creating a task with too long title raises ValueError."""
        task_id = TaskId.generate()
        long_title = "a" * 201

        with pytest.raises(ValueError, match="Task title cannot exceed 200 characters"):
            Task(task_id=task_id, title=long_title)

    def test_update_title(self):
        """Test updating task title."""
        task = Task(
            task_id=TaskId.generate(),
            title="Original Title",
        )
        original_updated_at = task.updated_at

        new_title = "Updated Title"
        task.update_title(new_title)

        assert task.title == new_title
        assert task.updated_at > original_updated_at

    def test_update_description(self):
        """Test updating task description."""
        task = Task(
            task_id=TaskId.generate(),
            title="Test Task",
            description="Original Description",
        )

        new_description = "Updated Description"
        task.update_description(new_description)

        assert task.description == new_description

    def test_mark_as_completed(self):
        """Test marking task as completed."""
        task = Task(
            task_id=TaskId.generate(),
            title="Test Task",
        )

        task.mark_as_completed()

        assert task.status == TaskStatus.COMPLETED
        assert task.is_completed

    def test_mark_as_in_progress(self):
        """Test marking task as in progress."""
        task = Task(
            task_id=TaskId.generate(),
            title="Test Task",
        )

        task.mark_as_in_progress()

        assert task.status == TaskStatus.IN_PROGRESS
        assert not task.is_completed

    def test_task_equality(self):
        """Test that tasks are equal by ID."""
        task_id = TaskId.generate()
        task1 = Task(task_id=task_id, title="Task 1")
        task2 = Task(task_id=task_id, title="Task 2")

        assert task1 == task2

    def test_task_inequality(self):
        """Test that tasks with different IDs are not equal."""
        task1 = Task(task_id=TaskId.generate(), title="Task 1")
        task2 = Task(task_id=TaskId.generate(), title="Task 2")

        assert task1 != task2
