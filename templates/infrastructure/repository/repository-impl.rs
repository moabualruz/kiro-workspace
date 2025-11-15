use async_trait::async_trait;
use sqlx::{PgPool, Postgres, Row};
use std::sync::Arc;

use crate::domain::entities::{{entity_name}}::{{EntityName}};
use crate::domain::repositories::{{entity_name}}_repository::{{EntityName}}Repository;
use crate::domain::value_objects::{{id_type}}::{{IdType}};

/// SQLx implementation of {{EntityName}}Repository.
/// This is an adapter that implements the repository port using SQLx.
pub struct Sqlx{{EntityName}}Repository {
    pool: Arc<PgPool>,
}

impl Sqlx{{EntityName}}Repository {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl {{EntityName}}Repository for Sqlx{{EntityName}}Repository {
    async fn save(&self, {{entity_name}}: &{{EntityName}}) -> Result<{{EntityName}}, RepositoryError> {
        // Check if entity exists
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM {{table_name}} WHERE id = $1)"
        )
        .bind({{entity_name}}.id().value())
        .fetch_one(self.pool.as_ref())
        .await
        .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        if exists {
            // Update existing
            sqlx::query(
                r#"
                UPDATE {{table_name}}
                SET /* add fields here */
                    updated_at = $2
                WHERE id = $1
                "#
            )
            .bind({{entity_name}}.id().value())
            .bind({{entity_name}}.updated_at())
            .execute(self.pool.as_ref())
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        } else {
            // Insert new
            sqlx::query(
                r#"
                INSERT INTO {{table_name}} (id, /* add fields here */ created_at, updated_at)
                VALUES ($1, /* add values here */ $2, $3)
                "#
            )
            .bind({{entity_name}}.id().value())
            .bind({{entity_name}}.created_at())
            .bind({{entity_name}}.updated_at())
            .execute(self.pool.as_ref())
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        }

        self.find_by_id({{entity_name}}.id())
            .await?
            .ok_or_else(|| RepositoryError::NotFound(format!("{{EntityName}} not found after save")))
    }

    async fn find_by_id(&self, id: &{{IdType}}) -> Result<Option<{{EntityName}}>, RepositoryError> {
        let row = sqlx::query(
            "SELECT * FROM {{table_name}} WHERE id = $1"
        )
        .bind(id.value())
        .fetch_optional(self.pool.as_ref())
        .await
        .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        match row {
            Some(row) => {
                let entity = self.row_to_entity(&row)?;
                Ok(Some(entity))
            }
            None => Ok(None),
        }
    }

    async fn find_all(&self) -> Result<Vec<{{EntityName}}>, RepositoryError> {
        let rows = sqlx::query(
            "SELECT * FROM {{table_name}} ORDER BY created_at DESC"
        )
        .fetch_all(self.pool.as_ref())
        .await
        .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        rows.iter()
            .map(|row| self.row_to_entity(row))
            .collect()
    }

    async fn delete(&self, id: &{{IdType}}) -> Result<bool, RepositoryError> {
        let result = sqlx::query(
            "DELETE FROM {{table_name}} WHERE id = $1"
        )
        .bind(id.value())
        .execute(self.pool.as_ref())
        .await
        .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        Ok(result.rows_affected() > 0)
    }

    async fn exists(&self, id: &{{IdType}}) -> Result<bool, RepositoryError> {
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM {{table_name}} WHERE id = $1)"
        )
        .bind(id.value())
        .fetch_one(self.pool.as_ref())
        .await
        .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        Ok(exists)
    }

    // Add custom query methods here
    // Example:
    // async fn find_by_{{property1}}(&self, {{property1}}: &{{Property1Type}}) -> Result<Vec<{{EntityName}}>, RepositoryError> {
    //     let rows = sqlx::query(
    //         "SELECT * FROM {{table_name}} WHERE {{property1}} = $1"
    //     )
    //     .bind({{property1}}.value())
    //     .fetch_all(self.pool.as_ref())
    //     .await
    //     .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
    //
    //     rows.iter()
    //         .map(|row| self.row_to_entity(row))
    //         .collect()
    // }
}

impl Sqlx{{EntityName}}Repository {
    /// Convert database row to domain entity
    fn row_to_entity(&self, row: &sqlx::postgres::PgRow) -> Result<{{EntityName}}, RepositoryError> {
        let id: String = row.try_get("id")
            .map_err(|e| RepositoryError::MappingError(e.to_string()))?;
        
        // Add other fields here
        
        let created_at: chrono::DateTime<chrono::Utc> = row.try_get("created_at")
            .map_err(|e| RepositoryError::MappingError(e.to_string()))?;
        let updated_at: chrono::DateTime<chrono::Utc> = row.try_get("updated_at")
            .map_err(|e| RepositoryError::MappingError(e.to_string()))?;

        {{EntityName}}::new(
            {{IdType}}::from(id),
            // Add other fields here
            created_at,
            updated_at,
        )
        .map_err(|e| RepositoryError::MappingError(e.to_string()))
    }
}

/// Repository error types
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    DatabaseError(String),
    
    #[error("Entity not found: {0}")]
    NotFound(String),
    
    #[error("Mapping error: {0}")]
    MappingError(String),
    
    #[error("Transaction error: {0}")]
    TransactionError(String),
}
