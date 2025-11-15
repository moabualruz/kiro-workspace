"""Django ORM models for tasks."""
from django.db import models


class TaskModel(models.Model):
    """
    Django ORM model for Task.
    
    This is the infrastructure layer representation of a task.
    It's separate from the domain entity to maintain clean architecture.
    """
    
    title = models.CharField(max_length=200)
    description = models.TextField(blank=True)
    status = models.CharField(
        max_length=20,
        choices=[
            ('pending', 'Pending'),
            ('completed', 'Completed'),
        ],
        default='pending'
    )
    created_at = models.DateTimeField(auto_now_add=True)
    updated_at = models.DateTimeField(auto_now=True)
    
    class Meta:
        db_table = 'tasks'
        ordering = ['-created_at']
        verbose_name = 'Task'
        verbose_name_plural = 'Tasks'
    
    def __str__(self) -> str:
        """String representation."""
        return f"{self.title} ({self.status})"
