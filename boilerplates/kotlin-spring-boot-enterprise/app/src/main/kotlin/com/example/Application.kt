package com.example

import org.springframework.boot.autoconfigure.SpringBootApplication
import org.springframework.boot.runApplication
import org.springframework.modulith.Modulith

/**
 * Main application class for the enterprise modular monolith.
 * 
 * This application can run in two modes:
 * 1. Monolith mode (default): All modules run in a single process
 * 2. Microservices mode: Each module can be deployed independently
 * 
 * Mode selection is controlled via Spring profiles and environment variables.
 */
@SpringBootApplication
@Modulith(
    systemName = "enterprise-app",
    sharedModules = ["com.example.shared"]
)
class Application

fun main(args: Array<String>) {
    runApplication<Application>(*args)
}
