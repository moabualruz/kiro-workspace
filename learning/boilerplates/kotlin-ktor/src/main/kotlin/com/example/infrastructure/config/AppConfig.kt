package com.example.infrastructure.config

import io.ktor.server.config.*

/**
 * Application configuration holder.
 * Reads configuration from application.conf.
 */
data class AppConfig(
    val database: DatabaseConfig
) {
    companion object {
        fun from(config: ApplicationConfig): AppConfig {
            return AppConfig(
                database = DatabaseConfig(
                    url = config.property("database.url").getString(),
                    driver = config.property("database.driver").getString(),
                    user = config.property("database.user").getString(),
                    password = config.property("database.password").getString()
                )
            )
        }
    }
}

data class DatabaseConfig(
    val url: String,
    val driver: String,
    val user: String,
    val password: String
)
