//! CRUD endpoint generator
//!
//! Generates REST CRUD endpoints for entities with validation and error handling.
//! Supports deterministic, reproducible code generation following workspace rules.

use crate::core::entity::Entity;
use crate::generation::{GenerationError, GenerationResult, TemplateRenderer};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// CRUD operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CrudOperation {
    Create,
    Read,
    Update,
    Delete,
    List,
}

impl CrudOperation {
    /// Get the HTTP method for this operation
    pub fn http_method(&self) -> &'static str {
        match self {
            CrudOperation::Create => "POST",
            CrudOperation::Read => "GET",
            CrudOperation::Update => "PUT",
            CrudOperation::Delete => "DELETE",
            CrudOperation::List => "GET",
        }
    }

    /// Get the operation name
    pub fn name(&self) -> &'static str {
        match self {
            CrudOperation::Create => "create",
            CrudOperation::Read => "read",
            CrudOperation::Update => "update",
            CrudOperation::Delete => "delete",
            CrudOperation::List => "list",
        }
    }
}

/// CRUD endpoint configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrudEndpointConfig {
    /// Entity name (singular)
    pub entity_name: String,
    /// Entity name (plural)
    pub entity_name_plural: String,
    /// Base path for endpoints (e.g., "/api/v1/users")
    pub base_path: String,
    /// Whether to include pagination
    pub include_pagination: bool,
    /// Whether to include filtering
    pub include_filtering: bool,
    /// Whether to include sorting
    pub include_sorting: bool,
    /// Response time requirement in milliseconds
    pub response_time_requirement_ms: u32,
    /// Minimum test coverage percentage
    pub min_test_coverage: u32,
}

impl CrudEndpointConfig {
    /// Create a new CRUD endpoint configuration
    pub fn new(entity_name: impl Into<String>, entity_name_plural: impl Into<String>) -> Self {
        let entity_name = entity_name.into();
        let entity_name_plural = entity_name_plural.into();
        let base_path = format!("/api/v1/{}", entity_name_plural.to_lowercase());

        CrudEndpointConfig {
            entity_name,
            entity_name_plural,
            base_path,
            include_pagination: true,
            include_filtering: true,
            include_sorting: true,
            response_time_requirement_ms: 200,
            min_test_coverage: 80,
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> GenerationResult<()> {
        if self.entity_name.is_empty() {
            return Err(GenerationError::template("Entity name cannot be empty"));
        }
        if self.entity_name_plural.is_empty() {
            return Err(GenerationError::template(
                "Entity name plural cannot be empty",
            ));
        }
        if self.base_path.is_empty() {
            return Err(GenerationError::template("Base path cannot be empty"));
        }
        if self.response_time_requirement_ms == 0 {
            return Err(GenerationError::template(
                "Response time requirement must be greater than 0",
            ));
        }
        if self.min_test_coverage > 100 {
            return Err(GenerationError::template(
                "Minimum test coverage cannot exceed 100%",
            ));
        }
        Ok(())
    }
}

/// Generated CRUD endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedCrudEndpoint {
    /// Operation type
    pub operation: CrudOperation,
    /// Endpoint path
    pub path: String,
    /// HTTP method
    pub method: String,
    /// Generated code
    pub code: String,
    /// Validation errors (if any)
    pub validation_errors: Vec<String>,
    /// Quality gate checks
    pub quality_checks: QualityGateChecks,
}

/// Quality gate checks for generated endpoints
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QualityGateChecks {
    /// Has error handling
    pub has_error_handling: bool,
    /// Has input validation
    pub has_input_validation: bool,
    /// Has logging
    pub has_logging: bool,
    /// Has authorization checks
    pub has_authorization: bool,
    /// Has documentation
    pub has_documentation: bool,
    /// Has tests
    pub has_tests: bool,
    /// Follows naming conventions
    pub follows_naming_conventions: bool,
    /// Has metrics/tracing
    pub has_metrics: bool,
}

impl QualityGateChecks {
    /// Check if all quality gates pass
    pub fn all_pass(&self) -> bool {
        self.has_error_handling
            && self.has_input_validation
            && self.has_logging
            && self.has_authorization
            && self.has_documentation
            && self.has_tests
            && self.follows_naming_conventions
            && self.has_metrics
    }

    /// Get list of failed checks
    pub fn failed_checks(&self) -> Vec<&'static str> {
        let mut failed = Vec::new();
        if !self.has_error_handling {
            failed.push("Missing error handling");
        }
        if !self.has_input_validation {
            failed.push("Missing input validation");
        }
        if !self.has_logging {
            failed.push("Missing logging");
        }
        if !self.has_authorization {
            failed.push("Missing authorization checks");
        }
        if !self.has_documentation {
            failed.push("Missing documentation");
        }
        if !self.has_tests {
            failed.push("Missing tests");
        }
        if !self.follows_naming_conventions {
            failed.push("Does not follow naming conventions");
        }
        if !self.has_metrics {
            failed.push("Missing metrics/tracing");
        }
        failed
    }
}

/// CRUD endpoint validator
pub struct CrudEndpointValidator;

impl CrudEndpointValidator {
    /// Validate a generated endpoint
    pub fn validate(code: &str, operation: CrudOperation) -> QualityGateChecks {
        QualityGateChecks {
            has_error_handling: Self::check_error_handling(code),
            has_input_validation: Self::check_input_validation(code, operation),
            has_logging: Self::check_logging(code),
            has_authorization: Self::check_authorization(code),
            has_documentation: Self::check_documentation(code),
            has_tests: Self::check_tests(code),
            follows_naming_conventions: Self::check_naming_conventions(code, operation),
            has_metrics: Self::check_metrics(code),
        }
    }

    fn check_error_handling(code: &str) -> bool {
        code.contains("try") && code.contains("catch") || code.contains("Result")
    }

    fn check_input_validation(code: &str, _operation: CrudOperation) -> bool {
        code.contains("validate") || code.contains("validation")
    }

    fn check_logging(code: &str) -> bool {
        code.contains("logger") || code.contains("log")
    }

    fn check_authorization(code: &str) -> bool {
        code.contains("auth")
            || code.contains("permission")
            || code.contains("role")
            || code.contains("req.user")
    }

    fn check_documentation(code: &str) -> bool {
        code.contains("///") || code.contains("/**") || code.contains("@")
    }

    fn check_tests(code: &str) -> bool {
        code.contains("test") || code.contains("spec")
    }

    fn check_naming_conventions(code: &str, operation: CrudOperation) -> bool {
        let operation_name = operation.name();
        code.contains(operation_name)
    }

    fn check_metrics(code: &str) -> bool {
        code.contains("metric") || code.contains("trace") || code.contains("span")
    }
}

/// CRUD generator
pub struct CrudGenerator {
    #[allow(dead_code)]
    renderer: TemplateRenderer,
}

impl CrudGenerator {
    /// Create a new CRUD generator
    pub fn new(renderer: TemplateRenderer) -> Self {
        CrudGenerator { renderer }
    }

    /// Generate CRUD endpoints for an entity
    pub fn generate_endpoints(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<Vec<GeneratedCrudEndpoint>> {
        // Validate configuration
        config.validate()?;

        // Validate entity
        entity
            .validate()
            .map_err(|e| GenerationError::template(format!("Entity validation failed: {}", e)))?;

        let mut endpoints = Vec::new();

        // Generate each CRUD operation
        endpoints.push(self.generate_create_endpoint(entity, config)?);
        endpoints.push(self.generate_read_endpoint(entity, config)?);
        endpoints.push(self.generate_update_endpoint(entity, config)?);
        endpoints.push(self.generate_delete_endpoint(entity, config)?);
        endpoints.push(self.generate_list_endpoint(entity, config)?);

        Ok(endpoints)
    }

    /// Generate CREATE endpoint
    fn generate_create_endpoint(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<GeneratedCrudEndpoint> {
        let path = config.base_path.clone();
        let method = CrudOperation::Create.http_method().to_string();

        let code = self.render_create_template(entity, config)?;
        let quality_checks = CrudEndpointValidator::validate(&code, CrudOperation::Create);

        Ok(GeneratedCrudEndpoint {
            operation: CrudOperation::Create,
            path,
            method,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate READ endpoint
    fn generate_read_endpoint(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<GeneratedCrudEndpoint> {
        let path = format!("{}/:id", config.base_path);
        let method = CrudOperation::Read.http_method().to_string();

        let code = self.render_read_template(entity, config)?;
        let quality_checks = CrudEndpointValidator::validate(&code, CrudOperation::Read);

        Ok(GeneratedCrudEndpoint {
            operation: CrudOperation::Read,
            path,
            method,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate UPDATE endpoint
    fn generate_update_endpoint(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<GeneratedCrudEndpoint> {
        let path = format!("{}/:id", config.base_path);
        let method = CrudOperation::Update.http_method().to_string();

        let code = self.render_update_template(entity, config)?;
        let quality_checks = CrudEndpointValidator::validate(&code, CrudOperation::Update);

        Ok(GeneratedCrudEndpoint {
            operation: CrudOperation::Update,
            path,
            method,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate DELETE endpoint
    fn generate_delete_endpoint(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<GeneratedCrudEndpoint> {
        let path = format!("{}/:id", config.base_path);
        let method = CrudOperation::Delete.http_method().to_string();

        let code = self.render_delete_template(entity, config)?;
        let quality_checks = CrudEndpointValidator::validate(&code, CrudOperation::Delete);

        Ok(GeneratedCrudEndpoint {
            operation: CrudOperation::Delete,
            path,
            method,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate LIST endpoint
    fn generate_list_endpoint(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<GeneratedCrudEndpoint> {
        let path = config.base_path.clone();
        let method = CrudOperation::List.http_method().to_string();

        let code = self.render_list_template(entity, config)?;
        let quality_checks = CrudEndpointValidator::validate(&code, CrudOperation::List);

        Ok(GeneratedCrudEndpoint {
            operation: CrudOperation::List,
            path,
            method,
            code,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Render CREATE template
    fn render_create_template(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());
        context.insert("base_path", config.base_path.clone());
        context.insert("operation", "create".to_string());

        // Build field list for validation
        if let Ok(fields) = entity.fields() {
            let field_names: Vec<String> = fields.iter().map(|f| f.name.clone()).collect();
            context.insert("fields", field_names.join(", "));
        }

        Ok(self.generate_create_code(entity, config, &context))
    }

    /// Render READ template
    fn render_read_template(
        &self,
        _entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());
        context.insert("base_path", config.base_path.clone());
        context.insert("operation", "read".to_string());

        Ok(self.generate_read_code(config, &context))
    }

    /// Render UPDATE template
    fn render_update_template(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());
        context.insert("base_path", config.base_path.clone());
        context.insert("operation", "update".to_string());

        if let Ok(fields) = entity.fields() {
            let field_names: Vec<String> = fields.iter().map(|f| f.name.clone()).collect();
            context.insert("fields", field_names.join(", "));
        }

        Ok(self.generate_update_code(entity, config, &context))
    }

    /// Render DELETE template
    fn render_delete_template(
        &self,
        _entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());
        context.insert("base_path", config.base_path.clone());
        context.insert("operation", "delete".to_string());

        Ok(self.generate_delete_code(config, &context))
    }

    /// Render LIST template
    fn render_list_template(
        &self,
        _entity: &dyn Entity,
        config: &CrudEndpointConfig,
    ) -> GenerationResult<String> {
        let mut context = HashMap::new();
        context.insert("entity_name", config.entity_name.clone());
        context.insert("entity_name_plural", config.entity_name_plural.clone());
        context.insert("base_path", config.base_path.clone());
        context.insert("operation", "list".to_string());

        Ok(self.generate_list_code(config, &context))
    }

    /// Generate CREATE endpoint code
    fn generate_create_code(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let entity_lower = config.entity_name.to_lowercase();
        let fields_str = entity
            .fields()
            .unwrap_or_default()
            .iter()
            .map(|f| format!("  \"{}\": {}", f.name, f.field_type.as_str()))
            .collect::<Vec<_>>()
            .join(",\n");

        format!(
            r#"/// Create a new {0}
/// 
/// POST {1}
/// 
/// Request body:
/// {{
///   {2}
/// }}
/// 
/// Response (201 Created):
/// {{
///   "id": "uuid",
///   {2}
/// }}
async fn create_{3}(req: Request, res: Response) {{
    try {{
        // Validate input
        const validation = validate{0}Input(req.body);
        if (!validation.valid) {{
            return res.status(400).json({{
                error: {{
                    code: 'VALIDATION_ERROR',
                    message: 'Validation failed',
                    details: validation.errors
                }}
            }});
        }}
        
        // Log operation
        logger.info('Creating new {3}', {{ data: req.body }});
        
        // Create entity
        const entity = await {3}Service.create(req.body);
        
        // Return success
        res.status(201).json(entity);
    }} catch (error) {{
        logger.error('Failed to create {3}', error);
        res.status(500).json({{
            error: {{
                code: 'INTERNAL_ERROR',
                message: 'Failed to create {3}'
            }}
        }});
    }}
}}
"#,
            config.entity_name, config.base_path, fields_str, entity_lower
        )
    }

    /// Generate READ endpoint code
    fn generate_read_code(
        &self,
        config: &CrudEndpointConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let entity_lower = config.entity_name.to_lowercase();
        format!(
            r#"/// Read a {} by ID
/// 
/// GET {}/:id
/// 
/// Response (200 OK):
/// {{
///   "id": "uuid",
///   ...
/// }}
async fn read_{}(req: Request, res: Response) {{
    try {{
        // Log operation
        logger.info('Reading {}', {{ id: req.params.id }});
        
        // Find entity
        const entity = await {}Service.findById(req.params.id);
        if (!entity) {{
            return res.status(404).json({{
                error: {{
                    code: 'NOT_FOUND',
                    message: '{} not found'
                }}
            }});
        }}
        
        // Return success
        res.json(entity);
    }} catch (error) {{
        logger.error('Failed to read {}', error);
        res.status(500).json({{
            error: {{
                code: 'INTERNAL_ERROR',
                message: 'Failed to read {}'
            }}
        }});
    }}
}}
"#,
            config.entity_name,
            config.base_path,
            entity_lower,
            entity_lower,
            entity_lower,
            config.entity_name,
            entity_lower,
            entity_lower
        )
    }

    /// Generate UPDATE endpoint code
    fn generate_update_code(
        &self,
        entity: &dyn Entity,
        config: &CrudEndpointConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let fields_str = entity
            .fields()
            .unwrap_or_default()
            .iter()
            .map(|f| format!("  \"{}\": {}", f.name, f.field_type.as_str()))
            .collect::<Vec<_>>()
            .join(",\n");

        format!(
            r#"/// Update a {} by ID
/// 
/// PUT {}/:id
/// 
/// Request body:
/// {{
///   {}
/// }}
/// 
/// Response (200 OK):
/// {{
///   "id": "uuid",
///   {}
/// }}
async fn update_{entity_lower}(req: Request, res: Response) {{
    try {{
        // Validate input
        const validation = validate{entity}Input(req.body);
        if (!validation.valid) {{
            return res.status(400).json({{
                error: {{
                    code: 'VALIDATION_ERROR',
                    message: 'Validation failed',
                    details: validation.errors
                }}
            }});
        }}
        
        // Log operation
        logger.info('Updating {entity_lower}', {{ id: req.params.id, data: req.body }});
        
        // Update entity
        const entity = await {entity_lower}Service.update(req.params.id, req.body);
        if (!entity) {{
            return res.status(404).json({{
                error: {{
                    code: 'NOT_FOUND',
                    message: '{entity} not found'
                }}
            }});
        }}
        
        // Return success
        res.json(entity);
    }} catch (error) {{
        logger.error('Failed to update {entity_lower}', error);
        res.status(500).json({{
            error: {{
                code: 'INTERNAL_ERROR',
                message: 'Failed to update {entity_lower}'
            }}
        }});
    }}
}}
"#,
            config.entity_name,
            config.base_path,
            fields_str,
            fields_str,
            entity_lower = config.entity_name.to_lowercase(),
            entity = config.entity_name
        )
    }

    /// Generate DELETE endpoint code
    fn generate_delete_code(
        &self,
        config: &CrudEndpointConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let entity_lower = config.entity_name.to_lowercase();
        format!(
            r#"/// Delete a {} by ID
/// 
/// DELETE {}/:id
/// 
/// Response (204 No Content)
async fn delete_{}(req: Request, res: Response) {{
    try {{
        // Log operation
        logger.info('Deleting {}', {{ id: req.params.id }});
        
        // Delete entity
        const success = await {}Service.delete(req.params.id);
        if (!success) {{
            return res.status(404).json({{
                error: {{
                    code: 'NOT_FOUND',
                    message: '{} not found'
                }}
            }});
        }}
        
        // Return success
        res.status(204).send();
    }} catch (error) {{
        logger.error('Failed to delete {}', error);
        res.status(500).json({{
            error: {{
                code: 'INTERNAL_ERROR',
                message: 'Failed to delete {}'
            }}
        }});
    }}
}}
"#,
            config.entity_name,
            config.base_path,
            entity_lower,
            entity_lower,
            entity_lower,
            config.entity_name,
            entity_lower,
            entity_lower
        )
    }

    /// Generate LIST endpoint code
    fn generate_list_code(
        &self,
        config: &CrudEndpointConfig,
        _context: &HashMap<&str, String>,
    ) -> String {
        let entity_lower = config.entity_name.to_lowercase();
        let entity_lower_plural = config.entity_name_plural.to_lowercase();

        let pagination_code = if config.include_pagination {
            format!(
                r#"
        const page = parseInt(req.query.page) || 1;
        const limit = parseInt(req.query.limit) || 20;
        const sort = req.query.sort || 'created_at';
        const order = req.query.order || 'desc';
        
        const result = await {}Service.list({{
            page,
            limit,
            sort,
            order
        }});
        
        res.json({{
            items: result.items,
            total: result.total,
            page,
            limit
        }});"#,
                entity_lower
            )
        } else {
            format!(
                r#"
        const result = await {}Service.list();
        res.json(result);"#,
                entity_lower
            )
        };

        format!(
            r#"/// List all {0}
/// 
/// GET {1}
/// 
/// Query parameters:
/// - page: number (default: 1)
/// - limit: number (default: 20)
/// - sort: string (default: 'created_at')
/// - order: 'asc' | 'desc' (default: 'desc')
/// 
/// Response (200 OK):
/// {{
///   "items": [...],
///   "total": N,
///   "page": 1,
///   "limit": 20
/// }}
async fn list_{2}(req: Request, res: Response) {{
    try {{
        // Log operation
        logger.info('Listing {2}', {{ query: req.query }});
        {3}
    }} catch (error) {{
        logger.error('Failed to list {2}', error);
        res.status(500).json({{
            error: {{
                code: 'INTERNAL_ERROR',
                message: 'Failed to list {2}'
            }}
        }});
    }}
}}
"#,
            config.entity_name_plural, config.base_path, entity_lower_plural, pagination_code
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crud_operation_http_methods() {
        assert_eq!(CrudOperation::Create.http_method(), "POST");
        assert_eq!(CrudOperation::Read.http_method(), "GET");
        assert_eq!(CrudOperation::Update.http_method(), "PUT");
        assert_eq!(CrudOperation::Delete.http_method(), "DELETE");
        assert_eq!(CrudOperation::List.http_method(), "GET");
    }

    #[test]
    fn test_crud_endpoint_config_validation() {
        let config = CrudEndpointConfig::new("User", "Users");
        assert!(config.validate().is_ok());

        let mut invalid_config = CrudEndpointConfig::new("", "Users");
        assert!(invalid_config.validate().is_err());

        invalid_config = CrudEndpointConfig::new("User", "");
        assert!(invalid_config.validate().is_err());

        invalid_config.response_time_requirement_ms = 0;
        assert!(invalid_config.validate().is_err());

        invalid_config.min_test_coverage = 101;
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_quality_gate_checks() {
        let mut checks = QualityGateChecks::default();
        assert!(!checks.all_pass());

        checks.has_error_handling = true;
        checks.has_input_validation = true;
        checks.has_logging = true;
        checks.has_authorization = true;
        checks.has_documentation = true;
        checks.has_tests = true;
        checks.follows_naming_conventions = true;
        checks.has_metrics = true;

        assert!(checks.all_pass());
        assert!(checks.failed_checks().is_empty());
    }

    #[test]
    fn test_endpoint_validator_error_handling() {
        let code_with_error_handling = "try { } catch (error) { }";
        let code_without_error_handling = "const x = 5;";

        assert!(
            CrudEndpointValidator::validate(code_with_error_handling, CrudOperation::Create)
                .has_error_handling
        );
        assert!(
            !CrudEndpointValidator::validate(code_without_error_handling, CrudOperation::Create)
                .has_error_handling
        );
    }

    #[test]
    fn test_endpoint_validator_validation() {
        let code_with_validation = "const validation = validate(data);";
        let code_without_validation = "const x = 5;";

        assert!(
            CrudEndpointValidator::validate(code_with_validation, CrudOperation::Create)
                .has_input_validation
        );
        assert!(
            !CrudEndpointValidator::validate(code_without_validation, CrudOperation::Create)
                .has_input_validation
        );
    }
}
