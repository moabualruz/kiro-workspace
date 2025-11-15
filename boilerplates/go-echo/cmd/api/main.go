package main

import (
	"log"
	"os"

	"github.com/example/go-echo/internal/application/usecases"
	"github.com/example/go-echo/internal/infrastructure/persistence"
	"github.com/example/go-echo/internal/interfaces/http"
	"github.com/labstack/echo/v4"
	"github.com/labstack/echo/v4/middleware"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

func main() {
	// Database connection
	dsn := os.Getenv("DATABASE_URL")
	if dsn == "" {
		dsn = "host=localhost user=user password=password dbname=go_echo port=5432 sslmode=disable"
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

	// Setup Echo
	e := echo.New()

	// Middleware
	e.Use(middleware.Logger())
	e.Use(middleware.Recover())
	e.Use(middleware.CORS())

	// Routes
	e.GET("/", func(c echo.Context) error {
		return c.JSON(200, map[string]string{"message": "Go Echo Hexagonal Architecture API"})
	})

	e.GET("/health", func(c echo.Context) error {
		return c.JSON(200, map[string]string{"status": "OK"})
	})

	// API routes
	api := e.Group("/api")
	{
		api.GET("/tasks", taskHandler.ListTasks)
		api.GET("/tasks/:id", taskHandler.GetTask)
		api.POST("/tasks", taskHandler.CreateTask)
		api.PATCH("/tasks/:id/complete", taskHandler.CompleteTask)
		api.DELETE("/tasks/:id", taskHandler.DeleteTask)
	}

	// Start server
	port := os.Getenv("PORT")
	if port == "" {
		port = "8080"
	}

	log.Printf("Starting server on port %s", port)
	if err := e.Start(":" + port); err != nil {
		log.Fatal("Failed to start server:", err)
	}
}
