"""Integration tests for TaskRepository."""
import pytest

from src.domain.entities.task import Task
from src.domain.value_objects.task_id import TaskId
from src.infrastructure.database import db
from src.infrastructure.persistence.sqlalchemy_task_repository import (
    SQLAlchemyTaskRepository,
)
from src.main import create_app


@pytest.fixture
def app():
    """Create application for testing."""
    app = create_app("testing")
    return app


@pytest.fixture
def client(app):
    """Create test client."""
    return app.test_client()


@pytest.fixture
def repository(app):
    """Create repository for testing."""
    with app.app_context():
        # Clear database
        db.drop_all()
        db.create_all()
        
        yield SQLAlchemyTaskRepository(db.session)
        
        # Cleanup
        db.session.remove()
        db.drop_all()


class TestSQLAlchemyTaskRepository:
    """Test cases for SQLAlchemyTaskRepository."""
    
    def test_save_new_task(self, app, repository):
        """Test saving a new task."""
        with app.app_context():
            task = Task(title="Test Task", description="Test Description")
            
            saved_task = repository.save(task)
            
            assert saved_task.id is not None
            assert saved_task.title == "Test Task"
            assert saved_task.description == "Test Description"
            assert saved_task.completed is False
    
    def test_save_existing_task(self, app, repository):
        """Test updating an existing task."""
        with app.app_context():
            # Create task
            task = Task(title="Original Title", description="Original Description")
            saved_task = repository.save(task)
            task_id = saved_task.id
            
            # Update task
            saved_task.update_title("Updated Title")
            updated_task = repository.save(saved_task)
            
            assert updated_task.id == task_id
            assert updated_task.title == "Updated Title"
    
    def test_find_by_id_existing_task(self, app, repository):
        """Test finding an existing task by ID."""
        with app.app_context():
            # Create task
            task = Task(title="Test Task", description="Test Description")
            saved_task = repository.save(task)
            
            # Find task
            found_task = repository.find_by_id(saved_task.id)
            
            assert found_task is not None
            assert found_task.id == saved_task.id
            assert found_task.title == "Test Task"
    
    def test_find_by_id_non_existing_task(self, app, repository):
        """Test finding a non-existing task returns None."""
        with app.app_context():
            found_task = repository.find_by_id(TaskId(999))
            
            assert found_task is None
    
    def test_find_all_empty(self, app, repository):
        """Test finding all tasks when repository is empty."""
        with app.app_context():
            tasks = repository.find_all()
            
            assert len(tasks) == 0
    
    def test_find_all_with_tasks(self, app, repository):
        """Test finding all tasks."""
        with app.app_context():
            # Create tasks
            task1 = Task(title="Task 1", description="Description 1")
            task2 = Task(title="Task 2", description="Description 2")
            repository.save(task1)
            repository.save(task2)
            
            # Find all
            tasks = repository.find_all()
            
            assert len(tasks) == 2
    
    def test_delete_existing_task(self, app, repository):
        """Test deleting an existing task."""
        with app.app_context():
            # Create task
            task = Task(title="Test Task", description="Test Description")
            saved_task = repository.save(task)
            
            # Delete task
            result = repository.delete(saved_task.id)
            
            assert result is True
            assert repository.find_by_id(saved_task.id) is None
    
    def test_delete_non_existing_task(self, app, repository):
        """Test deleting a non-existing task returns False."""
        with app.app_context():
            result = repository.delete(TaskId(999))
            
            assert result is False
    
    def test_exists_with_existing_task(self, app, repository):
        """Test checking existence of an existing task."""
        with app.app_context():
            # Create task
            task = Task(title="Test Task", description="Test Description")
            saved_task = repository.save(task)
            
            # Check existence
            exists = repository.exists(saved_task.id)
            
            assert exists is True
    
    def test_exists_with_non_existing_task(self, app, repository):
        """Test checking existence of a non-existing task."""
        with app.app_context():
            exists = repository.exists(TaskId(999))
            
            assert exists is False
