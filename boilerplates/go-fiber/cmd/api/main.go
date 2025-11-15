package main

import (
	"log"
	"os"

	"github.com/example/go-fiber/internal/application/usecases"
	"github.com/example/go-fiber/internal/infrastructure/persistence"
	"github.com/example/go-fiber/internal/interfaces/http"
	"github.com/gofiber/fiber/v3"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

func main() {
	// Database connection
	dsn := os.Getenv("DATABASE_URL")
	if dsn == "" {
		dsn = "host=localhost user=user password=password dbname=go_fiber port=5432 sslmode=disable"
	}

	db, err := gorm.Open(postgres.Open(dsn), &gorm.Config{})
	if err != nil {
		log.Fatal("Failed to connect to database:", err)
	}

	// Auto-migrate
	if err := db.AutoMigrate(&persistence.TaskModel{}); err != nil {
		log.Fatal("Failed to migrate database:", err)
	}

	// Initialize repository
	taskRepo := persistence.NewGormTaskRepository(db)

	// Initialize use cases
	createUC := usecases.NewCreateTaskUseCase(taskRepo)
	getUC := usecases.NewGetTaskUseCase(taskRepo)
	listUC := usecases.NewListTasksUseCase(taskRepo)
	completeUC := usecases.NewCompleteTaskUseCase(taskRepo)
	deleteUC := usecases.NewDeleteTaskUseCase(taskRepo)

	// Initialize handler
	taskHandler := http.NewTaskHandler(createUC, getUC, listUC, completeUC, deleteUC)

	// Setup Fiber app
	app := fiber.New(fiber.Config{
		AppName: "Go Fiber Hexagonal Architecture API",
	})

	// Root endpoint
	app.Get("/", func(c fiber.Ctx) error {
		return c.JSON(fiber.Map{
			"message": "Go Fiber Hexagonal Architecture API",
		})
	})

	// Health check
	app.Get("/health", func(c fiber.Ctx) error {
		return c.JSON(fiber.Map{
			"status": "OK",
		})
	})

	// API routes
	api := app.Group("/api")
	api.Get("/tasks", taskHandler.ListTasks)
	api.Get("/tasks/:id", taskHandler.GetTask)
	api.Post("/tasks", taskHandler.CreateTask)
	api.Patch("/tasks/:id/complete", taskHandler.CompleteTask)
	api.Delete("/tasks/:id", taskHandler.DeleteTask)

	// Start server
	port := os.Getenv("PORT")
	if port == "" {
		port = "3000"
	}

	log.Printf("Starting server on port %s", port)
	if err := app.Listen(":" + port); err != nil {
		log.Fatal("Failed to start server:", err)
	}
}
