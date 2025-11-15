package entities

import (
	"testing"

	"github.com/example/go-fiber/internal/domain/valueobjects"
)

func TestNewTask(t *testing.T) {
	t.Run("creates task with valid data", func(t *testing.T) {
		task, err := NewTask("Test Task", "Test Description")

		if err != nil {
			t.Errorf("expected no error, got %v", err)
		}
		if task == nil {
			t.Fatal("expected task to be created")
		}
		if task.Title() != "Test Task" {
			t.Errorf("expected title 'Test Task', got '%s'", task.Title())
		}
		if task.Status() != valueobjects.TaskStatusPending {
			t.Errorf("expected status pending, got %s", task.Status())
		}
	})

	t.Run("fails with empty title", func(t *testing.T) {
		task, err := NewTask("", "Description")

		if err == nil {
			t.Error("expected error for empty title")
		}
		if task != nil {
			t.Error("expected nil task")
		}
	})
}

func TestTask_Complete(t *testing.T) {
	t.Run("completes pending task", func(t *testing.T) {
		task, _ := NewTask("Test", "Description")

		err := task.Complete()

		if err != nil {
			t.Errorf("expected no error, got %v", err)
		}
		if !task.Status().IsCompleted() {
			t.Error("expected task to be completed")
		}
	})

	t.Run("fails to complete already completed task", func(t *testing.T) {
		task, _ := NewTask("Test", "Description")
		task.Complete()

		err := task.Complete()

		if err == nil {
			t.Error("expected error when completing already completed task")
		}
	})
}

func TestTask_UpdateTitle(t *testing.T) {
	t.Run("updates title successfully", func(t *testing.T) {
		task, _ := NewTask("Old Title", "Description")

		err := task.UpdateTitle("New Title")

		if err != nil {
			t.Errorf("expected no error, got %v", err)
		}
		if task.Title() != "New Title" {
			t.Errorf("expected title 'New Title', got '%s'", task.Title())
		}
	})

	t.Run("fails with empty title", func(t *testing.T) {
		task, _ := NewTask("Title", "Description")

		err := task.UpdateTitle("")

		if err == nil {
			t.Error("expected error for empty title")
		}
	})
}
