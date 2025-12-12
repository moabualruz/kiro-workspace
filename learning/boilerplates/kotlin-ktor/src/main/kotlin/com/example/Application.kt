package com.example

import com.example.infrastructure.config.AppConfig
import com.example.infrastructure.di.appModule
import com.example.infrastructure.persistence.DatabaseFactory
import com.example.interfaces.http.taskRoutes
import io.ktor.serialization.kotlinx.json.*
import io.ktor.server.application.*
import io.ktor.server.engine.*
import io.ktor.server.netty.*
import io.ktor.server.plugins.contentnegotiation.*
import io.ktor.server.plugins.calllogging.*
import io.ktor.server.plugins.statuspages.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import io.ktor.http.*
import kotlinx.serialization.json.Json
import org.koin.ktor.plugin.Koin
import org.koin.logger.slf4jLogger
import org.slf4j.event.Level

fun main() {
    embeddedServer(Netty, port = 8080, host = "0.0.0.0", module = Application::module)
        .start(wait = true)
}

fun Application.module() {
    // Load configuration
    val appConfig = AppConfig.from(environment.config)
    
    // Initialize database
    DatabaseFactory.init(
        url = appConfig.database.url,
        driver = appConfig.database.driver,
        user = appConfig.database.user,
        password = appConfig.database.password
    )
    
    // Install Koin for dependency injection
    install(Koin) {
        slf4jLogger()
        modules(appModule)
    }
    
    // Install content negotiation for JSON
    install(ContentNegotiation) {
        json(Json {
            prettyPrint = true
            isLenient = true
            ignoreUnknownKeys = true
        })
    }
    
    // Install call logging
    install(CallLogging) {
        level = Level.INFO
        filter { call -> call.request.path().startsWith("/") }
    }
    
    // Install status pages for error handling
    install(StatusPages) {
        exception<Throwable> { call, cause ->
            call.application.environment.log.error("Unhandled exception", cause)
            call.respond(
                HttpStatusCode.InternalServerError,
                mapOf("error" to "Internal server error")
            )
        }
    }
    
    // Configure routing
    routing {
        get("/") {
            call.respondText("Kotlin Ktor Hexagonal Architecture API", ContentType.Text.Plain)
        }
        
        get("/health") {
            call.respond(HttpStatusCode.OK, mapOf("status" to "UP"))
        }
        
        taskRoutes()
    }
}
