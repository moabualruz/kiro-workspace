package main

import (
	"log"
	"os"

	"github.com/example/go-gin/internal/application/usecases"
	"github.com/example/go-gin/internal/infrastructure/persistence"
	"github.com/example/go-gin/internal/interfaces/http"
	"github.com/gin-gonic/gin"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

func main() {
	// Database connection
	dsn := os.Getenv("DATABASE_URL")
	if dsn == "" {
		dsn = "host=localhost user=user password=password dbname=go_gin port=5432 sslmode=disable"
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

	// Setup router
	router := gin.Default()

	router.GET("/", func(c *gin.Context) {
		c.JSON(200, gin.H{"message": "Go Gin Hexagonal Architecture API"})
	})

	router.GET("/health", func(c *gin.Context) {
		c.JSON(200, gin.H{"status": "OK"})
	})

	api := router.Group("/api")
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
	if err := router.Run(":" + port); err != nil {
		log.Fatal("Failed to start server:", err)
	}
}
