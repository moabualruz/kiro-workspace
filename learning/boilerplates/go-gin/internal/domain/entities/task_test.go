package entities

import (
	"testing"

	"github.com/example/go-gin/internal/domain/valueobjects"
)

func TestNewTask(t *testing.T) {
	desc := "Test description"
	task, err := NewTask("Test Task", &desc)

	if err != nil {
		t.Fatalf("Expected no error, got %v", err)
	}

	if task.Title() != "Test Task" {
		t.Errorf("Expected title 'Test Task', got '%s'", task.Title())
	}

	if task.Status() != valueobjects.StatusPending {
		t.Errorf("Expected status PENDING, got %s", task.Status())
	}
}

func TestTaskComplete(t *testing.T) {
	task, _ := NewTask("Test Task", nil)
	err := task.Complete()

	if err != nil {
		t.Fatalf("Expected no error, got %v", err)
	}

	if task.Status() != valueobjects.StatusCompleted {
		t.Errorf("Expected status COMPLETED, got %s", task.Status())
	}
}

func TestTaskValidation(t *testing.T) {
	tests := []struct {
		name        string
		title       string
		description *string
		expectError bool
	}{
		{"valid task", "Valid Title", nil, false},
		{"blank title", "", nil, true},
		{"title too long", string(make([]byte, 201)), nil, true},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			_, err := NewTask(tt.title, tt.description)
			if (err != nil) != tt.expectError {
				t.Errorf("Expected error: %v, got: %v", tt.expectError, err)
			}
		})
	}
}
