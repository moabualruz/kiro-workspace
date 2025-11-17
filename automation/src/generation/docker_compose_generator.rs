//! Docker Compose configuration generator
//!
//! Generates docker-compose.yml files for local development and simple deployments.

use crate::generation::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};

/// Docker Compose configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerComposeConfig {
    pub project_name: String,
    pub image: String,
    pub port: u16,
    pub environment_vars: Vec<(String, String)>,
    pub include_database: bool,
    pub database_type: Option<String>,
}

/// Docker Compose generator
pub struct DockerComposeGenerator;

impl DockerComposeGenerator {
    /// Generate docker-compose.yml
    pub fn generate(config: &DockerComposeConfig) -> GenerationResult<String> {
        let mut content = format!(
            r#"version: '3.8'

services:
  {}:
    image: {}
    ports:
      - "{}:{}
    environment:
"#,
            config.project_name, config.image, config.port, config.port
        );

        // Add environment variables
        for (key, value) in &config.environment_vars {
            content.push_str(&format!("      {}: {}\n", key, value));
        }

        // Add database service if needed
        if config.include_database {
            if let Some(db_type) = &config.database_type {
                content.push_str(&Self::get_database_service(db_type)?);
            }
        }

        content.push_str(&format!("\nnetworks:\n  default:\n    name: {}-network\n", config.project_name));

        Ok(content)
    }

    fn get_database_service(db_type: &str) -> GenerationResult<String> {
        match db_type.to_lowercase().as_str() {
            "postgresql" => Ok(
                r#"
  postgres:
    image: postgres:15-alpine
    environment:
      POSTGRES_DB: app_db
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 10s
      timeout: 5s
      retries: 5

volumes:
  postgres_data:
"#
                .to_string(),
            ),
            "mysql" => Ok(
                r#"
  mysql:
    image: mysql:8.0
    environment:
      MYSQL_DATABASE: app_db
      MYSQL_ROOT_PASSWORD: root
    ports:
      - "3306:3306"
    volumes:
      - mysql_data:/var/lib/mysql
    healthcheck:
      test: ["CMD", "mysqladmin", "ping", "-h", "localhost"]
      interval: 10s
      timeout: 5s
      retries: 5

volumes:
  mysql_data:
"#
                .to_string(),
            ),
            "redis" => Ok(
                r#"
  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5
"#
                .to_string(),
            ),
            _ => Err(GenerationError::template(
                format!("Unsupported database type: {}", db_type),
            )),
        }
    }
}
