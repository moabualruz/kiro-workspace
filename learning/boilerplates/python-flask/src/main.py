"""Application factory and entry point."""
import os

from flask import Flask

from .infrastructure.config import get_config
from .infrastructure.database import db, init_db
from .infrastructure.persistence.sqlalchemy_task_repository import (
    SQLAlchemyTaskRepository,
)
from .interfaces.http import create_task_blueprint, register_error_handlers


def create_app(config_name: str = None) -> Flask:
    """
    Application factory for creating Flask app instances.
    
    This implements dependency injection by:
    1. Creating infrastructure components (database, repositories)
    2. Injecting them into blueprints
    3. Registering blueprints with the app
    
    Args:
        config_name: Configuration name (development, testing, production)
        
    Returns:
        Configured Flask application
    """
    # Determine configuration
    if config_name is None:
        config_name = os.environ.get("FLASK_ENV", "development")
    
    # Create Flask app
    app = Flask(__name__)
    
    # Load configuration
    config_class = get_config(config_name)
    app.config.from_object(config_class)
    
    # Initialize database
    db.init_app(app)
    
    with app.app_context():
        # Import models to register them
        from .infrastructure.persistence.models import TaskModel  # noqa: F401
        
        # Create tables
        db.create_all()
        
        # Create repository instance with scoped session
        task_repository = SQLAlchemyTaskRepository(db.session)
        
        # Register blueprints with dependency injection
        app.register_blueprint(create_task_blueprint(task_repository))
        
        # Register error handlers
        register_error_handlers(app)
    
    @app.route("/")
    def index():
        """Root endpoint."""
        return {
            "message": "Flask Hexagonal Architecture API",
            "version": "1.0.0",
            "endpoints": {
                "tasks": "/api/tasks",
            },
        }
    
    @app.route("/health")
    def health():
        """Health check endpoint."""
        return {"status": "healthy"}, 200
    
    return app


# For running with flask run command
app = create_app()


if __name__ == "__main__":
    app = create_app()
    app.run(host="0.0.0.0", port=5000, debug=True)
