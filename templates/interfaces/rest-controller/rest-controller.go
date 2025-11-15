package http

import (
	"net/http"
	"strconv"

	"github.com/gin-gonic/gin"
	// Echo alternative: "github.com/labstack/echo/v4"
	// Fiber alternative: "github.com/gofiber/fiber/v2"

	"{{module}}/application/commands"
	"{{module}}/application/queries"
	"{{module}}/application/usecases"
	"{{module}}/domain/errors"
	"{{module}}/interfaces/http/dto"
)

// {{EntityName}}Controller handles HTTP requests for {{EntityName}} operations.
//
// This controller is a primary adapter in hexagonal architecture.
// It handles HTTP requests/responses and delegates business logic to use cases.
//
// Responsibilities:
// - Route HTTP requests to appropriate handlers
// - Validate incoming requests
// - Invoke application layer use cases
// - Map domain results to HTTP responses
// - Handle errors and return appropriate status codes
type {{EntityName}}Controller struct {
	create{{EntityName}}UseCase *usecases.Create{{EntityName}}UseCase
	get{{EntityName}}UseCase    *usecases.Get{{EntityName}}UseCase
	update{{EntityName}}UseCase *usecases.Update{{EntityName}}UseCase
	delete{{EntityName}}UseCase *usecases.Delete{{EntityName}}UseCase
	list{{EntityName}}sUseCase  *usecases.List{{EntityName}}sUseCase
}

// New{{EntityName}}Controller creates a new {{EntityName}}Controller instance.
func New{{EntityName}}Controller(
	create{{EntityName}}UseCase *usecases.Create{{EntityName}}UseCase,
	get{{EntityName}}UseCase *usecases.Get{{EntityName}}UseCase,
	update{{EntityName}}UseCase *usecases.Update{{EntityName}}UseCase,
	delete{{EntityName}}UseCase *usecases.Delete{{EntityName}}UseCase,
	list{{EntityName}}sUseCase *usecases.List{{EntityName}}sUseCase,
) *{{EntityName}}Controller {
	return &{{EntityName}}Controller{
		create{{EntityName}}UseCase: create{{EntityName}}UseCase,
		get{{EntityName}}UseCase:    get{{EntityName}}UseCase,
		update{{EntityName}}UseCase: update{{EntityName}}UseCase,
		delete{{EntityName}}UseCase: delete{{EntityName}}UseCase,
		list{{EntityName}}sUseCase:  list{{EntityName}}sUseCase,
	}
}

// RegisterRoutes registers all {{entityName}} routes with the Gin router.
//
// @title {{EntityName}} API
// @version 1.0
// @description API for managing {{entityName}}s
// @BasePath /api/v1
func (c *{{EntityName}}Controller) RegisterRoutes(router *gin.RouterGroup) {
	{{entityName}}s := router.Group("/{{entity-name}}s")
	{
		{{entityName}}s.POST("", c.Create{{EntityName}})
		{{entityName}}s.GET("/:id", c.Get{{EntityName}})
		{{entityName}}s.GET("", c.List{{EntityName}}s)
		{{entityName}}s.PUT("/:id", c.Update{{EntityName}})
		{{entityName}}s.DELETE("/:id", c.Delete{{EntityName}})
	}
}

// Create{{EntityName}} creates a new {{entityName}}.
//
// @Summary Create a new {{entityName}}
// @Description Creates a new {{entityName}} with the provided data
// @Tags {{EntityName}}
// @Accept json
// @Produce json
// @Param request body dto.Create{{EntityName}}Request true "{{EntityName}} creation request"
// @Success 201 {object} dto.{{EntityName}}Response "{{EntityName}} created successfully"
// @Failure 400 {object} map[string]string "Invalid request data"
// @Failure 500 {object} map[string]string "Internal server error"
// @Router /{{entity-name}}s [post]
func (c *{{EntityName}}Controller) Create{{EntityName}}(ctx *gin.Context) {
	var request dto.Create{{EntityName}}Request
	if err := ctx.ShouldBindJSON(&request); err != nil {
		ctx.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}

	command := commands.Create{{EntityName}}Command{
		Title:       request.Title,
		Description: request.Description,
		// Add other fields as needed
	}

	{{entityName}}, err := c.create{{EntityName}}UseCase.Execute(ctx.Request.Context(), command)
	if err != nil {
		if errors.IsValidationError(err) {
			ctx.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}
		ctx.JSON(http.StatusInternalServerError, gin.H{"error": "Failed to create {{entityName}}: " + err.Error()})
		return
	}

	response := dto.{{EntityName}}ResponseFromDomain({{entityName}})
	ctx.JSON(http.StatusCreated, response)
}

// Get{{EntityName}} retrieves a {{entityName}} by ID.
//
// @Summary Get {{entityName}} by ID
// @Description Retrieves a {{entityName}} by its unique identifier
// @Tags {{EntityName}}
// @Accept json
// @Produce json
// @Param id path string true "{{EntityName}} ID"
// @Success 200 {object} dto.{{EntityName}}Response "{{EntityName}} found"
// @Failure 404 {object} map[string]string "{{EntityName}} not found"
// @Failure 500 {object} map[string]string "Internal server error"
// @Router /{{entity-name}}s/{id} [get]
func (c *{{EntityName}}Controller) Get{{EntityName}}(ctx *gin.Context) {
	id := ctx.Param("id")

	query := queries.Get{{EntityName}}Query{
		ID: id,
	}

	{{entityName}}, err := c.get{{EntityName}}UseCase.Execute(ctx.Request.Context(), query)
	if err != nil {
		if errors.IsNotFoundError(err) {
			ctx.JSON(http.StatusNotFound, gin.H{"error": "{{EntityName}} with id " + id + " not found"})
			return
		}
		ctx.JSON(http.StatusInternalServerError, gin.H{"error": "Failed to retrieve {{entityName}}: " + err.Error()})
		return
	}

	response := dto.{{EntityName}}ResponseFromDomain({{entityName}})
	ctx.JSON(http.StatusOK, response)
}

// List{{EntityName}}s retrieves all {{entityName}}s with optional pagination.
//
// @Summary List all {{entityName}}s
// @Description Retrieves a paginated list of {{entityName}}s
// @Tags {{EntityName}}
// @Accept json
// @Produce json
// @Param page query int false "Page number" default(1)
// @Param limit query int false "Items per page" default(10)
// @Success 200 {array} dto.{{EntityName}}Response "{{EntityName}}s retrieved successfully"
// @Failure 500 {object} map[string]string "Internal server error"
// @Router /{{entity-name}}s [get]
func (c *{{EntityName}}Controller) List{{EntityName}}s(ctx *gin.Context) {
	page, _ := strconv.Atoi(ctx.DefaultQuery("page", "1"))
	limit, _ := strconv.Atoi(ctx.DefaultQuery("limit", "10"))

	query := queries.List{{EntityName}}sQuery{
		Page:  page,
		Limit: limit,
	}

	{{entityName}}s, err := c.list{{EntityName}}sUseCase.Execute(ctx.Request.Context(), query)
	if err != nil {
		ctx.JSON(http.StatusInternalServerError, gin.H{"error": "Failed to list {{entityName}}s: " + err.Error()})
		return
	}

	responses := make([]dto.{{EntityName}}Response, len({{entityName}}s))
	for i, {{entityName}} := range {{entityName}}s {
		responses[i] = dto.{{EntityName}}ResponseFromDomain({{entityName}})
	}

	ctx.JSON(http.StatusOK, responses)
}

// Update{{EntityName}} updates an existing {{entityName}}.
//
// @Summary Update {{entityName}}
// @Description Updates an existing {{entityName}} with the provided data
// @Tags {{EntityName}}
// @Accept json
// @Produce json
// @Param id path string true "{{EntityName}} ID"
// @Param request body dto.Update{{EntityName}}Request true "{{EntityName}} update request"
// @Success 200 {object} dto.{{EntityName}}Response "{{EntityName}} updated successfully"
// @Failure 400 {object} map[string]string "Invalid request data"
// @Failure 404 {object} map[string]string "{{EntityName}} not found"
// @Failure 500 {object} map[string]string "Internal server error"
// @Router /{{entity-name}}s/{id} [put]
func (c *{{EntityName}}Controller) Update{{EntityName}}(ctx *gin.Context) {
	id := ctx.Param("id")

	var request dto.Update{{EntityName}}Request
	if err := ctx.ShouldBindJSON(&request); err != nil {
		ctx.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}

	command := commands.Update{{EntityName}}Command{
		ID:          id,
		Title:       request.Title,
		Description: request.Description,
		// Add other fields as needed
	}

	{{entityName}}, err := c.update{{EntityName}}UseCase.Execute(ctx.Request.Context(), command)
	if err != nil {
		if errors.IsNotFoundError(err) {
			ctx.JSON(http.StatusNotFound, gin.H{"error": "{{EntityName}} with id " + id + " not found"})
			return
		}
		if errors.IsValidationError(err) {
			ctx.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}
		ctx.JSON(http.StatusInternalServerError, gin.H{"error": "Failed to update {{entityName}}: " + err.Error()})
		return
	}

	response := dto.{{EntityName}}ResponseFromDomain({{entityName}})
	ctx.JSON(http.StatusOK, response)
}

// Delete{{EntityName}} deletes a {{entityName}}.
//
// @Summary Delete {{entityName}}
// @Description Deletes a {{entityName}} by its unique identifier
// @Tags {{EntityName}}
// @Accept json
// @Produce json
// @Param id path string true "{{EntityName}} ID"
// @Success 204 "{{EntityName}} deleted successfully"
// @Failure 404 {object} map[string]string "{{EntityName}} not found"
// @Failure 500 {object} map[string]string "Internal server error"
// @Router /{{entity-name}}s/{id} [delete]
func (c *{{EntityName}}Controller) Delete{{EntityName}}(ctx *gin.Context) {
	id := ctx.Param("id")

	command := commands.Delete{{EntityName}}Command{
		ID: id,
	}

	err := c.delete{{EntityName}}UseCase.Execute(ctx.Request.Context(), command)
	if err != nil {
		if errors.IsNotFoundError(err) {
			ctx.JSON(http.StatusNotFound, gin.H{"error": "{{EntityName}} with id " + id + " not found"})
			return
		}
		ctx.JSON(http.StatusInternalServerError, gin.H{"error": "Failed to delete {{entityName}}: " + err.Error()})
		return
	}

	ctx.Status(http.StatusNoContent)
}

// ============================================================================
// Echo Alternative Implementation
// ============================================================================

/*
import "github.com/labstack/echo/v4"

func (c *{{EntityName}}Controller) RegisterRoutes(e *echo.Group) {
	{{entityName}}s := e.Group("/{{entity-name}}s")
	{{entityName}}s.POST("", c.Create{{EntityName}})
	{{entityName}}s.GET("/:id", c.Get{{EntityName}})
	{{entityName}}s.GET("", c.List{{EntityName}}s)
	{{entityName}}s.PUT("/:id", c.Update{{EntityName}})
	{{entityName}}s.DELETE("/:id", c.Delete{{EntityName}})
}

func (c *{{EntityName}}Controller) Create{{EntityName}}(ctx echo.Context) error {
	var request dto.Create{{EntityName}}Request
	if err := ctx.Bind(&request); err != nil {
		return ctx.JSON(http.StatusBadRequest, map[string]string{"error": err.Error()})
	}

	command := commands.Create{{EntityName}}Command{
		Title:       request.Title,
		Description: request.Description,
	}

	{{entityName}}, err := c.create{{EntityName}}UseCase.Execute(ctx.Request().Context(), command)
	if err != nil {
		if errors.IsValidationError(err) {
			return ctx.JSON(http.StatusBadRequest, map[string]string{"error": err.Error()})
		}
		return ctx.JSON(http.StatusInternalServerError, map[string]string{"error": "Failed to create {{entityName}}"})
	}

	response := dto.{{EntityName}}ResponseFromDomain({{entityName}})
	return ctx.JSON(http.StatusCreated, response)
}

// Similar implementations for other methods...
*/

// ============================================================================
// Fiber Alternative Implementation
// ============================================================================

/*
import "github.com/gofiber/fiber/v2"

func (c *{{EntityName}}Controller) RegisterRoutes(app *fiber.App) {
	{{entityName}}s := app.Group("/api/v1/{{entity-name}}s")
	{{entityName}}s.Post("/", c.Create{{EntityName}})
	{{entityName}}s.Get("/:id", c.Get{{EntityName}})
	{{entityName}}s.Get("/", c.List{{EntityName}}s)
	{{entityName}}s.Put("/:id", c.Update{{EntityName}})
	{{entityName}}s.Delete("/:id", c.Delete{{EntityName}})
}

func (c *{{EntityName}}Controller) Create{{EntityName}}(ctx *fiber.Ctx) error {
	var request dto.Create{{EntityName}}Request
	if err := ctx.BodyParser(&request); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(fiber.Map{"error": err.Error()})
	}

	command := commands.Create{{EntityName}}Command{
		Title:       request.Title,
		Description: request.Description,
	}

	{{entityName}}, err := c.create{{EntityName}}UseCase.Execute(ctx.Context(), command)
	if err != nil {
		if errors.IsValidationError(err) {
			return ctx.Status(fiber.StatusBadRequest).JSON(fiber.Map{"error": err.Error()})
		}
		return ctx.Status(fiber.StatusInternalServerError).JSON(fiber.Map{"error": "Failed to create {{entityName}}"})
	}

	response := dto.{{EntityName}}ResponseFromDomain({{entityName}})
	return ctx.Status(fiber.StatusCreated).JSON(response)
}

// Similar implementations for other methods...
*/
