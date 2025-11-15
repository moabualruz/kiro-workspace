"""Database setup and initialization."""
from flask_sqlalchemy import SQLAlchemy

# Create SQLAlchemy instance
db = SQLAlchemy()


def init_db(app):
    """
    Initialize database with Flask app.
    
    Args:
        app: Flask application instance
    """
    db.init_app(app)
    
    with app.app_context():
        # Import models to ensure they're registered
        from .persistence.models import TaskModel  # noqa: F401
        
        # Create tables
        db.create_all()
