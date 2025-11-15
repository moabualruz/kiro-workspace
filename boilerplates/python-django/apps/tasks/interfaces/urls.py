"""URL configuration for tasks app."""
from django.urls import path
from apps.tasks.interfaces import views

app_name = 'tasks'

urlpatterns = [
    path('', views.task_list, name='task-list'),
    path('<int:task_id>/', views.task_detail, name='task-detail'),
]
