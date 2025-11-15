"""SQLAlchemy database models."""
from datetime import datetime

from ..database import db


class TaskModel(db.Model):
    """SQLAlchemy model for Task entity."""
    
    __tablename__ = "tasks"
    
    id = db.Column(db.Integer, primary_key=True, autoincrement=True)
    title = db.Column(db.String(200), nullable=False)
    description = db.Column(db.String(1000), nullable=False)
    completed = db.Column(db.Boolean, default=False, nullable=False)
    created_at = db.Column(db.DateTime, default=datetime.utcnow, nullable=False)
    updated_at = db.Column(
        db.DateTime, default=datetime.utcnow, onupdate=datetime.utcnow, nullable=False
    )
    
    def __repr__(self) -> str:
        """String representation of the model."""
        return f"<TaskModel(id={self.id}, title='{self.title}', completed={self.completed})>"
