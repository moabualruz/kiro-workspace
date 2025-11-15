package http

import (
	"github.com/example/go-fiber/internal/application/dto"
	"github.com/example/go-fiber/internal/application/usecases"
	"github.com/example/go-fiber/internal/domain/valueobjects"
	"github.com/gofiber/fiber/v3"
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
func (h *TaskHandler) ListTasks(c fiber.Ctx) error {
	tasks, err := h.listUseCase.Execute()
	if err != nil {
		return c.Status(fiber.StatusInternalServerError).JSON(fiber.Map{
			"error": err.Error(),
		})
	}

	return c.JSON(tasks)
}

// GetTask handles GET /api/tasks/:id
func (h *TaskHandler) GetTask(c fiber.Ctx) error {
	id, err := valueobjects.TaskIDFromString(c.Params("id"))
	if err != nil {
		return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
			"error": "invalid task ID",
		})
	}

	task, err := h.getUseCase.Execute(id)
	if err != nil {
		if err.Error() == "task not found" {
			return c.Status(fiber.StatusNotFound).JSON(fiber.Map{
				"error": "task not found",
			})
		}
		return c.Status(fiber.StatusInternalServerError).JSON(fiber.Map{
			"error": err.Error(),
		})
	}

	return c.JSON(task)
}

// CreateTask handles POST /api/tasks
func (h *TaskHandler) CreateTask(c fiber.Ctx) error {
	var req dto.CreateTaskRequest
	if err := c.Bind().JSON(&req); err != nil {
		return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
			"error": err.Error(),
		})
	}

	task, err := h.createUseCase.Execute(req)
	if err != nil {
		return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
			"error": err.Error(),
		})
	}

	return c.Status(fiber.StatusCreated).JSON(task)
}

// CompleteTask handles PATCH /api/tasks/:id/complete
func (h *TaskHandler) CompleteTask(c fiber.Ctx) error {
	id, err := valueobjects.TaskIDFromString(c.Params("id"))
	if err != nil {
		return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
			"error": "invalid task ID",
		})
	}

	task, err := h.completeUseCase.Execute(id)
	if err != nil {
		if err.Error() == "task not found" {
			return c.Status(fiber.StatusNotFound).JSON(fiber.Map{
				"error": "task not found",
			})
		}
		return c.Status(fiber.StatusConflict).JSON(fiber.Map{
			"error": err.Error(),
		})
	}

	return c.JSON(task)
}

// DeleteTask handles DELETE /api/tasks/:id
func (h *TaskHandler) DeleteTask(c fiber.Ctx) error {
	id, err := valueobjects.TaskIDFromString(c.Params("id"))
	if err != nil {
		return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
			"error": "invalid task ID",
		})
	}

	if err := h.deleteUseCase.Execute(id); err != nil {
		if err.Error() == "task not found" {
			return c.Status(fiber.StatusNotFound).JSON(fiber.Map{
				"error": "task not found",
			})
		}
		return c.Status(fiber.StatusInternalServerError).JSON(fiber.Map{
			"error": err.Error(),
		})
	}

	return c.SendStatus(fiber.StatusNoContent)
}
