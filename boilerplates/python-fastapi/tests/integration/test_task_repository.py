"""Integration tests for TaskRepository."""

import pytest
from sqlalchemy.ext.asyncio import AsyncSession

from src.domain.entities.task import Task
from src.domain.value_objects.task_id import TaskId
from src.domain.value_objects.task_status import TaskStatus
from src.infrastructure.persistence.sqlalchemy_task_repository import SQLAlchemyTaskRepository


class TestSQLAlchemyTaskRepository:
    """Test suite for SQLAlchemyTaskRepository."""

    @pytest.fixture
    def repository(self, db_session: AsyncSession):
        """Create repository instance."""
        return SQLAlchemyTaskRepository(db_session)

    async def test_save_new_task(self, repository: SQLAlchemyTaskRepository):
        """Test saving a new task."""
        task = Task(
            task_id=TaskId.generate(),
            title="Test Task",
            description="Test Description",
        )

        saved_task = await repository.save(task)

        assert saved_task.id == task.id
        assert saved_task.title == task.title
        assert saved_task.description == task.description

    async def test_find_by_id(self, repository: SQLAlchemyTaskRepository):
        """Test finding a task by ID."""
        task = Task(
            task_id=TaskId.generate(),
            title="Test Task",
        )
        await repository.save(task)

        found_task = await repository.find_by_id(task.id)

        assert found_task is not None
        assert found_task.id == task.id
        assert found_task.title == task.title

    async def test_find_by_id_not_found(self, repository: SQLAlchemyTaskRepository):
        """Test finding a non-existent task returns None."""
        non_existent_id = TaskId.generate()

        found_task = await repository.find_by_id(non_existent_id)

        assert found_task is None

    async def test_find_all(self, repository: SQLAlchemyTaskRepository):
        """Test finding all tasks."""
        task1 = Task(task_id=TaskId.generate(), title="Task 1")
        task2 = Task(task_id=TaskId.generate(), title="Task 2")

        await repository.save(task1)
        await repository.save(task2)

        tasks = await repository.find_all()

        assert len(tasks) == 2
        assert any(t.id == task1.id for t in tasks)
        assert any(t.id == task2.id for t in tasks)

    async def test_delete_existing_task(self, repository: SQLAlchemyTaskRepository):
        """Test deleting an existing task."""
        task = Task(task_id=TaskId.generate(), title="Test Task")
        await repository.save(task)

        deleted = await repository.delete(task.id)

        assert deleted is True
        found_task = await repository.find_by_id(task.id)
        assert found_task is None

    async def test_delete_non_existent_task(self, repository: SQLAlchemyTaskRepository):
        """Test deleting a non-existent task returns False."""
        non_existent_id = TaskId.generate()

        deleted = await repository.delete(non_existent_id)

        assert deleted is False

    async def test_exists(self, repository: SQLAlchemyTaskRepository):
        """Test checking if task exists."""
        task = Task(task_id=TaskId.generate(), title="Test Task")
        await repository.save(task)

        exists = await repository.exists(task.id)

        assert exists is True

    async def test_exists_non_existent(self, repository: SQLAlchemyTaskRepository):
        """Test checking if non-existent task exists."""
        non_existent_id = TaskId.generate()

        exists = await repository.exists(non_existent_id)

        assert exists is False

    async def test_update_existing_task(self, repository: SQLAlchemyTaskRepository):
        """Test updating an existing task."""
        task = Task(task_id=TaskId.generate(), title="Original Title")
        await repository.save(task)

        task.update_title("Updated Title")
        task.mark_as_completed()

        updated_task = await repository.save(task)

        assert updated_task.title == "Updated Title"
        assert updated_task.status == TaskStatus.COMPLETED
