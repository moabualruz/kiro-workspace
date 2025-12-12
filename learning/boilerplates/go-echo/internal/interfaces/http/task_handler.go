package http

import (
	"net/http"

	"github.com/example/go-echo/internal/application/dto"
	"github.com/example/go-echo/internal/application/usecases"
	"github.com/example/go-echo/internal/domain/valueobjects"
	"github.com/labstack/echo/v4"
)

// TaskHandler handles HTTP requests for tasks
type TaskHandler struct {
	createUseCase   *usecases.CreateTaskUseCase
	getUseCase      *usecases.GetTaskUseCase
	listUseCase     *usecases.ListTasksUseCase
	completeUseCase *usecases.CompleteTaskUseCase
	deleteUseCase   *usecases.DeleteTaskUseCase
}

// NewTaskHandler creates a new handler
func NewTaskHandler(
	createUC *usecases.CreateTaskUseCase,
	getUC *usecases.GetTaskUseCase,
	listUC *usecases.ListTasksUseCase,
	completeUC *usecases.CompleteTaskUseCase,
	deleteUC *usecases.DeleteTaskUseCase,
) *TaskHandler {
	return &TaskHandler{
		createUseCase:   createUC,
		getUseCase:      getUC,
		listUseCase:     listUC,
		completeUseCase: completeUC,
		deleteUseCase:   deleteUC,
	}
}

// ListTasks handles GET /api/tasks
func (h *TaskHandler) ListTasks(c echo.Context) error {
	tasks, err := h.listUseCase.Execute()
	if err != nil {
		return c.JSON(http.StatusInternalServerError, map[string]string{"error": err.Error()})
	}

	return c.JSON(http.StatusOK, tasks)
}

// GetTask handles GET /api/tasks/:id
func (h *TaskHandler) GetTask(c echo.Context) error {
	id, err := valueobjects.TaskIDFromString(c.Param("id"))
	if err != nil {
		return c.JSON(http.StatusBadRequest, map[string]string{"error": "invalid task ID"})
	}

	task, err := h.getUseCase.Execute(id)
	if err != nil {
		if err.Error() == "task not found" {
			return c.JSON(http.StatusNotFound, map[string]string{"error": "task not found"})
		}
		return c.JSON(http.StatusInternalServerError, map[string]string{"error": err.Error()})
	}

	return c.JSON(http.StatusOK, task)
}

// CreateTask handles POST /api/tasks
func (h *TaskHandler) CreateTask(c echo.Context) error {
	var req dto.CreateTaskRequest
	if err := c.Bind(&req); err != nil {
		return c.JSON(http.StatusBadRequest, map[string]string{"error": err.Error()})
	}

	task, err := h.createUseCase.Execute(req)
	if err != nil {
		return c.JSON(http.StatusBadRequest, map[string]string{"error": err.Error()})
	}

	return c.JSON(http.StatusCreated, task)
}

// CompleteTask handles PATCH /api/tasks/:id/complete
func (h *TaskHandler) CompleteTask(c echo.Context) error {
	id, err := valueobjects.TaskIDFromString(c.Param("id"))
	if err != nil {
		return c.JSON(http.StatusBadRequest, map[string]string{"error": "invalid task ID"})
	}

	task, err := h.completeUseCase.Execute(id)
	if err != nil {
		if err.Error() == "task not found" {
			return c.JSON(http.StatusNotFound, map[string]string{"error": "task not found"})
		}
		return c.JSON(http.StatusConflict, map[string]string{"error": err.Error()})
	}

	return c.JSON(http.StatusOK, task)
}

// DeleteTask handles DELETE /api/tasks/:id
func (h *TaskHandler) DeleteTask(c echo.Context) error {
	id, err := valueobjects.TaskIDFromString(c.Param("id"))
	if err != nil {
		return c.JSON(http.StatusBadRequest, map[string]string{"error": "invalid task ID"})
	}

	if err := h.deleteUseCase.Execute(id); err != nil {
		if err.Error() == "task not found" {
			return c.JSON(http.StatusNotFound, map[string]string{"error": "task not found"})
		}
		return c.JSON(http.StatusInternalServerError, map[string]string{"error": err.Error()})
	}

	return c.NoContent(http.StatusNoContent)
}
