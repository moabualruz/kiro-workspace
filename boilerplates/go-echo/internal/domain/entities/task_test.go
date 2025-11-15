package entities

import (
	"testing"

	"github.com/example/go-echo/internal/domain/valueobjects"
)

func TestNewTask(t *testing.T) {
	tests := []struct {
		name        string
		title       string
		description *string
		wantErr     bool
		expectedErr error
	}{
		{
			name:        "valid task with description",
			title:       "Test Task",
			description: stringPtr("Test description"),
			wantErr:     false,
		},
		{
			name:        "valid task without description",
			title:       "Test Task",
			description: nil,
			wantErr:     false,
		},
		{
			name:        "blank title",
			title:       "",
			description: nil,
			wantErr:     true,
			expectedErr: ErrBlankTitle,
		},
		{
			name:        "title too long",
			title:       string(make([]byte, 201)),
			description: nil,
			wantErr:     true,
			expectedErr: ErrTitleTooLong,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			task, err := NewTask(tt.title, tt.description)
			if (err != nil) != tt.wantErr {
				t.Errorf("NewTask() error = %v, wantErr %v", err, tt.wantErr)
				return
			}
			if tt.wantErr && err != tt.expectedErr {
				t.Errorf("NewTask() error = %v, expectedErr %v", err, tt.expectedErr)
			}
			if !tt.wantErr {
				if task.Status() != valueobjects.StatusPending {
					t.Errorf("NewTask() status = %v, want %v", task.Status(), valueobjects.StatusPending)
				}
			}
		})
	}
}

func TestTask_Complete(t *testing.T) {
	task, _ := NewTask("Test Task", nil)

	err := task.Complete()
	if err != nil {
		t.Errorf("Complete() error = %v, want nil", err)
	}

	if task.Status() != valueobjects.StatusCompleted {
		t.Errorf("Complete() status = %v, want %v", task.Status(), valueobjects.StatusCompleted)
	}

	// Try to complete again
	err = task.Complete()
	if err != ErrInvalidTransition {
		t.Errorf("Complete() error = %v, want %v", err, ErrInvalidTransition)
	}
}

func stringPtr(s string) *string {
	return &s
}
